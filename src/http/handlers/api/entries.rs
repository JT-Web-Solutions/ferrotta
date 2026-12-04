use laravel::prelude::*;
use serde_json::{Map, Value, json};

use crate::api;
use crate::content::Collection;
use crate::http::handlers::api as shared;
use crate::models::Entry;
use crate::site;

const PER_PAGE: u64 = 25;
const MOST_PER_PAGE: u64 = 100;

#[laravel::query]
pub struct Listed {
    /// The website's handle. Without it, the default website answers.
    site: Option<String>,
    page: Option<u64>,
    /// How many entries a page holds, up to 100.
    per_page: Option<u64>,
    /// What the entries are ordered by: `published_at`, `updated_at`, or `title`. A `-` in front
    /// turns the order around. Without it, the entry published last comes first.
    sort: Option<String>,
    /// Only the entry with this slug.
    slug: Option<String>,
    /// The fields to give out, separated by commas. Without it, all of them.
    fields: Option<String>,
}

#[laravel::query]
pub struct Shown {
    site: Option<String>,
    fields: Option<String>,
    /// What the admin's preview hands out, to read an entry as it is saved.
    preview: Option<String>,
}

/// The published entries of a collection on a website, as the site's templates see them.
pub async fn index(
    Params(collection): Params<String>,
    Query(listed): Query<Listed>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let collections = Collection::all().await?;
    let collection = find(&collections, &collection)?;
    let website = shared::website(listed.site.as_deref()).await?;
    let filters = api::filters(&request);
    let per_page = listed.per_page.unwrap_or(PER_PAGE).clamp(1, MOST_PER_PAGE);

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
    }
    .order_by(Entry::id.desc());

    // Fields live in one column, which the database can't look into, so filters by them are
    // applied to the entries as they're shown.
    let (mut shown, page, total) = if filters.is_empty() {
        let page = entries.paginate(per_page).await?;
        let found = Entry::inherited(page.items().to_vec()).await?;

        (
            site::entries(&collections, collection, &found, &website).await?,
            page.current_page(),
            page.total(),
        )
    } else {
        let found = Entry::inherited(entries.get().await?).await?;
        let mut shown = site::entries(&collections, collection, &found, &website).await?;

        shown.retain(|entry| filters.iter().all(|filter| filter.allows(entry)));

        let total = shown.len() as u64;
        let page = listed.page.unwrap_or(1).max(1);
        let shown = shown
            .into_iter()
            .skip(((page - 1) * per_page) as usize)
            .take(per_page as usize)
            .collect();

        (shown, page, total)
    };

    for entry in &mut shown {
        only(entry, listed.fields.as_deref());
    }

    Ok(Json(json!({
        "data": shown,
        "meta": {
            "page": page,
            "per_page": per_page,
            "pages": total.div_ceil(per_page).max(1),
            "total": total,
        },
    })))
}

/// One published entry by its id. With what the admin's preview hands out, the entry as it is
/// saved, whether it's published or not.
pub async fn show(
    Params((collection, entry)): Params<(String, i64)>,
    Query(shown): Query<Shown>,
) -> laravel::Result<Response> {
    let collections = Collection::all().await?;
    let collection = find(&collections, &collection)?;
    let previewed = shown
        .preview
        .as_deref()
        .is_some_and(|token| api::allows_preview(entry, token));

    let entry = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(entry))
        .first()
        .await?
        .filter(|entry| entry.published || previewed)
        .or_abort(404)?;

    // An entry is shown as its own website shows it, unless another one is asked for by mistake.
    let website = shared::website(Some(shown.site.as_deref().unwrap_or(&entry.site))).await?;

    laravel::abort_unless(website.handle == entry.site, 404)?;

    let entry = if previewed { entry.with_candidate() } else { entry };
    let entry = Entry::inherited(vec![entry]).await?;
    let mut data = site::entries(&collections, collection, &entry, &website)
        .await?
        .pop()
        .or_abort(404)?;

    only(&mut data, shown.fields.as_deref());

    let response = Json(json!({ "data": data })).into_response();

    Ok(match previewed {
        true => response.with_header("cache-control", "no-store"),
        false => response,
    })
}

/// Leaves an entry the fields that were asked for, and its id to tell it by.
fn only(entry: &mut Map<String, Value>, fields: Option<&str>) {
    let Some(fields) = fields else {
        return;
    };

    let wanted: Vec<&str> = fields.split(',').map(str::trim).collect();

    entry.retain(|field, _| field == "id" || wanted.contains(&field.as_str()));
}

fn find<'a>(collections: &'a [Collection], handle: &str) -> laravel::Result<&'a Collection> {
    collections
        .iter()
        .find(|collection| collection.handle == handle)
        .or_abort(404)
}
