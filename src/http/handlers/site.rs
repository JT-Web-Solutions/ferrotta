use laravel::prelude::*;

use crate::config::services::Site;
use crate::content::Collection;
use crate::http::handlers::welcome;
use crate::models::Entry;
use crate::site;

/// Shows the published entry whose collection puts it at the requested path.
pub async fn show(request: Request) -> laravel::Result<Response> {
    let path = request.path();
    let collections = Collection::all().await?;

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
            let locale = laravel::config().section::<Site>().locale.clone();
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
