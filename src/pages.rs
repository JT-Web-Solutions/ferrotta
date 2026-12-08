//! Draws the pages of the site and keeps them in the cache, so a page that was asked for once
//! is answered without touching the database again.

use std::collections::BTreeSet;

use laravel::cache;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use crate::content::Collection;
use crate::images;
use crate::lists::{self, Drawn};
use crate::locale;
use crate::models::{Entry, Term};
use crate::search;
use crate::settings::Settings;
use crate::site;
use crate::taxonomies::Taxonomy;
use crate::tree;
use crate::websites::Website;

/// How many entries one page of a collection's list shows.
const PER_PAGE: u64 = 10;

/// Counts how often the cache was cleared. Pages are stored under the count they were drawn at,
/// so raising it leaves every stored page behind at once.
const GENERATION: &str = "site-pages:generation";

/// How far a warming that's waiting or under way has got.
const WARMING: &str = "site-pages:warming";

/// What the last warming that finished stored.
const WARMED: &str = "site-pages:warmed";

/// How many pages a warming draws before it says again how far it got.
const PROGRESS_EVERY: usize = 25;

/// How long a warming that says nothing more counts as running. A deployment or a crash ends the
/// worker without a word, and the admin mustn't wait for the hour that a waiting one may take.
const SILENT_FOR: i64 = 10;

/// Where a website's search lives, unless a page of its own is at that address.
pub const SEARCH: &str = "/search";

/// Where a search's field asks what to offer while a visitor types, below the search's address.
pub const SUGGESTIONS: &str = "/suggestions";

/// How many entries a search's field offers while a visitor types.
const SUGGESTED: u64 = 6;

/// How many entries one page of a search's results shows.
const RESULTS: u64 = 10;

/// A page of the site, either drawn for this request or taken from the cache.
pub enum Shown {
    Drawn(Box<Drawn>),
    /// A page the cache keeps, and whether it was there before this request.
    Stored {
        html: String,
        hit: bool,
    },
}

/// The page at an address of the site, from the cache when the site keeps one. `host` is the
/// domain that was asked, which picks the website together with the path. `page` is the part of
/// a collection's list that's asked for, starting at 1.
pub async fn show(host: Option<&str>, path: &str, page: u64) -> laravel::Result<Option<Shown>> {
    let settings = Settings::load().await?.cache;
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);
    let path = path.as_str();

    if !settings.enabled {
        let drawn = draw_on(website, path, page).await?;

        return Ok(drawn.map(|drawn| Shown::Drawn(Box::new(drawn))));
    }

    let key = key(website, path, page).await?;

    if let Some(html) = cache::get::<String>(&key).await? {
        return Ok(Some(Shown::Stored { html, hit: true }));
    }

    let Some(drawn) = draw_on(website, path, page).await? else {
        return Ok(None);
    };

    cache::put(&key, &drawn.html, i64::from(settings.minutes).minutes()).await?;

    Ok(Some(Shown::Stored {
        html: drawn.html,
        hit: false,
    }))
}

/// The page that shows what a search found on a website, when the path is the search's address.
/// Nothing of it is kept in the cache, since every visitor searches for something else.
pub async fn search(host: Option<&str>, path: &str, terms: &str, page: u64) -> laravel::Result<Option<Drawn>> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);

    if normalized(&path) != SEARCH {
        return Ok(None);
    }

    let collections = Collection::all().await?;
    let terms = terms.trim();
    let page = page.max(1);
    let found = search::find(website, terms, page, RESULTS).await?;
    let pages = found.total.div_ceil(RESULTS).max(1);
    let results = results(&collections, website, &found.hits).await?;

    let address = website.address(SEARCH);
    let url = |page: u64| {
        let query: String = terms
            .bytes()
            .map(|byte| match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(byte).to_string(),
                b' ' => "+".to_owned(),
                byte => format!("%{byte:02X}"),
            })
            .collect();

        format!("{address}?q={query}&page={page}")
    };
    let title = locale::translate(website.locale(), "site.search.title");
    let mut data = site::plain(&collections, website, &title, SEARCH).await?;

    data["search"] = json!({ "query": terms, "results": results, "total": found.total });
    data["pagination"] = json!({
        "page": page,
        "pages": pages,
        "total": found.total,
        "previous_url": (page > 1).then(|| url(page - 1)),
        "next_url": (page < pages).then(|| url(page + 1)),
    });
    // Search engines have no use for pages of results.
    data["seo"]["noindex"] = json!(true);

    let template = format!("site.{}", site::SEARCH);

    Ok(Some(lists::draw(&collections, &template, data, website).await?))
}

