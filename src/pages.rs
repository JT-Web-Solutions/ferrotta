//! Draws the pages of the site and keeps them in the cache, so a page that was asked for once
//! is answered without touching the database again.

use laravel::cache;
use laravel::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::config::services::Site;
use crate::content::Collection;
use crate::lists::{self, Drawn};
use crate::models::Entry;
use crate::settings::Settings;
use crate::site;

/// How many entries one page of a collection's list shows.
const PER_PAGE: u64 = 10;

/// Counts how often the cache was cleared. Pages are stored under the count they were drawn at,
/// so raising it leaves every stored page behind at once.
const GENERATION: &str = "site-pages:generation";

/// A page of the site, either drawn for this request or taken from the cache.
pub enum Shown {
    Drawn(Box<Drawn>),
    Stored(String),
}

/// The page at a path of the site, from the cache when the site keeps one. `page` is the part of
/// a collection's list that's asked for, starting at 1.
pub async fn show(path: &str, page: u64) -> laravel::Result<Option<Shown>> {
    let settings = Settings::load().await?.cache;

    if !settings.enabled {
        return Ok(draw(path, page).await?.map(|drawn| Shown::Drawn(Box::new(drawn))));
    }

    let key = key(path, page).await?;

    if let Some(html) = cache::get::<String>(&key).await? {
        return Ok(Some(Shown::Stored(html)));
    }

    let Some(drawn) = draw(path, page).await? else {
        return Ok(None);
    };

    cache::put(&key, &drawn.html, i64::from(settings.minutes).minutes()).await?;

    Ok(Some(Shown::Stored(drawn.html)))
}

/// Forgets every page the cache holds.
pub async fn clear() -> laravel::Result<()> {
    cache::increment_or_add(GENERATION, 1, 3650.days()).await?;

    Ok(())
}

/// Draws every page the site has and stores it, and says how many there were.
pub async fn warm() -> laravel::Result<usize> {
    let settings = Settings::load().await?.cache;
    let addresses = addresses().await?;
    let mut drawn = 0;

    for (path, page) in addresses {
        if let Some(Drawn { html, .. }) = draw(&path, page).await? {
            cache::put(&key(&path, page).await?, html, i64::from(settings.minutes).minutes()).await?;
            drawn += 1;
        }
    }

    Ok(drawn)
}

/// Every address the site answers: each published entry's page and each part of each list.
async fn addresses() -> laravel::Result<Vec<(String, u64)>> {
    let mut addresses = Vec::new();

    for collection in Collection::all().await? {
        let published = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::published.eq(true));

        if let Some(list) = collection.list_path() {
            let pages = published.clone().count().await?.div_ceil(PER_PAGE).max(1);

            addresses.extend((1..=pages).map(|page| (list.to_owned(), page)));
        }

        for entry in published.get().await? {
            addresses.extend(collection.url_for(&entry.slug).map(|url| (url, 1)));
        }
    }

    Ok(addresses)
}

async fn key(path: &str, page: u64) -> laravel::Result<String> {
    let generation: u64 = cache::get(GENERATION).await?.unwrap_or_default();
    // Paths can be longer than a cache key may be, so the key holds their fingerprint.
    let fingerprint = Sha256::digest(normalized(path).as_bytes());
    let fingerprint: String = fingerprint.iter().map(|byte| format!("{byte:02x}")).collect();

    Ok(format!("site-pages:{generation}{}:{page}:{fingerprint}", process()))
}

/// While Vite's dev server runs, a page carries its tags and the ID of this process, and the
/// browser reloads until that ID matches. A page stored by an earlier process would keep its old
/// ID and reload forever, so each process keeps pages of its own for that time.
fn process() -> String {
    if laravel::config().app.public_path("hot").exists() {
        format!(":dev-{}", std::process::id())
    } else {
        String::new()
    }
}

/// A path without the slash at its end, which leads to the same page.
fn normalized(path: &str) -> &str {
    match path.trim_end_matches('/') {
        "" => "/",
        path => path,
    }
}

/// Draws what a collection puts at a path: the list of its entries, or a published entry.
pub async fn draw(path: &str, page: u64) -> laravel::Result<Option<Drawn>> {
    let collections = Collection::all().await?;
    let locale = laravel::config().section::<Site>().locale.clone();

    // A list comes first, so it's never hidden by a page that happens to have the same address.
    let folder = path.trim_end_matches('/');

    if let Some(collection) = collections
        .iter()
        .find(|collection| collection.list_path() == Some(folder))
    {
        return draw_list(&collections, collection, page, &locale).await;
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
            let data = site::page(&collections, collection, &entry, &locale).await?;

            let template = site::template(collection, &entry);

            return Ok(Some(lists::draw(&collections, &template, data, &locale).await?));
        }
    }

    Ok(None)
}

/// Draws an entry's page as it is saved, published or not, for someone working in the admin.
/// Nothing of it is kept in the cache.
pub async fn preview(collections: &[Collection], collection: &Collection, entry: &Entry) -> laravel::Result<Drawn> {
    let locale = laravel::config().section::<Site>().locale.clone();
    let mut data = site::page(collections, collection, entry, &locale).await?;

    data["preview"] = json!(true);

    lists::draw(collections, &site::template(collection, entry), data, &locale).await
}

/// Draws one part of the list of a collection's published entries, newest first.
async fn draw_list(
    collections: &[Collection],
    collection: &Collection,
    page: u64,
    locale: &str,
) -> laravel::Result<Option<Drawn>> {
    let published = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::published.eq(true));

    let total = published.clone().count().await?;
    let pages = total.div_ceil(PER_PAGE).max(1);

    // A page past the end is no page.
    if page == 0 || page > pages {
        return Ok(None);
    }

    let entries = published
        .order_by(Entry::publish_at.desc())
        .order_by(Entry::id.desc())
        .for_page(page, PER_PAGE)
        .get()
        .await?;

    let list = collection.list_path().unwrap_or_default();
    let url = |page: u64| format!("{list}?page={page}");

    let pagination = json!({
        "page": page,
        "pages": pages,
        "total": total,
        "previous_url": (page > 1).then(|| url(page - 1)),
        "next_url": (page < pages).then(|| url(page + 1)),
    });

    let data = site::listing(collections, collection, &entries, pagination, locale).await?;

    let drawn = lists::draw(collections, &site::list_template(collection), data, locale).await?;

    Ok(Some(drawn))
}
