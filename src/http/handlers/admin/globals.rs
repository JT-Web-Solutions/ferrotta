use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value};

use super::collections::{Texts, filled};
use crate::content::Label;
use crate::globals::GlobalSet;
use crate::locale;
use crate::models::User;
use crate::websites::Workspace;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct NewGlobalSet {
    handle: Option<String>,
    title: Option<Texts>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveGlobals {
    data: Option<HashMap<String, Value>>,
}

#[derive(Serialize)]
struct Summary {
    handle: String,
    title: String,
    fields: usize,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let sets: Vec<Summary> = GlobalSet::all()
        .await?
        .into_iter()
        .map(|set| Summary {
            title: set.title.in_locale(locale),
            fields: set.count_fields(),
            handle: set.handle,
        })
        .collect();

    Ok(inertia::render("Admin/Globals/Index", props! { sets => sets }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Globals/Create", props! {})
}

pub async fn store(form: Valid<NewGlobalSet>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !GlobalSet::is_handle(&handle) {
        errors.add("handle", "validation.global_handle");
    } else if GlobalSet::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.global_taken");
    }

    if form
        .title
        .as_ref()
        .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut set = GlobalSet {
        handle,
        title: form
            .title
            .as_ref()
            .and_then(Label::from_texts)
            .unwrap_or_else(|| Label::Plain(String::new())),
        fields: Vec::new(),
        tabs: Vec::new(),
        data: Map::new(),
        websites: Default::default(),
        built_in: Vec::new(),
    };

    set.save().await?;

    // A new set has nothing to fill in until it has fields.
    Ok(redirect!(super::global_blueprints::edit, set.handle).with("status", "globals.created"))
}

pub async fn edit(Params(set): Params<String>, request: Request) -> laravel::Result<Page> {
    let set = GlobalSet::find(&set).await?.or_abort(404)?;
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let mut shown = set.for_admin(locale::resolve(&request));

    // Another website than the default one shows its own values, and takes the others over.
    let origin = (!website.is_default()).then(|| serde_json::json!({ "data": set.data }));

    if !website.is_default() {
        shown["data"] = Value::Object(set.websites.get(&website.handle).cloned().unwrap_or_default());
    }

    Ok(inertia::render(
        "Admin/Globals/Edit",
        props! { set => shown, origin => origin },
    ))
}

pub async fn update(
    Params(set): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: Valid<SaveGlobals>,
) -> laravel::Result<Redirect> {
    let mut set = GlobalSet::find(&set).await?.or_abort(404)?;
    let workspace = Workspace::with(&auth, &session).await?;
    let website = workspace.current()?;
    let own: Map<String, Value> = form.data.clone().unwrap_or_default().into_iter().collect();

    if website.is_default() {
        set.data = set.validate(&own)?;
    } else {
        // Checked with the values that are taken over, so a required field may be left to the
        // default website. Only the website's own values are stored.
        let mut submitted = set.data.clone();
        submitted.extend(own.clone());

        let mut data = set.validate(&submitted)?;
        data.retain(|handle, _| own.contains_key(handle));

        set.websites.insert(website.handle.clone(), data);
    }

    set.save().await?;

    Ok(Redirect::back().with("status", "globals.updated"))
}

pub async fn destroy(Params(set): Params<String>) -> laravel::Result<Redirect> {
    GlobalSet::find(&set).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(index).with("status", "globals.deleted"))
}
