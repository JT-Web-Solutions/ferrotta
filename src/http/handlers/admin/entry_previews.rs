use laravel::prelude::*;

use crate::content::Collection;
use crate::models::Entry;
use crate::pages;
use crate::websites::Workspace;

/// Shows an entry's page as it is saved, whether it's published or not.
pub async fn show(Params((collection, entry)): Params<(String, i64)>, request: Request) -> laravel::Result<Response> {
    let collections = Collection::all().await?;
    let collection = collections
        .iter()
        .find(|known| known.handle == collection)
        .filter(|collection| collection.route.is_some())
        .or_abort(404)?;

    let entry = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(entry))
        .first()
        .await?
        .or_abort(404)?;

    Workspace::of(&request).await?.check(&entry.site)?;

    let page = pages::preview(&collections, collection, &entry).await?;

    Ok(page
        .into_response()
        .with_headers([("x-robots-tag", "noindex, nofollow"), ("cache-control", "no-store")]))
}
