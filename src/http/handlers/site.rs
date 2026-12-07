use laravel::prelude::*;
use laravel::view::Html;

use crate::content::FEED;
use crate::feeds;
use crate::http::handlers::welcome;
use crate::pages::{self, Shown};
use crate::redirects;

/// Says whether a page came from the page cache, so the cache can be checked from outside.
const PAGE_CACHE: &str = "x-page-cache";

#[laravel::query]
pub struct Wanted {
    /// The part of a collection's list to show. Anything that's no number means the first part.
    page: Option<String>,
    /// What a visitor searches for, on the page of the search.
    q: Option<String>,
}

/// Shows what a collection puts at the requested path: the list of its entries, or a published entry.
pub async fn show(Query(wanted): Query<Wanted>, request: Request) -> laravel::Result<Response> {
    let path = request.path();
    let page = wanted.page.and_then(|page| page.parse().ok()).unwrap_or(1);

    match pages::show(request.header("host"), path, page).await? {
        Some(Shown::Drawn(view)) => return Ok((*view).into_response()),
        Some(Shown::Stored { html, hit }) => {
            return Ok(Html::raw(html)
                .with_header(PAGE_CACHE, if hit { "hit" } else { "miss" })
                .into_response());
        }
        None => {}
    }

    if path.ends_with(FEED)
        && let Some(feed) = feeds::show(request.header("host"), path).await?
    {
        return Ok(feed
            .with_header("content-type", "application/atom+xml; charset=utf-8")
            .into_response());
    }

    let terms = wanted.q.unwrap_or_default();

    if let Some(suggestions) = pages::suggestions(request.header("host"), path, &terms).await? {
        return Ok(Json(suggestions).into_response());
    }

    if let Some(found) = pages::search(request.header("host"), path, &terms, page).await? {
        return Ok(found.into_response());
    }

    // A site without a home page of its own keeps the welcome page.
    if path == "/" {
        return Ok(welcome::show().await.into_response());
    }

    let url = request.full_url();
    let query = url.split_once('?').map(|(_, query)| query);

    if let Some(destination) = redirects::resolve(request.header("host"), path, query).await? {
        return Ok(Redirect::to(destination.url).status(destination.status).into_response());
    }

    // Two visitors asking for the same new address at once may collide; neither should get an
    // error instead of the page that says there's nothing here.
    let _ = redirects::note_missing(request.header("host"), path).await;

    laravel::abort!(404)
}
