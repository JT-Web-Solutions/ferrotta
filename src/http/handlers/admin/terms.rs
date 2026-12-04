use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::locale;
use crate::models::Term;
use crate::taxonomies::Taxonomy;
use crate::websites::Website;

const PER_PAGE: u64 = 50;
const MAX_LENGTH: usize = 255;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveTerm {
    title: Option<String>,
    /// Left empty, the slug is made from the title.
    slug: Option<String>,
    /// What the term is called on other websites than the default one, by the website's handle.
    titles: Option<HashMap<String, Option<String>>>,
}

#[laravel::query]
#[derive(Serialize)]
pub struct TermFilters {
    /// Text to look for in titles and slugs.
    search: Option<String>,
}

pub async fn index(
    Params(taxonomy): Params<String>,
    Query(filters): Query<TermFilters>,
    request: Request,
) -> laravel::Result<Page> {
    let taxonomy = find_taxonomy(&taxonomy).await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let mut terms = Term::query().filter(Term::taxonomy.eq(&taxonomy.handle));

    if let Some(search) = search {
        terms = terms.filter(Term::title.contains(search) | Term::slug.contains(search));
    }

    let terms = terms
        .order_by(Term::title.asc())
        .order_by(Term::id.asc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters);

    Ok(inertia::render(
        "Admin/Terms/Index",
        props! {
            taxonomy => described(&taxonomy, locale::resolve(&request)),
            terms => terms,
            search => search,
        },
    ))
}

pub async fn store(Params(taxonomy): Params<String>, form: Valid<SaveTerm>) -> laravel::Result<Redirect> {
    let taxonomy = find_taxonomy(&taxonomy).await?;

    create(&taxonomy, &form).await?;

    Ok(Redirect::back().with("status", "terms.created"))
}

/// Adds a term to a taxonomy, or reports what's wrong with what was sent.
pub(super) async fn create(taxonomy: &Taxonomy, form: &SaveTerm) -> laravel::Result<Term> {
    let checked = check(taxonomy, form, None).await?;

    Term::create()
        .taxonomy(&taxonomy.handle)
        .slug(&checked.slug)
        .title(&checked.title)
        .titles(checked.titles)
        .await
}

pub async fn edit(Params((taxonomy, term)): Params<(String, i64)>, request: Request) -> laravel::Result<Page> {
    let taxonomy = find_taxonomy(&taxonomy).await?;
    let term = find_term(&taxonomy, term).await?;
    // The default website shows the term's own title; every other one may call it differently.
    let websites: Vec<Value> = Website::all()
        .await?
        .iter()
        .filter(|website| !website.is_default())
        .map(|website| json!({ "handle": website.handle, "name": website.name }))
        .collect();

    Ok(inertia::render(
        "Admin/Terms/Edit",
        props! {
            taxonomy => described(&taxonomy, locale::resolve(&request)),
            term => term,
            websites => websites,
        },
    ))
}

pub async fn update(
    Params((taxonomy, term)): Params<(String, i64)>,
    form: Valid<SaveTerm>,
) -> laravel::Result<Redirect> {
    let taxonomy = find_taxonomy(&taxonomy).await?;
    let mut term = find_term(&taxonomy, term).await?;
    let checked = check(&taxonomy, &form, Some(&term)).await?;

    term.update()
        .slug(&checked.slug)
        .title(&checked.title)
        .titles(checked.titles)
        .await?;

    Ok(Redirect::back().with("status", "terms.updated"))
}

/// Deletes a term. Entries that held it simply stop showing it.
pub async fn destroy(Params((taxonomy, term)): Params<(String, i64)>) -> laravel::Result<Redirect> {
    let taxonomy = find_taxonomy(&taxonomy).await?;

    find_term(&taxonomy, term).await?.delete().await?;

    Ok(redirect!(index, taxonomy.handle).with("status", "terms.deleted"))
}

pub(super) async fn find_taxonomy(handle: &str) -> laravel::Result<Taxonomy> {
    Taxonomy::find(handle).await?.or_abort(404)
}

async fn find_term(taxonomy: &Taxonomy, id: i64) -> laravel::Result<Term> {
    Term::query()
        .filter(Term::taxonomy.eq(&taxonomy.handle))
        .filter(Term::id.eq(id))
        .first()
        .await?
        .or_abort(404)
}

fn described(taxonomy: &Taxonomy, locale: &str) -> Value {
    json!({
        "handle": taxonomy.handle,
        "title": taxonomy.title.in_locale(locale),
        "route": taxonomy.route,
    })
}

/// A term's values once they passed the rules.
struct Checked {
    title: String,
    slug: String,
    titles: Value,
}

async fn check(taxonomy: &Taxonomy, form: &SaveTerm, editing: Option<&Term>) -> laravel::Result<Checked> {
    let mut errors = InvalidInput::new();
    let title = form.title.as_deref().unwrap_or_default().trim();

    if title.is_empty() {
        errors.add("title", "validation.required");
    } else if title.chars().count() > MAX_LENGTH {
        errors.add("title", "validation.too_long");
    }

    let slug = match form.slug.as_deref().map(str::trim).filter(|slug| !slug.is_empty()) {
        Some(slug) => slug.to_owned(),
        None => title.ascii().slug().to_string(),
    };

    if slug.chars().count() > MAX_LENGTH {
        errors.add("slug", "validation.too_long");
    } else if slug.is_empty() {
        // A missing title already has its own message; a title without letters or digits needs a slug by hand.
        if !title.is_empty() {
            errors.add("slug", "validation.required");
        }
    } else if !Term::is_slug(&slug) {
        errors.add("slug", "validation.slug");
    } else {
        let taken = Term::query()
            .filter(Term::taxonomy.eq(&taxonomy.handle))
            .filter(Term::slug.eq(&slug))
            .first()
            .await?
            .is_some_and(|other| Some(other.id) != editing.map(|term| term.id));

        if taken {
            errors.add("slug", "validation.term_taken");
        }
    }

    let websites = Website::all().await?;
    let mut titles = Map::new();

    for (website, name) in form.titles.iter().flatten() {
        let name = name.as_deref().unwrap_or_default().trim();

        if name.chars().count() > MAX_LENGTH {
            errors.add(format!("titles.{website}"), "validation.too_long");
        } else if !name.is_empty()
            && websites
                .iter()
                .any(|known| &known.handle == website && !known.is_default())
        {
            titles.insert(website.clone(), json!(name));
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Checked {
        title: title.to_owned(),
        slug,
        titles: Value::Object(titles),
    })
}
