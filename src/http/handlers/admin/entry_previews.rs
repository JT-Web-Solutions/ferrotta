use laravel::auth::Auth;
use laravel::prelude::*;

use crate::api;
use crate::content::Collection;
use crate::http::handlers::admin::entries::{self, SaveEntry};
use crate::models::{Content, Entry, User};
use crate::pages;
use crate::settings::Settings;
use crate::websites::Workspace;

/// Shows an entry's page as it is saved, whether it's published or not. A site that's built
/// elsewhere shows it itself: the preview leads there, with what lets the entry be read.
pub async fn show(Params((collection, entry)): Params<(String, i64)>, request: Request) -> laravel::Result<Response> {
    let elsewhere = Settings::load().await?.api.preview_url;
    let (collections, collection, entry) = find(&collection, entry, elsewhere.is_some()).await?;

    Workspace::of(&request).await?.check(&entry.site)?;

    let token = api::preview_token(entry.id)?;

    show_saved(&collections, &collection, entry, elsewhere, &token).await
}

/// Shows an entry as it is saved to someone who came with a link that was passed on.
pub async fn open(entry: i64, elsewhere: Option<String>, token: String) -> laravel::Result<Response> {
    let entry = Entry::find(entry).await?.or_abort(404)?;
    let (collections, collection, entry) = find(&entry.collection, entry.id, elsewhere.is_some()).await?;

    show_saved(&collections, &collection, entry, elsewhere, &token).await
}

async fn show_saved(
    collections: &[Collection],
    collection: &Collection,
    entry: Entry,
    elsewhere: Option<String>,
    token: &str,
) -> laravel::Result<Response> {
    if let Some(address) = elsewhere {
        let slug = entry.candidate().slug;
        let address = address
            .replace("{collection}", &collection.handle)
            .replace("{id}", &entry.id.to_string())
            .replace("{slug}", &slug)
            .replace("{site}", &entry.site)
            .replace("{token}", token);

        return Ok(Redirect::to(address).into_response());
    }

    // A preview shows what the entry is to hold, which may not be live yet.
    draw(collections, collection, &entry.with_candidate()).await
}

/// Shows an entry's page as it would be with what the form holds, without saving any of it.
pub async fn store(
    Params((collection, entry)): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    form: Valid<SaveEntry>,
) -> laravel::Result<Response> {
    let (collections, collection, mut entry) = find(&collection, entry, false).await?;

    Workspace::with(&auth, &session).await?.check(&entry.site)?;

    // The form's values go through the same rules as when saving, so the preview never shows
    // what couldn't be saved.
    let Content {
        title,
        slug,
        template,
        data,
    } = entries::check(&collection, &form, &entry.site, Some(&entry))
        .await?
        .content();

    (entry.title, entry.slug, entry.template, entry.data) = (title, slug, template, data);

    draw(&collections, &collection, &entry).await
}

/// The entry of a collection that has pages, with every collection to draw its page with. A site
/// built elsewhere may show entries of any collection.
async fn find(collection: &str, entry: i64, anywhere: bool) -> laravel::Result<(Vec<Collection>, Collection, Entry)> {
    let collections = Collection::all().await?;
    let collection = collections
        .iter()
        .find(|known| known.handle == collection)
        .filter(|collection| anywhere || collection.route.is_some())
        .cloned()
        .or_abort(404)?;

    let entry = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(entry))
        .first()
        .await?
        .or_abort(404)?;

    Ok((collections, collection, entry))
}

async fn draw(collections: &[Collection], collection: &Collection, entry: &Entry) -> laravel::Result<Response> {
    let page = pages::preview(collections, collection, entry).await?;

    Ok(page
        .into_response()
        .with_headers([("x-robots-tag", "noindex, nofollow"), ("cache-control", "no-store")]))
}
