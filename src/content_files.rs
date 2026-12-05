//! Where the site's structure is kept: the YAML files of collections, menus, roles, and the
//! like. They live in the content folder, or, with `CONTENT_STORE=database`, in the database,
//! because some servers start every deployment with an empty disk.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use laravel::config::app::Environment;
use laravel::model::{create, update};

use crate::config::services::Content;
use crate::models::ContentFile;

/// Every file with what tells a changed one apart.
pub type Stamps = BTreeMap<String, u64>;

type Stored = Arc<BTreeMap<String, String>>;

/// How long one look at the database serves, which is about one request. Another server's
/// change is seen by the request after it.
const FRESH_FOR: Duration = Duration::from_millis(50);

static SEEN: Mutex<Option<(Instant, Stored)>> = Mutex::new(None);

/// Whether the structure is kept in the database.
pub fn in_database() -> bool {
    let config = laravel::config();
    let content = config.section::<Content>();

    match &content.store {
        Some(store) => store == "database",
        None => content.on_laravel_cloud,
    }
}

/// The content folder, or a place inside it.
pub fn folder(name: &str) -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<Content>().path).join(name)
}

/// The names of a folder's YAML files without their ending, in order.
pub async fn names(of: &str) -> laravel::Result<Vec<String>> {
    let mut names = Vec::new();

    if in_database() {
        names.extend(stored().await?.keys().filter_map(|path| name_in(of, path)));
    } else if let Ok(mut files) = tokio::fs::read_dir(folder(of)).await {
        // A folder that doesn't exist simply holds nothing yet.
        while let Some(file) = files.next_entry().await? {
            let path = file.path();

            if path.extension().is_some_and(|extension| extension == "yaml")
                && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
            {
                names.push(name.to_owned());
            }
        }
    }

    names.sort();

    Ok(names)
}

/// What a file holds, such as `navigation/main.yaml`.
pub async fn read(path: &str) -> laravel::Result<Option<String>> {
    if in_database() {
        return Ok(stored().await?.get(path).cloned());
    }

    Ok(tokio::fs::read_to_string(folder(path)).await.ok())
}

/// What a file holds, for a template that asks while it's drawn and can't wait. With the
/// structure in the database, that's what the request has seen of it so far.
pub fn read_now(path: &str) -> Option<String> {
    if in_database() {
        return seen().get(path).cloned();
    }

    std::fs::read_to_string(folder(path)).ok()
}

/// The names of a folder's YAML files, for what can't wait.
pub fn names_now(of: &str) -> Vec<String> {
    let mut names: Vec<String> = if in_database() {
        seen().keys().filter_map(|path| name_in(of, path)).collect()
    } else {
        std::fs::read_dir(folder(of))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|file| {
                let path = file.path();

                (path.extension()? == "yaml").then(|| path.file_stem()?.to_str().map(str::to_owned))?
            })
            .collect()
    };

    names.sort();

    names
}

pub async fn write(path: &str, yaml: &str) -> laravel::Result<()> {
    if in_database() {
        return keep(path, Some(yaml)).await;
    }

    let file = folder(path);
    let directory = file.parent().unwrap_or(Path::new(""));
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    // Writing next to the file and renaming keeps a half-written file from ever being read.
    let draft = directory.join(format!(".{name}.tmp"));

    tokio::fs::create_dir_all(directory).await?;
    tokio::fs::write(&draft, yaml).await?;
    tokio::fs::rename(&draft, &file).await?;

    Ok(())
}

pub async fn remove(path: &str) -> laravel::Result<()> {
    if in_database() {
        return keep(path, None).await;
    }

    tokio::fs::remove_file(folder(path)).await?;

    Ok(())
}

