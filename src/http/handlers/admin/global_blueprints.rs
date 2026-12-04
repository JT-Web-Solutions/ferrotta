use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::collections::{TabInput, Texts, build_tabs, filled, single_page_as_fields, targets, taxonomy_targets};
use crate::content::{Label, Purpose};
use crate::globals::GlobalSet;
use crate::locale;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveBlueprint {
    title: Option<Texts>,
    tabs: Option<Vec<TabInput>>,
}

/// Shows the name and fields of a global set for editing.
pub async fn edit(Params(set): Params<String>, request: Request) -> laravel::Result<Page> {
    let set = GlobalSet::find(&set).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Globals/Blueprint",
        props! {
            set => set.for_editing(),
            // The collections an `entries` field can link to.
            collections => targets(locale::resolve(&request)).await?,
            taxonomies => taxonomy_targets(locale::resolve(&request)).await?,
        },
    ))
}

pub async fn update(Params(set): Params<String>, form: Valid<SaveBlueprint>) -> laravel::Result<Redirect> {
    let mut set = GlobalSet::find(&set).await?.or_abort(404)?;
    let mut errors = InvalidInput::new();

    if form
        .title
        .as_ref()
        .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let tabs = build_tabs(form.tabs.as_deref().unwrap_or_default(), Purpose::Globals, &mut errors);

    if !errors.is_empty() {
        return Err(errors.into());
    }

    (set.fields, set.tabs) = single_page_as_fields(tabs);
    set.title = form
        .title
        .as_ref()
        .and_then(Label::from_texts)
        .unwrap_or_else(|| Label::Plain(String::new()));

    set.save().await?;

    Ok(Redirect::back().with("status", "globals.blueprint_updated"))
}
