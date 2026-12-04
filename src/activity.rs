//! The activity log: who changed what in the admin.
//!
//! A middleware names the signed-in user for the request. Changes to models are recorded by
//! listeners, and changes to the files of the content folder by comparing the folder before and
//! after the request, so nothing that saves a file has to report it.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use laravel::context;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::content;
use crate::models::{Activity, User};

const ACTOR: &str = "activity.actor";
const RECORDED: &str = "activity.recorded";

/// Whoever a request's changes are recorded for.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Actor {
    pub id: i64,
    pub name: String,
    /// The name of whoever is signed in as the user.
    pub impersonator: Option<String>,
}

impl Actor {
    pub fn new(user: &User, impersonator: Option<String>) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            impersonator,
        }
    }
}

/// What a change was made to.
pub struct Subject<'a> {
    pub kind: &'a str,
    pub title: &'a str,
    pub detail: Option<&'a str>,
    pub site: Option<&'a str>,
}

impl<'a> Subject<'a> {
    pub fn new(kind: &'a str, title: &'a str) -> Self {
        Self {
            kind,
            title,
            detail: None,
            site: None,
        }
    }

    pub fn detail(mut self, detail: &'a str) -> Self {
        self.detail = Some(detail);
        self
    }

    pub fn site(mut self, site: &'a str) -> Self {
        self.site = Some(site);
        self
    }
}

/// Names the user whose changes the rest of the request records.
pub fn act_as(actor: Actor) {
    context::add_hidden(ACTOR, actor);
}

/// Records a change for the request's user. Changes made without one, by a console command or
/// when an entry is published on schedule, aren't recorded.
pub async fn record(action: &str, subject: Subject<'_>) -> laravel::Result<()> {
    let Some(actor) = context::get_hidden::<Actor>(ACTOR) else {
        return Ok(());
    };

    // Saving once may update a model several times, which is one change to whoever reads the log.
    let change = format!("{action}:{}:{}", subject.kind, subject.title);
    let mut recorded: Vec<String> = context::get_hidden(RECORDED).unwrap_or_default();

    if recorded.contains(&change) {
        return Ok(());
    }

    recorded.push(change);
    context::add_hidden(RECORDED, recorded);

    record_for(&actor, action, subject).await
}

pub async fn record_for(actor: &Actor, action: &str, subject: Subject<'_>) -> laravel::Result<()> {
    Activity::create()
        .user_id(Some(actor.id))
        .user_name(&actor.name)
        .impersonator(actor.impersonator.clone())
        .action(action)
        .kind(subject.kind)
        .subject(subject.title)
        .detail(subject.detail.map(str::to_owned))
        .site(subject.site.map(str::to_owned))
        .await?;

    Ok(())
}

/// Deletes what's older than a number of days, and says how many activities that were.
pub async fn prune(days: i64) -> laravel::Result<u64> {
    let oldest = laravel::now().minus(days.days()).timestamp();

    Activity::query().filter(Activity::created_at.lt(oldest)).delete().await
}

/// The content folder's files with what tells a changed one apart.
pub type Files = BTreeMap<String, (Option<SystemTime>, u64)>;

pub fn content_files() -> Files {
    let mut files = Files::new();

    collect(&content::folder(""), "", &mut files);

    files
}

fn collect(folder: &Path, prefix: &str, files: &mut Files) {
    let Ok(children) = std::fs::read_dir(folder) else {
        return;
    };

    for child in children.flatten() {
        let name = child.file_name().to_string_lossy().into_owned();

        // Files are written under a hidden name first and renamed once they're complete.
        if name.starts_with('.') {
            continue;
        }

        let Ok(metadata) = child.metadata() else {
            continue;
        };

        if metadata.is_dir() {
            collect(&child.path(), &format!("{prefix}{name}/"), files);
        } else {
            files.insert(format!("{prefix}{name}"), (metadata.modified().ok(), metadata.len()));
        }
    }
}

/// Records every file of the content folder that was added, changed, or deleted since `before`.
pub async fn record_content_changes(before: &Files) -> laravel::Result<()> {
    let after = content_files();

    for (file, state) in &after {
        match before.get(file) {
            None => record("created", file_subject(file)).await?,
            Some(earlier) if earlier != state => record("updated", file_subject(file)).await?,
            Some(_) => {}
        }
    }

    for file in before.keys().filter(|file| !after.contains_key(*file)) {
        record("deleted", file_subject(file)).await?;
    }

    Ok(())
}

/// `roles/editor.yaml` is the role `editor`. A file outside the known folders is a setting.
fn file_subject(file: &str) -> Subject<'_> {
    let (folder, name) = file.split_once('/').unwrap_or(("", file));
    let handle = name.strip_suffix(".yaml").unwrap_or(name);

    let kind = match folder {
        "collections" => "collection",
        "roles" => "role",
        "forms" => "form",
        "globals" => "global",
        "taxonomies" => "taxonomy",
        "workflows" => "workflow",
        "navigation" => "menu",
        _ => return Subject::new("settings", file),
    };

    Subject::new(kind, handle)
}