/// What a search's field offers while a visitor types, when the path asks for it: the best
/// matches of the website with their titles and addresses.
pub async fn suggestions(host: Option<&str>, path: &str, terms: &str) -> laravel::Result<Option<Vec<Value>>> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);

    if normalized(&path) != format!("{SEARCH}{SUGGESTIONS}") {
        return Ok(None);
    }

    let collections = Collection::all().await?;
    let found = search::find(website, terms.trim(), 1, SUGGESTED).await?;
    let suggestions = results(&collections, website, &found.hits)
        .await?
        .into_iter()
        .map(|entry| json!({ "title": entry["title"], "url": entry["url"], "collection": entry["collection"] }))
        .collect();

    Ok(Some(suggestions))
}

/// What a search found as the site's templates take entries, each with an `excerpt` and the
/// name of its `collection`.
async fn results(
    collections: &[Collection],
    website: &Website,
    hits: &[search::Hit],
) -> laravel::Result<Vec<Map<String, Value>>> {
    let mut results = Vec::new();

    for hit in hits {
        let Some(collection) = collections
            .iter()
            .find(|collection| collection.handle == hit.entry.collection)
        else {
            continue;
        };

        let shown = site::entries(collections, collection, std::slice::from_ref(&hit.entry), website).await?;

        for mut entry in shown {
            entry.insert("excerpt".to_owned(), json!(hit.excerpt));
            entry.insert(
                "collection".to_owned(),
                json!(collection.title.in_locale(website.locale())),
            );
            results.push(entry);
        }
    }

    Ok(results)
}

/// Forgets every page the cache holds.
pub async fn clear() -> laravel::Result<()> {
    cache::increment_or_add(GENERATION, 1, 3650.days()).await?;

    Ok(())
}

/// A warming that's waiting for the queue or under way. `total` is 0 until the queue starts it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Warming {
    pub done: usize,
    pub total: usize,
    /// When it was asked for, in seconds since 1970.
    pub since: i64,
}

/// What the last warming that finished did.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Warmed {
    pub pages: usize,
    /// When it finished, in seconds since 1970.
    pub at: i64,
    pub seconds: i64,
}

/// How many of the pages the site has are in the cache right now.
#[derive(Clone, Debug, Serialize)]
pub struct Stored {
    pub pages: usize,
    pub of: usize,
}

/// Notes that a warming was handed to the queue, so the admin can show it waiting.
pub async fn queue_warming() -> laravel::Result<()> {
    let waiting = Warming {
        done: 0,
        total: 0,
        since: laravel::now().timestamp().as_second(),
    };

    // A worker that never comes leaves no note behind for longer than a warming may take.
    cache::put(WARMING, waiting, 1.hours()).await?;

    Ok(())
}

/// Forgets a warming that was asked for but won't run.
pub async fn forget_warming() -> laravel::Result<()> {
    cache::forget(WARMING).await?;

    Ok(())
}

/// The warming that's waiting or under way, if there is one.
pub async fn warming() -> laravel::Result<Option<Warming>> {
    cache::get(WARMING).await
}

/// The last warming that finished, if there was one.
pub async fn warmed() -> laravel::Result<Option<Warmed>> {
    cache::get(WARMED).await
}

/// Counts the pages of the site the cache holds.
pub async fn stored() -> laravel::Result<Stored> {
    let generation = generation().await?;
    let mut stored = Stored { pages: 0, of: 0 };

    for website in Website::all().await? {
        for (path, page) in addresses(&website).await? {
            stored.of += 1;

            if cache::has(&key_in(generation, &website, &path, page)).await? {
                stored.pages += 1;
            }
        }
    }

    Ok(stored)
}

/// Draws every page the site has and stores it, and says how many there were. With the setting
/// on, the queue then makes the smaller copies of pictures the pages offer.
pub async fn warm() -> laravel::Result<usize> {
    let since = match warming().await? {
        Some(warming) => warming.since,
        None => laravel::now().timestamp().as_second(),
    };
    // The pictures are handed on before the warming ends, so the admin never sees a gap between the two.
    let drawn = match warm_all(since).await {
        Ok((drawn, pictures)) => images::warm(pictures).await.map(|_| drawn),
        Err(error) => Err(error),
    };

    cache::forget(WARMING).await?;

    let drawn = drawn?;
    let now = laravel::now().timestamp().as_second();
    let warmed = Warmed {
        pages: drawn,
        at: now,
        seconds: now - since,
    };

    cache::put(WARMED, warmed, 3650.days()).await?;

    Ok(drawn)
}

