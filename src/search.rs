//! The search of the site. Every published entry with a page has a document that holds its text,
//! which is searched in the database or, when `SEARCH_ENGINE` names one, by a search service.

use std::collections::HashMap;

use laravel::config::search::Search;
use laravel::process;
use serde_json::{Map, Value};

use crate::admin_search;
use crate::content::{BLOCK_TYPE, Collection, Field, FieldType};
use crate::models::{AdminSearchDocument, Entry, SearchDocument};
use crate::site;
use crate::websites::Website;

/// How many words of a search count. More would only make the search slower.
const WORDS: usize = 8;

/// The most documents a search weighs against each other.
const CANDIDATES: u64 = 1000;

/// About how many characters of an entry's text are shown with a result.
const EXCERPT: usize = 220;

/// One entry a search found.
pub struct Hit {
    pub entry: Entry,
    /// The part of the entry's text that holds what was searched for.
    pub excerpt: String,
}

/// One part of what a search found, and how many entries it found in all.
pub struct Found {
    pub hits: Vec<Hit>,
    pub total: u64,
}

/// Whether the site searches its own database, and not a search service.
pub fn in_database() -> bool {
    engine() == "database"
}

/// The name of the engine that searches, as `SEARCH_ENGINE` gives it.
pub fn engine() -> String {
    laravel::config().section::<Search>().engine.driver().to_owned()
}

/// The words of a search in lowercase, as the search in the database compares them.
pub fn words_of(terms: &str) -> Vec<String> {
    let mut words: Vec<String> = terms.to_lowercase().split_whitespace().map(str::to_owned).collect();

    words.dedup();
    words.truncate(WORDS);

    words
}

/// The published entries of a website that hold what was searched for, the best matches first.
/// `page` is the part of the results that's asked for, starting at 1.
pub async fn find(website: &Website, terms: &str, page: u64, per_page: u64) -> laravel::Result<Found> {
    let words = words_of(terms);

    if words.is_empty() {
        return Ok(Found {
            hits: Vec::new(),
            total: 0,
        });
    }

    let documents = if in_database() {
        matching(website, &words).await?
    } else {
        match ranked_by_service(website, terms).await {
            Ok(documents) => documents,
            // A service that's down or not set up yet shouldn't take the site's search with it.
            Err(error) => {
                laravel::report(error);

                matching(website, &words).await?
            }
        }
    };

    let total = documents.len() as u64;
    let shown: Vec<SearchDocument> = documents
        .into_iter()
        .skip((page.saturating_sub(1) * per_page) as usize)
        .take(per_page as usize)
        .collect();
    let entries = Entry::query()
        .filter(Entry::id.is_in(shown.iter().map(|document| document.entry_id).collect::<Vec<_>>()))
        .filter(Entry::published.eq(true))
        .get()
        .await?;
    let mut entries: HashMap<i64, Entry> = Entry::inherited(entries)
        .await?
        .into_iter()
        .map(|entry| (entry.id, entry))
        .collect();

    let hits = shown
        .into_iter()
        .filter_map(|document| {
            Some(Hit {
                entry: entries.remove(&document.entry_id)?,
                excerpt: excerpt(&document.body, &words),
            })
        })
        .collect();

    Ok(Found { hits, total })
}

/// The documents of a website the search service finds, in the order it ranks them.
async fn ranked_by_service(website: &Website, terms: &str) -> laravel::Result<Vec<SearchDocument>> {
    let ids = SearchDocument::search(terms.trim())
        .filter(SearchDocument::site.eq(&website.handle))
        .limit(CANDIDATES)
        .keys()
        .await?;
    let mut found: HashMap<i64, SearchDocument> = SearchDocument::query()
        .filter(SearchDocument::id.is_in(ids.clone()))
        .get()
        .await?
        .into_iter()
        .map(|document| (document.id, document))
        .collect();

    Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
}

