use laravel::prelude::*;
use serde_json::json;

use crate::config::services::Site;
use crate::content::Collection;
use crate::http::handlers::welcome;
use crate::models::Entry;
use crate::site;

/// How many entries one page of a collection's list shows.
const PER_PAGE: u64 = 10;

/// Shows what a collection puts at the requested path: the list of its entries, or a published entry.
pub async fn show(request: Request) -> laravel::Result<Response> {
    let path = request.path();
    let collections = Collection::all().await?;
    let locale = laravel::config().section::<Site>().locale.clone();

    // A list comes first, so it's never hidden by a page that happens to have the same address.
    let folder = path.trim_end_matches('/');

    if let Some(collection) = collections
        .iter()
        .find(|collection| collection.list_path() == Some(folder))
    {
        return list(&collections, collection, &locale).await;
    }

    for collection in &collections {
        let Some(slug) = collection.slug_for(path) else {
            continue;
        };

        let entry = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::slug.eq(slug))
            .filter(Entry::published.eq(true))
            .first()
            .await?;

        if let Some(entry) = entry {
            let page = site::page(&collections, collection, &entry, &locale).await?;

            return Ok(view(site::template(collection, &entry), page).into_response());
        }
    }

    // A site without a home page of its own keeps the welcome page.
    if path == "/" {
        return Ok(welcome::show().await.into_response());
    }

    laravel::abort!(404)
}

/// Lists a collection's published entries, newest first.
async fn list(collections: &[Collection], collection: &Collection, locale: &str) -> laravel::Result<Response> {
    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::published.eq(true))
        .order_by(Entry::publish_at.desc())
        .order_by(Entry::id.desc())
        .paginate(PER_PAGE)
        .await?;

    // A page past the end is no page, except the first one of a list that's still empty.
    if entries.items().is_empty() && entries.current_page() > 1 {
        laravel::abort!(404);
    }

    let pagination = json!({
        "page": entries.current_page(),
        "pages": entries.last_page(),
        "total": entries.total(),
        "previous_url": entries.previous_page_url(),
        "next_url": entries.next_page_url(),
    });

    let page = site::listing(collections, collection, entries.items(), pagination, locale).await?;

    Ok(view(site::list_template(collection), page).into_response())
}