/// Draws every page, and says how many were stored and which copies of pictures they offer.
async fn warm_all(since: i64) -> laravel::Result<(usize, BTreeSet<(i64, String)>)> {
    let settings = Settings::load().await?.cache;
    let mut addresses = Vec::new();

    for website in Website::all().await? {
        for (path, page) in self::addresses(&website).await? {
            addresses.push((website.clone(), path, page));
        }
    }

    let mut progress = Warming {
        done: 0,
        total: addresses.len(),
        since,
    };
    let mut drawn = 0;
    let mut pictures = BTreeSet::new();

    for (website, path, page) in &addresses {
        if progress.done.is_multiple_of(PROGRESS_EVERY) {
            cache::put(WARMING, &progress, SILENT_FOR.minutes()).await?;
        }

        if let Some(Drawn { html, .. }) = draw_on(website, path, *page).await? {
            let key = key(website, path, *page).await?;

            if settings.pictures {
                pictures.extend(images::variants_in(&html));
            }

            cache::put(&key, html, i64::from(settings.minutes).minutes()).await?;
            drawn += 1;
        }

        progress.done += 1;
    }

    // Handing the pictures on gets a window of its own.
    cache::put(WARMING, &progress, SILENT_FOR.minutes()).await?;

    Ok((drawn, pictures))
}

/// Every path a website answers: each published entry's page and each part of each list.
async fn addresses(website: &Website) -> laravel::Result<Vec<(String, u64)>> {
    let mut addresses = Vec::new();
    let collections = Collection::all().await?;

    for taxonomy in Taxonomy::all().await? {
        let Some(list) = taxonomy.list_path() else {
            continue;
        };

        addresses.push((list.to_owned(), 1));

        // Each term's pages depend on how many entries hold it, so the entries are read once
        // for all of the taxonomy's terms.
        let mut tagged = Vec::new();

        for collection in &collections {
            let fields = taxonomy.fields_of(collection);

            if !fields.is_empty() {
                tagged.push((fields, published_on(collection, website).await?));
            }
        }

        for term in Term::query().filter(Term::taxonomy.eq(&taxonomy.handle)).get().await? {
            let held = tagged
                .iter()
                .map(|(fields, entries)| {
                    entries
                        .iter()
                        .filter(|entry| fields.iter().any(|field| lists::holds(entry.data.get(*field), term.id)))
                        .count()
                })
                .sum::<usize>() as u64;
            let pages = held.div_ceil(PER_PAGE).max(1);

            addresses.extend(
                taxonomy
                    .url_for(&term.slug)
                    .into_iter()
                    .flat_map(|url| (1..=pages).map(move |page| (url.clone(), page))),
            );
        }
    }

    for collection in collections {
        let published = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::site.eq(&website.handle))
            .filter(Entry::published.eq(true));

        if let Some(list) = collection.list_path() {
            let pages = published.clone().count().await?.div_ceil(PER_PAGE).max(1);

            addresses.extend((1..=pages).map(|page| (list.to_owned(), page)));
        }

        for entry in published.get().await? {
            addresses.extend(collection.url_of(&entry).map(|url| (url, 1)));
        }
    }

    Ok(addresses)
}

async fn key(website: &Website, path: &str, page: u64) -> laravel::Result<String> {
    Ok(key_in(generation().await?, website, path, page))
}

async fn generation() -> laravel::Result<u64> {
    Ok(cache::get(GENERATION).await?.unwrap_or_default())
}

fn key_in(generation: u64, website: &Website, path: &str, page: u64) -> String {
    // Paths can be longer than a cache key may be, so the key holds their fingerprint.
    let fingerprint = Sha256::digest(normalized(path).as_bytes());
    let fingerprint: String = fingerprint.iter().map(|byte| format!("{byte:02x}")).collect();

    format!(
        "site-pages:{generation}{}:{}:{page}:{fingerprint}",
        process(),
        website.handle
    )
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

/// Draws what a collection puts at a path: the list of its entries, or a published entry. The
/// path picks the website, as it does for a visitor who asks no domain of a website's own.
pub async fn draw(path: &str, page: u64) -> laravel::Result<Option<Drawn>> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, None, path);

    draw_on(website, &path, page).await
}

/// Draws what a collection puts at a path inside a website.
async fn draw_on(website: &Website, path: &str, page: u64) -> laravel::Result<Option<Drawn>> {
    let collections = Collection::all().await?;

    // A list comes first, so it's never hidden by a page that happens to have the same address.
    let folder = path.trim_end_matches('/');

    if let Some(collection) = collections
        .iter()
        .find(|collection| collection.list_path() == Some(folder))
    {
        return draw_list(&collections, collection, page, website).await;
    }

    // A taxonomy's pages have a folder of their own, so they come before pages at the top of the site.
    for taxonomy in Taxonomy::all().await? {
        if taxonomy.list_path() == Some(folder) {
            let data = site::terms_page(&collections, &taxonomy, website).await?;
            let drawn = lists::draw(&collections, &site::terms_template(&taxonomy), data, website).await?;

            return Ok(Some(drawn));
        }

        if let Some(slug) = taxonomy.slug_for(path) {
            return draw_term(&collections, &taxonomy, slug, page, website).await;
        }
    }

    for collection in &collections {
        let Some(slug) = collection.slug_for(path) else {
            continue;
        };

        let entry = tree::published_at(collection, &website.handle, slug).await?;

        if let Some(entry) = Entry::inherited(entry).await?.first() {
            let data = site::page(&collections, collection, entry, website).await?;

            let template = site::template(collection, entry);

            return Ok(Some(lists::draw(&collections, &template, data, website).await?));
        }
    }

    Ok(None)
}