/// The documents of a website that hold every word, ordered by how well they fit: words in the
/// title count most, then how often the words appear, then how new the entry is.
async fn matching(website: &Website, words: &[String]) -> laravel::Result<Vec<SearchDocument>> {
    let mut query = SearchDocument::query().filter(SearchDocument::site.eq(&website.handle));

    for word in words {
        query = query.filter(SearchDocument::words.contains(word));
    }

    let mut documents = query.limit(CANDIDATES).get().await?;

    documents.sort_by_key(|document| {
        std::cmp::Reverse((
            weight(&document.title, &document.words, words),
            document.publish_at,
            document.id,
        ))
    });

    Ok(documents)
}

/// How well a document fits the words of a search. `text` is its title and body in lowercase.
pub fn weight(title: &str, text: &str, words: &[String]) -> usize {
    let title = title.to_lowercase();
    let mut weight = if title.contains(&words.join(" ")) { 20 } else { 0 };

    for word in words {
        if title.contains(word.as_str()) {
            weight += 10;
        }

        weight += text.matches(word.as_str()).take(5).count();
    }

    weight
}

/// The part of a text around the first word that was searched for, or its beginning.
fn excerpt(body: &str, words: &[String]) -> String {
    let characters: Vec<char> = body.chars().collect();
    let lowered: Vec<char> = characters.iter().flat_map(|c| c.to_lowercase().next()).collect();
    let first = words
        .iter()
        .filter_map(|word| {
            let word: Vec<char> = word.chars().collect();

            lowered.windows(word.len().max(1)).position(|window| window == word)
        })
        .min()
        .unwrap_or(0);

    // The excerpt starts a little before the word, at the beginning of a word.
    let mut start = first.saturating_sub(EXCERPT / 3);

    while start > 0 && start < first && !characters[start - 1].is_whitespace() {
        start += 1;
    }

    let mut end = (start + EXCERPT).min(characters.len());

    while end < characters.len() && !characters[end].is_whitespace() {
        end += 1;
    }

    let text: String = characters[start..end].iter().collect();
    let before = if start > 0 { "… " } else { "" };
    let after = if end < characters.len() { " …" } else { "" };

    format!("{before}{}{after}", text.trim())
}

/// Brings the documents of an entry up to date, and those of the entries on other websites that
/// take values over from it. An entry that isn't published, has no page, or asks search engines
/// to stay away has no document.
pub async fn refresh(entry: i64) -> laravel::Result<()> {
    let collections = Collection::all().await?;
    let followers = Entry::query().filter(Entry::origin_id.eq(entry)).get().await?;

    refresh_one(&collections, entry).await?;

    for follower in followers {
        refresh_one(&collections, follower.id).await?;
    }

    Ok(())
}

/// Writes every entry's document anew and drops those of entries that are gone, does the same
/// for the admin's search, and says how many documents the site's search has.
pub async fn rebuild() -> laravel::Result<u64> {
    let collections = Collection::all().await?;
    let ids: Vec<i64> = Entry::query().get().await?.into_iter().map(|entry| entry.id).collect();

    for id in &ids {
        refresh_one(&collections, *id).await?;
    }

    let orphans = SearchDocument::query()
        .filter(SearchDocument::entry_id.is_not_in(ids))
        .get()
        .await?;

    for orphan in orphans {
        orphan.delete().await?;
    }

    admin_search::rebuild().await?;

    if !in_database() {
        set_up_indexes().await?;
        // A search service only hears of documents that change, so it's given all of them once more.
        laravel::search::sync(SearchDocument::query()).await?;
        laravel::search::sync(AdminSearchDocument::query()).await?;
    }

    SearchDocument::query().count().await
}

/// Creates the service's indexes and tells it which values searches filter by. A service such as
/// Meilisearch turns filtered searches down until it knows. Only the framework's command does
/// this, so it runs as the application itself would from a terminal.
async fn set_up_indexes() -> laravel::Result<()> {
    let application = std::env::current_exe()?.into_os_string();

    process::run([application, "search:index".into()])
        .await?
        .ensure_successful()?;

    Ok(())
}

