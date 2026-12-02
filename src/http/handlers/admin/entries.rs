use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::content::Collection;
use crate::jobs::PublishEntry;
use crate::locale;
use crate::models::Entry;
use crate::site;

const PER_PAGE: u64 = 25;

/// Every field is optional here so that one submission reports all of its problems at once,
/// together with those of the collection's own fields.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveEntry {
    title: Option<String>,
    /// Left empty, the slug is made from the title.
    slug: Option<String>,
    published: Option<bool>,
    /// The publication date. One in the future schedules the entry instead of publishing it now.
    publish_at: Option<Timestamp>,
    /// The template of the entry's page. Left empty, the collection's template is used.
    template: Option<String>,
    data: Option<HashMap<String, Value>>,
}

/// An entry's values once they passed the collection's rules.
struct Checked {
    title: String,
    slug: String,
    data: Value,
    published: bool,
    publish_at: Option<Timestamp>,
    template: Option<String>,
}

impl Checked {
    /// Queues the entry's publication when it's scheduled for later.
    async fn schedule(&self, entry: &Entry) -> laravel::Result<()> {
        if let Some(at) = self.publish_at.filter(|_| !self.published) {
            PublishEntry { entry_id: entry.id }.dispatch().delay(at).await?;
        }

        Ok(())
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct EntryFilters {
    /// Text to look for in titles and slugs.
    search: Option<String>,
}

#[derive(Serialize)]
struct EntrySummary {
    id: i64,
    title: String,
    slug: String,
    published: bool,
    publish_at: Option<Timestamp>,
    updated_at: Timestamp,
}

pub async fn index(
    Params(collection): Params<String>,
    Query(filters): Query<EntryFilters>,
    request: Request,
) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let mut entries = Entry::query().filter(Entry::collection.eq(&collection.handle));

    if let Some(search) = search {
        entries = entries.filter(Entry::title.contains(search) | Entry::slug.contains(search));
    }

    let entries = entries
        .order_by(Entry::updated_at.desc())
        .order_by(Entry::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters)
        .map(|entry| EntrySummary {
            id: entry.id,
            title: entry.title,
            slug: entry.slug,
            published: entry.published,
            publish_at: entry.publish_at,
            updated_at: entry.updated_at,
        });

    Ok(inertia::render(
        "Admin/Entries/Index",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            entries => entries,
            search => search,
        },
    ))
}

pub async fn create(Params(collection): Params<String>, request: Request) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;

    Ok(inertia::render(
        "Admin/Entries/Create",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            templates => site::templates().await?,
        },
    ))
}

pub async fn store(Params(collection): Params<String>, form: Valid<SaveEntry>) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let checked = check(&collection, &form, None).await?;

    let entry = Entry::create()
        .collection(&collection.handle)
        .slug(&checked.slug)
        .title(&checked.title)
        .published(checked.published)
        .publish_at(checked.publish_at)
        .template(checked.template.clone())
        .data(checked.data.clone())
        .await?;

    checked.schedule(&entry).await?;

    Ok(redirect!(edit, (collection.handle, entry.id)).with("status", "entries.created"))
}

pub async fn edit(Params((collection, entry)): Params<(String, i64)>, request: Request) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;
    let entry = find_entry(&collection, entry).await?;

    Ok(inertia::render(
        "Admin/Entries/Edit",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            entry => entry,
            templates => site::templates().await?,
        },
    ))
}

pub async fn update(
    Params((collection, entry)): Params<(String, i64)>,
    form: Valid<SaveEntry>,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let mut entry = find_entry(&collection, entry).await?;
    let checked = check(&collection, &form, Some(&entry)).await?;

    entry
        .update()
        .slug(&checked.slug)
        .title(&checked.title)
        .published(checked.published)
        .publish_at(checked.publish_at)
        .template(checked.template.clone())
        .data(checked.data.clone())
        .await?;

    checked.schedule(&entry).await?;

    Ok(Redirect::back().with("status", "entries.updated"))
}

pub async fn destroy(Params((collection, entry)): Params<(String, i64)>) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;

    find_entry(&collection, entry).await?.delete().await?;

    Ok(redirect!(index, collection.handle).with("status", "entries.deleted"))
}

async fn find_collection(handle: &str) -> laravel::Result<Collection> {
    Collection::find(handle).await?.or_abort(404)
}

async fn find_entry(collection: &Collection, id: i64) -> laravel::Result<Entry> {
    Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(id))
        .first()
        .await?
        .or_abort(404)
}

async fn check(collection: &Collection, form: &SaveEntry, editing: Option<&Entry>) -> laravel::Result<Checked> {
    const MAX_LENGTH: usize = 255;

    let submitted: Map<String, Value> = form.data.clone().unwrap_or_default().into_iter().collect();

    let (data, mut errors) = match collection.validate(&submitted) {
        Ok(data) => (data, InvalidInput::new()),
        Err(errors) => (Map::new(), errors),
    };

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
    } else if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        errors.add("slug", "validation.slug");
    } else if slug.is_empty() {
        // A missing title already has its own message; a title without letters or digits needs a slug by hand.
        if !title.is_empty() {
            errors.add("slug", "validation.required");
        }
    } else {
        let taken = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::slug.eq(&slug))
            .first()
            .await?
            .is_some_and(|other| Some(other.id) != editing.map(|entry| entry.id));

        if taken {
            errors.add("slug", "validation.slug_taken");
        }
    }

    let template = form.template.clone();

    if let Some(template) = &template
        && !site::templates().await?.contains(template)
    {
        errors.add("template", "validation.template");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let now: Timestamp = laravel::now().into();
    let wanted = form.published.unwrap_or(false);
    let scheduled = wanted && form.publish_at.is_some_and(|at| at > now);

    let publish_at = match (wanted, form.publish_at) {
        (false, _) => None,
        (true, Some(at)) => Some(at),
        // Publishing without a date keeps the date an entry went live at, or starts now.
        (true, None) => editing
            .filter(|entry| entry.published)
            .and_then(|entry| entry.publish_at)
            .or(Some(now)),
    };

    Ok(Checked {
        title: title.to_owned(),
        slug,
        data: Value::Object(data),
        published: wanted && !scheduled,
        publish_at,
        template,
    })
}