/// The published entries of a website that hold a term, newest first.
pub async fn entries_with(
    collections: &[Collection],
    taxonomy: &Taxonomy,
    term: &Term,
    website: &Website,
) -> laravel::Result<Vec<Entry>> {
    let mut found = Vec::new();

    for collection in collections {
        let fields = taxonomy.fields_of(collection);

        if fields.is_empty() {
            continue;
        }

        let entries = published_on(collection, website).await?;

        found.extend(
            entries
                .into_iter()
                .filter(|entry| fields.iter().any(|field| lists::holds(entry.data.get(*field), term.id))),
        );
    }

    found.sort_by_key(|entry| std::cmp::Reverse((entry.publish_at, entry.id)));

    Ok(found)
}

/// The published entries of a collection on a website, with what they inherit.
async fn published_on(collection: &Collection, website: &Website) -> laravel::Result<Vec<Entry>> {
    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::published.eq(true))
        .get()
        .await?;

    Entry::inherited(entries).await
}

/// Draws one part of a term's page: the published entries that hold the term, newest first.
async fn draw_term(
    collections: &[Collection],
    taxonomy: &Taxonomy,
    slug: &str,
    page: u64,
    website: &Website,
) -> laravel::Result<Option<Drawn>> {
    let term = Term::query()
        .filter(Term::taxonomy.eq(&taxonomy.handle))
        .filter(Term::slug.eq(slug))
        .first()
        .await?;

    let Some(term) = term else {
        return Ok(None);
    };

    let entries = entries_with(collections, taxonomy, &term, website).await?;
    let total = entries.len() as u64;
    let pages = total.div_ceil(PER_PAGE).max(1);

    if page == 0 || page > pages {
        return Ok(None);
    }

    let shown: Vec<Entry> = entries
        .into_iter()
        .skip(((page - 1) * PER_PAGE) as usize)
        .take(PER_PAGE as usize)
        .collect();
    let address = website.address(&taxonomy.url_for(&term.slug).unwrap_or_default());
    let url = |page: u64| format!("{address}?page={page}");

    let pagination = json!({
        "page": page,
        "pages": pages,
        "total": total,
        "previous_url": (page > 1).then(|| url(page - 1)),
        "next_url": (page < pages).then(|| url(page + 1)),
    });

    let data = site::term_page(collections, taxonomy, &term, &shown, pagination, website).await?;
    let drawn = lists::draw(collections, &site::term_template(taxonomy), data, website).await?;

    Ok(Some(drawn))
}

/// Draws an entry's page as it is saved, published or not, for someone working in the admin.
/// Nothing of it is kept in the cache.
pub async fn preview(collections: &[Collection], collection: &Collection, entry: &Entry) -> laravel::Result<Drawn> {
    let websites = Website::all().await?;
    // An entry whose website is gone is shown as the default website would show it.
    let website = websites
        .iter()
        .find(|website| website.handle == entry.site)
        .unwrap_or(&websites[0]);
    let shown = Entry::inherited(vec![entry.clone()]).await?;
    let entry = shown.first().unwrap_or(entry);
    let mut data = site::page(collections, collection, entry, website).await?;

    data["preview"] = json!(true);

    lists::draw(collections, &site::template(collection, entry), data, website).await
}

/// Draws one part of the list of a collection's published entries, newest first.
async fn draw_list(
    collections: &[Collection],
    collection: &Collection,
    page: u64,
    website: &Website,
) -> laravel::Result<Option<Drawn>> {
    let published = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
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
    let entries = Entry::inherited(entries).await?;

    let list = website.address(collection.list_path().unwrap_or_default());
    let url = |page: u64| format!("{list}?page={page}");

    let pagination = json!({
        "page": page,
        "pages": pages,
        "total": total,
        "previous_url": (page > 1).then(|| url(page - 1)),
        "next_url": (page < pages).then(|| url(page + 1)),
    });

    let data = site::listing(collections, collection, &entries, pagination, website).await?;

    let drawn = lists::draw(collections, &site::list_template(collection), data, website).await?;

    Ok(Some(drawn))
}