async fn refresh_one(collections: &[Collection], id: i64) -> laravel::Result<()> {
    let entry = Entry::query().filter(Entry::id.eq(id)).get().await?;
    let entry = Entry::inherited(entry).await?.into_iter().next();
    let existing = SearchDocument::query()
        .filter(SearchDocument::entry_id.eq(id))
        .first()
        .await?;
    let searched = entry.as_ref().and_then(|entry| {
        let collection = collections
            .iter()
            .find(|collection| collection.handle == entry.collection)?;

        (entry.published && collection.route.is_some() && !site::hides(entry)).then_some((collection, entry))
    });

    let Some((collection, entry)) = searched else {
        if let Some(document) = existing {
            document.delete().await?;
        }

        return Ok(());
    };

    let body = text_of(collection, &entry.data);
    let words = format!("{}\n{body}", entry.title).to_lowercase();

    match existing {
        Some(mut document) => {
            document
                .update()
                .site(&entry.site)
                .collection(&entry.collection)
                .title(&entry.title)
                .body(body)
                .words(words)
                .publish_at(entry.publish_at)
                .await
        }
        None => SearchDocument::create()
            .entry_id(entry.id)
            .site(&entry.site)
            .collection(&entry.collection)
            .title(&entry.title)
            .body(body)
            .words(words)
            .publish_at(entry.publish_at)
            .await
            .map(|_| ()),
    }
}

/// The text an entry holds in its fields, without markup: what its page says in words.
pub fn text_of(collection: &Collection, data: &Value) -> String {
    let fields: Vec<&Field> = collection.all_fields().collect();
    let mut texts = Vec::new();

    if let Some(values) = data.as_object() {
        gather(&fields, values, &mut texts);
    }

    texts.join("\n")
}

fn gather(fields: &[&Field], values: &Map<String, Value>, texts: &mut Vec<String>) {
    for field in fields {
        let Some(value) = values.get(&field.handle) else {
            continue;
        };

        match field.kind {
            FieldType::Text | FieldType::Textarea | FieldType::Markdown => {
                texts.extend(value.as_str().map(plain).filter(|text| !text.is_empty()));
            }
            FieldType::Richtext => {
                texts.extend(value.as_str().map(without_tags).filter(|text| !text.is_empty()));
            }
            FieldType::List => {
                texts.extend(
                    value
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .map(plain),
                );
            }
            FieldType::Table => {
                let cells = value
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_array)
                    .flatten();

                texts.extend(
                    cells
                        .filter_map(Value::as_str)
                        .filter(|cell| !cell.is_empty())
                        .map(plain),
                );
            }
            FieldType::Group => {
                let rows = value.as_array().into_iter().flatten().filter_map(Value::as_object);
                let inner: Vec<&Field> = field.fields.iter().collect();

                for row in rows {
                    gather(&inner, row, texts);
                }
            }
            FieldType::Blocks => {
                let blocks = value.as_array().into_iter().flatten().filter_map(Value::as_object);

                for block in blocks {
                    let kind = block.get(BLOCK_TYPE).and_then(Value::as_str);

                    if let Some(set) = field.sets.iter().find(|set| Some(set.handle.as_str()) == kind) {
                        gather(&set.fields.iter().collect::<Vec<_>>(), block, texts);
                    }
                }
            }
            _ => {}
        }
    }
}

/// A text with every run of whitespace as one space.
fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The words of a piece of HTML, without its tags.
fn without_tags(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut in_tag = false;

    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            // A tag ends a word, as in `<p>one</p><p>two</p>`.
            '>' if in_tag => {
                in_tag = false;
                text.push(' ');
            }
            c if !in_tag => text.push(c),
            _ => {}
        }
    }

    let text = text
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");

    plain(&text)
}
