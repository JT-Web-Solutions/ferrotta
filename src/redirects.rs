//! Redirects send visitors who ask for an address that has no page on to another one: those an
//! editor set up, and those ferrotta makes itself when an entry's address changes.

use laravel::time::Timestamp;

use crate::content::Collection;
use crate::models::{Entry, MissingPage, Redirection};
use crate::websites::Website;

/// What a source ends in when it stands for everything below an address.
const BELOW: &str = "/*";

/// What stands for the rest of the address, in a source and its target.
const REST: char = '*';

pub const MOVED_FOR_GOOD: i32 = 301;
pub const AWAY_FOR_NOW: i32 = 302;

/// How many addresses without a page are kept for a website. Scanners ask for thousands of
/// addresses that never existed, and the list is only useful while someone can read it.
const MISSING_PAGES: u64 = 500;

/// The longest address that's noted as missing.
const PATH_LENGTH: usize = 255;

/// Notes that a visitor asked for an address that has no page and no redirect, so that an editor
/// can send its visitors somewhere. Once the list is full, the address that was asked for the
/// longest time ago makes room.
pub async fn note_missing(host: Option<&str>, path: &str) -> laravel::Result<()> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);
    let path = normalized(&path);

    if path.len() > PATH_LENGTH || is_admin(path) {
        return Ok(());
    }

    let of_website = || MissingPage::query().filter(MissingPage::site.eq(&website.handle));
    let now: Timestamp = laravel::now().into();

    if let Some(mut page) = of_website().filter(MissingPage::path.eq(path)).first().await? {
        let hits = page.hits + 1;

        page.update().hits(hits).last_hit_at(now).await?;

        return Ok(());
    }

    if of_website().count().await? >= MISSING_PAGES
        && let Some(oldest) = of_website().order_by(MissingPage::last_hit_at.asc()).first().await?
    {
        oldest.delete().await?;
    }

    MissingPage::create()
        .site(website.handle.clone())
        .path(path.to_owned())
        .hits(1)
        .last_hit_at(now)
        .await?;

    Ok(())
}

/// Forgets that an address was missing, once a redirect covers it.
pub async fn forget_missing(site: &str, path: &str) -> laravel::Result<()> {
    MissingPage::query()
        .filter(MissingPage::site.eq(site))
        .filter(MissingPage::path.eq(path))
        .delete()
        .await?;

    Ok(())
}

/// Where a redirect sends a visitor.
pub struct Destination {
    pub url: String,
    pub status: u16,
}

/// Where a visitor who asked for an address without a page is sent, if a redirect covers it.
/// The address itself comes first, then the longest address with a `/*` it's below. What follows
/// the `?` is passed on unless the target brings its own.
pub async fn resolve(host: Option<&str>, path: &str, query: Option<&str>) -> laravel::Result<Option<Destination>> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);
    let path = normalized(&path);
    let of_website = || Redirection::query().filter(Redirection::site.eq(&website.handle));

    let exact = of_website().filter(Redirection::source.eq(path)).first().await?;
    let found = match exact {
        Some(redirect) => Some((redirect, "")),
        None => of_website()
            .filter(Redirection::source.ends_with(BELOW))
            .get()
            .await?
            .into_iter()
            .filter_map(|redirect| {
                let folder = redirect.source.trim_end_matches(REST);
                let rest = path.strip_prefix(folder)?;

                Some((redirect, rest))
            })
            .max_by_key(|(redirect, _)| redirect.source.len()),
    };

    let Some((mut redirect, rest)) = found else {
        return Ok(None);
    };

    let target = redirect.target.replace(REST, rest);
    let mut url = if target.starts_with('/') {
        website.address(&target)
    } else {
        target
    };

    if let Some(query) = query.filter(|query| !query.is_empty() && !url.contains('?')) {
        url = format!("{url}?{query}");
    }

    let status = redirect.status as u16;
    let hits = redirect.hits + 1;
    let now: Timestamp = laravel::now().into();

    redirect.update().hits(hits).last_hit_at(Some(now)).await?;

    Ok(Some(Destination { url, status }))
}

/// Keeps visitors on track when a published entry's slug changes: its old address leads to the
/// new one, and so does everything that led to the old one.
pub async fn follow(entry: &Entry, old_slug: &str) -> laravel::Result<()> {
    let Some(collection) = Collection::find(&entry.collection).await? else {
        return Ok(());
    };
    let (Some(old), Some(new)) = (collection.url_for(old_slug), collection.url_for(&entry.slug)) else {
        return Ok(());
    };

    moved(&entry.site, &old, &new).await
}

/// Sends the visitors of a page's old address on to its new one, and with them everything that
/// led to the old one.
pub async fn moved(site: &str, old: &str, new: &str) -> laravel::Result<()> {
    if old == new {
        return Ok(());
    }

    let of_website = || Redirection::query().filter(Redirection::site.eq(site));

    // A redirect away from the new address would hide the page that's there now.
    of_website().filter(Redirection::source.eq(new)).delete().await?;

    for mut redirect in of_website().filter(Redirection::target.eq(old)).get().await? {
        redirect.update().target(new).await?;
    }

    match of_website().filter(Redirection::source.eq(old)).first().await? {
        Some(mut redirect) => redirect.update().target(new).status(MOVED_FOR_GOOD).await,
        None => Redirection::create()
            .site(site)
            .source(old)
            .target(new)
            .status(MOVED_FOR_GOOD)
            .automatic(true)
            .await
            .map(|_| ()),
    }
}

/// An address as redirects compare it: without the slash at its end.
pub fn normalized(path: &str) -> &str {
    match path.trim_end_matches('/') {
        "" => "/",
        path => path,
    }
}

/// Whether an address can be redirected: one inside the website, outside the admin, that may end
/// in `/*`.
pub fn is_source(source: &str) -> bool {
    let fixed = source.strip_suffix(BELOW).unwrap_or(source);

    is_path(source) && !fixed.contains(REST) && source != BELOW && !is_admin(source)
}

/// Whether visitors can be sent somewhere: an address inside the website, or a whole URL.
pub fn is_target(target: &str) -> bool {
    let url = ["http://", "https://"]
        .iter()
        .any(|scheme| target.strip_prefix(scheme).is_some_and(|rest| !rest.is_empty()));

    (is_path(target) || url) && !target.contains(char::is_whitespace) && target.matches(REST).count() <= 1
}

/// Whether a source stands for everything below an address.
pub fn covers_folder(source: &str) -> bool {
    source.ends_with(BELOW)
}

fn is_path(path: &str) -> bool {
    path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains(|c: char| c.is_whitespace() || c == '?' || c == '#')
}

fn is_admin(path: &str) -> bool {
    path == "/admin" || path.starts_with("/admin/")
}
