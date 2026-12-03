use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value};

use super::collections::{Texts, filled};
use crate::content::Label;
use crate::globals::GlobalSet;
use crate::locale;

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
    };

    set.save().await?;

    // A new set has nothing to fill in until it has fields.
    Ok(redirect!(super::global_blueprints::edit, set.handle).with("status", "globals.created"))
}

pub async fn edit(Params(set): Params<String>, request: Request) -> laravel::Result<Page> {
    let set = GlobalSet::find(&set).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Globals/Edit",
        props! { set => set.for_admin(locale::resolve(&request)) },
    ))
}

pub async fn update(Params(set): Params<String>, form: Valid<SaveGlobals>) -> laravel::Result<Redirect> {
    let mut set = GlobalSet::find(&set).await?.or_abort(404)?;
    let submitted: Map<String, Value> = form.data.clone().unwrap_or_default().into_iter().collect();

    set.data = set.validate(&submitted)?;
    set.save().await?;

    Ok(Redirect::back().with("status", "globals.updated"))
}

pub async fn destroy(Params(set): Params<String>) -> laravel::Result<Redirect> {
    GlobalSet::find(&set).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(index).with("status", "globals.deleted"))
}