pub async fn stamps() -> laravel::Result<Stamps> {
    if in_database() {
        return Ok(stored()
            .await?
            .iter()
            .map(|(path, body)| (path.clone(), stamp(body)))
            .collect());
    }

    let mut stamps = Stamps::new();

    collect(&folder(""), "", &mut |path, file| {
        if let Ok(metadata) = std::fs::metadata(file) {
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|since| since.as_nanos());

            stamps.insert(path, stamp(&(modified, metadata.len())));
        }
    });

    Ok(stamps)
}

/// Brings the content folder's files into the database, and says how many. What the database
/// knows already stays as it is, deleted files included: the admin's word counts there. Only
/// when asked to overwrite does the folder win.
pub async fn import(overwrite: bool) -> laravel::Result<u64> {
    let known: BTreeMap<String, Option<String>> = ContentFile::query()
        .get()
        .await?
        .into_iter()
        .map(|file| (file.path, file.body))
        .collect();
    let mut found = Vec::new();

    collect(&folder(""), "", &mut |path, file| {
        found.push((path, file.to_path_buf()))
    });

    let mut imported = 0;

    for (path, file) in found {
        let body = tokio::fs::read_to_string(&file).await?;

        match known.get(&path) {
            None => {
                create!(ContentFile {
                    path: &path,
                    body: Some(body)
                })
                .await?;
                imported += 1;
            }
            Some(held) if overwrite && held.as_deref() != Some(body.as_str()) => {
                keep(&path, Some(&body)).await?;
                imported += 1;
            }
            Some(_) => {}
        }
    }

    forget();

    Ok(imported)
}

/// `main` for `navigation/main.yaml` in the folder `navigation`.
fn name_in(folder: &str, path: &str) -> Option<String> {
    let name = path.strip_prefix(folder)?.strip_prefix('/')?.strip_suffix(".yaml")?;

    (!name.contains('/')).then(|| name.to_owned())
}

fn stamp(of: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();

    of.hash(&mut hasher);

    hasher.finish()
}

fn collect(folder: &Path, prefix: &str, found: &mut impl FnMut(String, &Path)) {
    let Ok(children) = std::fs::read_dir(folder) else {
        return;
    };

    for child in children.flatten() {
        let name = child.file_name().to_string_lossy().into_owned();

        // Files are written under a hidden name first and renamed once they're complete.
        if name.starts_with('.') {
            continue;
        }

        let path = child.path();

        if path.is_dir() {
            collect(&path, &format!("{prefix}{name}/"), found);
        } else {
            found(format!("{prefix}{name}"), &path);
        }
    }
}

async fn keep(path: &str, body: Option<&str>) -> laravel::Result<()> {
    match ContentFile::query().filter(ContentFile::path.eq(path)).first().await? {
        Some(mut file) => {
            update!(file {
                body: body.map(str::to_owned)
            })
            .await?
        }
        None => {
            create!(ContentFile {
                path: path,
                body: body.map(str::to_owned)
            })
            .await?;
        }
    }

    forget();

    Ok(())
}

/// The files the database holds, without the deleted ones.
async fn stored() -> laravel::Result<Stored> {
    // Each test has a database of its own, which one look for the whole program would mix up.
    let remembers = laravel::config().app.env != Environment::Testing;

    if remembers
        && let Some((seen, files)) = SEEN.lock().unwrap().as_ref()
        && seen.elapsed() < FRESH_FOR
    {
        return Ok(files.clone());
    }

    let files: Stored = Arc::new(
        ContentFile::query()
            .get()
            .await?
            .into_iter()
            .filter_map(|file| Some((file.path, file.body?)))
            .collect(),
    );

    if remembers {
        *SEEN.lock().unwrap() = Some((Instant::now(), files.clone()));
    }

    Ok(files)
}

/// What was last read from the database, however long ago.
fn seen() -> Stored {
    SEEN.lock()
        .unwrap()
        .as_ref()
        .map(|(_, files)| files.clone())
        .unwrap_or_default()
}

fn forget() {
    *SEEN.lock().unwrap() = None;
}
