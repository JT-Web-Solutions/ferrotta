use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use super::collections::{Texts, filled};
use super::terms;
use crate::content::{Collection, Label};
use crate::locale;
use crate::models::Term;
use crate::taxonomies::Taxonomy;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveTaxonomy {
    /// Only read while creating; a taxonomy keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    /// Where the terms' pages live on the site, such as `/topics/{slug}`. Empty for no pages.
    route: Option<String>,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let mut taxonomies = Vec::new();

    for taxonomy in Taxonomy::all().await? {
        taxonomies.push(json!({
            "title": taxonomy.title.in_locale(locale),
            "terms": Term::query().filter(Term::taxonomy.eq(&taxonomy.handle)).count().await?,
            "handle": taxonomy.handle,
        }));
    }

    Ok(inertia::render(
        "Admin/Taxonomies/Index",
        props! { taxonomies => taxonomies },
    ))
}

pub async fn create() -> Page {
    inertia::render("Admin/Taxonomies/Create", props! {})
}

pub async fn store(form: Valid<SaveTaxonomy>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Taxonomy::is_handle(&handle) {
        errors.add("handle", "validation.taxonomy_handle");
    } else if Taxonomy::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.taxonomy_taken");
    }

    let taxonomy = build(handle, &form, errors).await?;

    taxonomy.save().await?;

    Ok(redirect!(terms::index, taxonomy.handle).with("status", "taxonomies.created"))
}

pub async fn edit(Params(taxonomy): Params<String>) -> laravel::Result<Page> {
    let taxonomy = Taxonomy::find(&taxonomy).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Taxonomies/Edit",
        props! {
            terms => Term::query().filter(Term::taxonomy.eq(&taxonomy.handle)).count().await?,
            taxonomy => for_editing(&taxonomy),
        },
    ))
}

pub async fn update(Params(taxonomy): Params<String>, form: Valid<SaveTaxonomy>) -> laravel::Result<Redirect> {
    let taxonomy = Taxonomy::find(&taxonomy).await?.or_abort(404)?;

    build(taxonomy.handle, &form, InvalidInput::new()).await?.save().await?;

    Ok(Redirect::back().with("status", "taxonomies.updated"))
}

/// Deletes the taxonomy together with its terms. Entries forget the terms they held.
pub async fn destroy(Params(taxonomy): Params<String>) -> laravel::Result<Redirect> {
    let taxonomy = Taxonomy::find(&taxonomy).await?.or_abort(404)?;

    Term::query()
        .filter(Term::taxonomy.eq(&taxonomy.handle))
        .delete()
        .await?;

    taxonomy.delete().await?;

    Ok(redirect!(index).with("status", "taxonomies.deleted"))
}

fn for_editing(taxonomy: &Taxonomy) -> Value {
    json!({
        "handle": taxonomy.handle,
        "title": taxonomy.title.texts(),
        "route": taxonomy.route,
    })
}

/// Builds the taxonomy a form describes, or reports what's wrong with it.
async fn build(handle: String, form: &SaveTaxonomy, mut errors: InvalidInput) -> laravel::Result<Taxonomy> {
    let title = form.title.as_ref().and_then(Label::from_texts);

    if form
        .title
        .as_ref()
        .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let route = form.route.as_deref().map(str::trim).filter(|route| !route.is_empty());

    if let Some(route) = route {
        if !Taxonomy::is_route(route) {
            errors.add("route", "validation.taxonomy_route");
        } else if Collection::is_reserved_route(route) {
            errors.add("route", "validation.route_reserved");
        } else if is_taken(&handle, route).await? {
            errors.add("route", "validation.route_taken");
        }
    }

    let Some(title) = title.filter(|_| errors.is_empty()) else {
        return Err(errors.into());
    };

    Ok(Taxonomy {
        handle,
        title,
        route: route.map(str::to_owned),
    })
}

/// Whether a collection or another taxonomy already has its pages at a route.
async fn is_taken(handle: &str, route: &str) -> laravel::Result<bool> {
    let by_collection = Collection::all()
        .await?
        .iter()
        .any(|collection| collection.route.as_deref() == Some(route));
    let by_taxonomy = Taxonomy::all()
        .await?
        .iter()
        .any(|other| other.handle != handle && other.route.as_deref() == Some(route));

    Ok(by_collection || by_taxonomy)
}
