use laravel::prelude::*;
use serde::Serialize;

use crate::content::Collection;
use crate::models::Entry;
use crate::websites::Website;

const LIMIT: u64 = 20;

#[laravel::query]
pub struct Wanted {
    /// Text to look for in titles.
    search: Option<String>,
    /// Comma-separated ids to look up instead, such as the entries a field already links.
    ids: Option<String>,
}

#[derive(Serialize)]
pub struct EntryOption {
    id: i64,
    title: String,
    published: bool,
}

/// The entries of a collection that an `entries` field can link to: those of the website being
/// worked on. Entries a field already links are found on whichever website they are.
pub async fn index(
    Params(collection): Params<String>,
    Query(wanted): Query<Wanted>,
    request: Request,
) -> laravel::Result<Json<Vec<EntryOption>>> {
    let collection = Collection::find(&collection).await?.or_abort(404)?;
    let mut entries = Entry::query().filter(Entry::collection.eq(&collection.handle));

    if let Some(ids) = &wanted.ids {
        let ids: Vec<i64> = ids.split(',').filter_map(|id| id.trim().parse().ok()).collect();

        entries = entries.filter(Entry::id.is_in(ids));
    } else {
        let websites = Website::all().await?;

        entries = entries.filter(Entry::site.eq(&Website::chosen(&websites, &request).handle));

        if let Some(search) = wanted
            .search
            .as_deref()
            .map(str::trim)
            .filter(|search| !search.is_empty())
        {
            entries = entries.filter(Entry::title.contains(search));
        }

        entries = entries.limit(LIMIT);
    }

    let options = entries
        .order_by(Entry::title)
        .get()
        .await?
        .into_iter()
        .map(|entry| EntryOption {
            id: entry.id,
            title: entry.title,
            published: entry.published,
        })
        .collect();

    Ok(Json(options))
}
