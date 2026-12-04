use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::http::handlers::api;
use crate::models::Entry;
use crate::site;

const PER_PAGE: u64 = 25;
const MOST_PER_PAGE: u64 = 100;

#[laravel::query]
pub struct Listed {
    /// The website's handle. Without it, the default website answers.
    site: Option<String>,
    /// How many entries a page holds, up to 100.
    per_page: Option<u64>,
    /// What the entries are ordered by: `published_at`, `updated_at`, or `title`. A `-` in front
    /// turns the order around. Without it, the entry published last comes first.
    sort: Option<String>,
    /// Only the entry with this slug.
    slug: Option<String>,
}

#[laravel::query]
pub struct Shown {
    site: Option<String>,
}

/// The published entries of a collection on a website, as the site's templates see them.
pub async fn index(Params(collection): Params<String>, Query(listed): Query<Listed>) -> laravel::Result<Json<Value>> {
    let collections = Collection::all().await?;
    let collection = find(&collections, &collection)?;
    let website = api::website(listed.site.as_deref()).await?;

    let mut entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::published.eq(true));

    if let Some(slug) = &listed.slug {
        entries = entries.filter(Entry::slug.eq(slug));
    }

    let entries = match listed.sort.as_deref() {
        Some("title") => entries.order_by(Entry::title.asc()),
        Some("-title") => entries.order_by(Entry::title.desc()),
        Some("updated_at") => entries.order_by(Entry::updated_at.asc()),
        Some("-updated_at") => entries.order_by(Entry::updated_at.desc()),
        Some("published_at") => entries.order_by(Entry::publish_at.asc()),
        _ => entries.order_by(Entry::publish_at.desc()),
    };

    let page = entries
        .order_by(Entry::id.desc())
        .paginate(listed.per_page.unwrap_or(PER_PAGE).clamp(1, MOST_PER_PAGE))
        .await?;
    let shown = site::entries(&collections, collection, page.items(), &website).await?;

    Ok(Json(json!({
        "data": shown,
        "meta": {
            "page": page.current_page(),
            "per_page": page.per_page(),
            "pages": page.last_page(),
            "total": page.total(),
        },
    })))
}

/// One published entry by its id.
pub async fn show(
    Params((collection, entry)): Params<(String, i64)>,
    Query(shown): Query<Shown>,
) -> laravel::Result<Json<Value>> {
    let collections = Collection::all().await?;
    let collection = find(&collections, &collection)?;

    let entry = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(entry))
        .filter(Entry::published.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    // An entry is shown as its own website shows it, unless another one is asked for by mistake.
    let website = api::website(Some(shown.site.as_deref().unwrap_or(&entry.site))).await?;

    laravel::abort_unless(website.handle == entry.site, 404)?;

    let entry = Entry::inherited(vec![entry]).await?;
    let mut shown = site::entries(&collections, collection, &entry, &website).await?;

    Ok(Json(json!({ "data": shown.pop() })))
}

fn find<'a>(collections: &'a [Collection], handle: &str) -> laravel::Result<&'a Collection> {
    collections
        .iter()
        .find(|collection| collection.handle == handle)
        .or_abort(404)
}
