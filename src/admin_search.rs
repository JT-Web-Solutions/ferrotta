//! The search of the admin. It finds what editors work on: entries with their drafts, terms,
//! files, and users, each with a document of its own, and the collections, taxonomies, global
//! sets, and forms by their names. Everyone finds only what their role lets them open.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use crate::content::Collection;
use crate::forms::Form;
use crate::globals::GlobalSet;
use crate::models::{AdminSearchDocument, Asset, Entry, Term, User};
use crate::roles::Role;
use crate::search;
use crate::taxonomies::Taxonomy;
use crate::websites::Workspace;

pub const ENTRY: &str = "entry";
pub const TERM: &str = "term";
pub const ASSET: &str = "asset";
pub const USER: &str = "user";

/// The most documents a search weighs against each other.
const CANDIDATES: u64 = 200;

/// The most entries, terms, files, and users a search shows while typing.
const SHOWN: usize = 10;

/// The most of them the page of results shows.
const LISTED: usize = 50;

/// The most entries of one collection whose text a search of its list goes through.
const ENTRIES: u64 = 2000;

/// The most collections, taxonomies, global sets, and forms a search shows.
const SECTIONS: usize = 4;

/// One thing a search found, and where the admin shows it.
#[derive(Debug, Serialize)]
pub struct Found {
    /// What was found, such as `entry` or `collection`, which the admin names in its language.
    pub kind: &'static str,
    pub title: String,
    /// What sets it apart from others of the same name, such as an entry's collection.
    pub context: String,
    pub url: String,
    /// The part of its text that holds what was searched for, on the page of results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt: Option<String>,
}

/// What the admin holds for a search, as far as a role reaches: the parts of the admin whose
/// names fit first, then the best matches among entries, terms, files, and users.
pub async fn find(role: &Role, workspace: &Workspace, locale: &str, terms: &str) -> laravel::Result<Vec<Found>> {
    gather(role, workspace, locale, terms, SHOWN, false).await
}

/// The same for the page of results: more of them, each with the text around what was found.
pub async fn find_all(role: &Role, workspace: &Workspace, locale: &str, terms: &str) -> laravel::Result<Vec<Found>> {
    gather(role, workspace, locale, terms, LISTED, true).await
}

async fn gather(
    role: &Role,
    workspace: &Workspace,
    locale: &str,
    terms: &str,
    shown: usize,
    excerpts: bool,
) -> laravel::Result<Vec<Found>> {
    let words = search::words_of(terms);

    if words.is_empty() {
        return Ok(Vec::new());
    }

    let collections = Collection::all().await?;
    let taxonomies = Taxonomy::all().await?;
    let mut found = sections(role, locale, &words, &collections, &taxonomies).await?;

    found.truncate(SECTIONS);

    let documents = if search::in_database() {
        matching(&words).await?
    } else {
        match ranked_by_service(terms).await {
            Ok(documents) => documents,
            // A service that's down or not set up yet shouldn't take the admin's search with it.
            Err(error) => {
                laravel::report(error);

                matching(&words).await?
            }
        }
    };

    let shown = documents
        .into_iter()
        .filter_map(|document| {
            let (allowed, context, url) = match document.kind.as_str() {
                ENTRY => (
                    role.edits_entries_of(&document.scope) && workspace.includes(&document.site),
                    in_collection(&collections, &document, workspace, locale),
                    format!(
                        "/admin/collections/{}/entries/{}/edit",
                        document.scope, document.record_id
                    ),
                ),
                TERM => (
                    role.allows("taxonomies.edit"),
                    taxonomies
                        .iter()
                        .find(|taxonomy| taxonomy.handle == document.scope)
                        .map(|taxonomy| taxonomy.title.in_locale(locale))
                        .unwrap_or_default(),
                    format!("/admin/taxonomies/{}/terms/{}/edit", document.scope, document.record_id),
                ),
                ASSET => (
                    role.allows("assets.edit"),
                    String::new(),
                    format!("/admin/assets/{}/edit", document.record_id),
                ),
                USER => (
                    role.allows("users"),
                    document.body.clone(),
                    format!("/admin/users/{}/edit", document.record_id),
                ),
                _ => return None,
            };

            allowed.then(|| Found {
                kind: kind_of(&document.kind),
                excerpt: excerpts.then(|| excerpt(&document.body, &words)).flatten(),
                title: document.title,
                context,
                url,
            })
        })
        .take(shown);

    found.extend(shown);

    Ok(found)
}

fn kind_of(kind: &str) -> &'static str {
    match kind {
        TERM => TERM,
        ASSET => ASSET,
        USER => USER,
        _ => ENTRY,
    }
}

/// The name of an entry's collection, with its website's name for whoever works on several.
fn in_collection(
    collections: &[Collection],
    document: &AdminSearchDocument,
    workspace: &Workspace,
    locale: &str,
) -> String {
    let collection = collections
        .iter()
        .find(|collection| collection.handle == document.scope)
        .map(|collection| collection.title.in_locale(locale))
        .unwrap_or_default();
    let website = workspace
        .websites
        .iter()
        .find(|website| website.handle == document.site)
        .filter(|_| workspace.websites.len() > 1);

    match website {
        Some(website) => format!("{collection} · {}", website.name),
        None => collection,
    }
}

/// The collections, taxonomies, global sets, and forms a role may open whose names hold every word.
async fn sections(
    role: &Role,
    locale: &str,
    words: &[String],
    collections: &[Collection],
    taxonomies: &[Taxonomy],
) -> laravel::Result<Vec<Found>> {
    let fits = |title: &str| {
        let title = title.to_lowercase();

        words.iter().all(|word| title.contains(word.as_str()))
    };
    let section = |kind, title: String, url: String| Found {
        kind,
        title,
        context: String::new(),
        url,
        excerpt: None,
    };
    let mut found = Vec::new();

    for collection in collections {
        let title = collection.title.in_locale(locale);

        if role.edits_entries_of(&collection.handle) && fits(&title) {
            found.push(section(
                "collection",
                title,
                format!("/admin/collections/{}/entries", collection.handle),
            ));
        }
    }

    if role.allows("taxonomies.edit") {
        for taxonomy in taxonomies {
            let title = taxonomy.title.in_locale(locale);

            if fits(&title) {
                found.push(section(
                    "taxonomy",
                    title,
                    format!("/admin/taxonomies/{}/terms", taxonomy.handle),
                ));
            }
        }
    }

    if role.allows("globals.edit") {
        for set in GlobalSet::all().await? {
            let title = set.title.in_locale(locale);

            if fits(&title) {
                found.push(section("global", title, format!("/admin/globals/{}/edit", set.handle)));
            }
        }
    }

    let form_page = if role.allows("forms.submissions") {
        Some("submissions")
    } else {
        role.allows("forms.manage").then_some("edit")
    };

    if let Some(page) = form_page {
        for form in Form::all().await? {
            let title = form.title.in_locale(locale);

            if fits(&title) {
                found.push(section("form", title, format!("/admin/forms/{}/{page}", form.handle)));
            }
        }
    }

    Ok(found)
}

/// The part of a text around the first place that holds one of the words, or nothing when the
/// text holds none of them.
pub fn excerpt(text: &str, words: &[String]) -> Option<String> {
    const BEFORE: usize = 60;
    const LENGTH: usize = 180;

    // One lowercase letter per letter keeps the places in both texts the same.
    let lowered: String = text
        .chars()
        .map(|letter| letter.to_lowercase().next().unwrap_or(letter))
        .collect();
    let place = words
        .iter()
        .filter_map(|word| lowered.find(word.as_str()))
        .min()
        .map(|bytes| lowered[..bytes].chars().count())?;

    let letters: Vec<char> = text.chars().collect();
    let mut start = place.saturating_sub(BEFORE);

    // An excerpt that starts inside the text starts at a word.
    if start > 0 {
        start += letters[start..place]
            .iter()
            .position(|letter| letter.is_whitespace())
            .unwrap_or(0);
    }

    let end = (start + LENGTH).min(letters.len());
    let shown: String = letters[start..end].iter().collect();
    let shown = shown.split_whitespace().collect::<Vec<_>>().join(" ");

    Some(format!(
        "{}{shown}{}",
        if start > 0 { "… " } else { "" },
        if end < letters.len() { " …" } else { "" }
    ))
}

/// The entries of a collection on a website whose text holds every word, each with its text.
/// A list's search looks here for what the entries' fields hold, drafts included.
pub async fn entries_holding(collection: &str, site: &str, words: &[String]) -> laravel::Result<HashMap<i64, String>> {
    let mut query = AdminSearchDocument::query()
        .filter(AdminSearchDocument::kind.eq(ENTRY))
        .filter(AdminSearchDocument::scope.eq(collection))
        .filter(AdminSearchDocument::site.eq(site));

    for word in words {
        query = query.filter(AdminSearchDocument::words.contains(word));
    }

    Ok(query
        .limit(ENTRIES)
        .get()
        .await?
        .into_iter()
        .map(|document| (document.record_id, document.body))
        .collect())
}

/// The documents that hold every word, the best matches first.
async fn matching(words: &[String]) -> laravel::Result<Vec<AdminSearchDocument>> {
    let mut query = AdminSearchDocument::query();

    for word in words {
        query = query.filter(AdminSearchDocument::words.contains(word));
    }

    let mut documents = query.limit(CANDIDATES).get().await?;

    documents.sort_by_key(|document| {
        std::cmp::Reverse((
            search::weight(&document.title, &document.words, words),
            document.updated_at,
        ))
    });

    Ok(documents)
}

/// The documents the search service finds, in the order it ranks them.
async fn ranked_by_service(terms: &str) -> laravel::Result<Vec<AdminSearchDocument>> {
    let ids = AdminSearchDocument::search(terms.trim())
        .limit(CANDIDATES)
        .keys()
        .await?;
    let mut found: HashMap<i64, AdminSearchDocument> = AdminSearchDocument::query()
        .filter(AdminSearchDocument::id.is_in(ids.clone()))
        .get()
        .await?
        .into_iter()
        .map(|document| (document.id, document))
        .collect();

    Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
}

/// What a document says about the thing it stands for.
struct Text {
    site: String,
    scope: String,
    title: String,
    body: String,
}

/// Brings an entry's document up to date. It holds what editors see: the unpublished changes of
/// an entry that has some.
pub async fn refresh_entry(id: i64) -> laravel::Result<()> {
    let collections = Collection::all().await?;
    let entry = Entry::query().filter(Entry::id.eq(id)).first().await?;

    put(ENTRY, id, entry.map(|entry| entry_text(&collections, entry))).await
}

fn entry_text(collections: &[Collection], entry: Entry) -> Text {
    let content = entry.candidate();
    let text = collections
        .iter()
        .find(|collection| collection.handle == entry.collection)
        .map(|collection| search::text_of(collection, &content.data))
        .unwrap_or_default();

    Text {
        site: entry.site,
        scope: entry.collection,
        title: content.title,
        body: format!("{}\n{text}", content.slug),
    }
}

pub async fn refresh_term(id: i64) -> laravel::Result<()> {
    let term = Term::query().filter(Term::id.eq(id)).first().await?;

    put(TERM, id, term.map(term_text)).await
}

fn term_text(term: Term) -> Text {
    let names: Vec<&str> = term
        .titles
        .as_object()
        .into_iter()
        .flat_map(|titles| titles.values())
        .filter_map(|title| title.as_str())
        .collect();

    Text {
        site: String::new(),
        scope: term.taxonomy,
        body: format!("{}\n{}", term.slug, names.join("\n")),
        title: term.title,
    }
}

pub async fn refresh_asset(id: i64) -> laravel::Result<()> {
    let asset = Asset::query().filter(Asset::id.eq(id)).first().await?;

    put(ASSET, id, asset.map(asset_text)).await
}

fn asset_text(asset: Asset) -> Text {
    Text {
        site: String::new(),
        scope: asset.container,
        title: asset.name,
        body: format!(
            "{}\n{}\n{}",
            asset.alt.unwrap_or_default(),
            asset.tags.0.join(" "),
            asset.folder
        ),
    }
}

pub async fn refresh_user(id: i64) -> laravel::Result<()> {
    let user = User::query().filter(User::id.eq(id)).first().await?;

    put(USER, id, user.map(user_text)).await
}

fn user_text(user: User) -> Text {
    Text {
        site: String::new(),
        scope: String::new(),
        title: user.name,
        body: user.email,
    }
}

/// Writes the document of one thing, or drops it when the thing is gone.
async fn put(kind: &str, record: i64, text: Option<Text>) -> laravel::Result<()> {
    let existing = AdminSearchDocument::query()
        .filter(AdminSearchDocument::kind.eq(kind))
        .filter(AdminSearchDocument::record_id.eq(record))
        .first()
        .await?;

    let Some(text) = text else {
        if let Some(document) = existing {
            document.delete().await?;
        }

        return Ok(());
    };

    let words = format!("{}\n{}", text.title, text.body).to_lowercase();

    match existing {
        Some(mut document) => {
            document
                .update()
                .site(text.site)
                .scope(text.scope)
                .title(text.title)
                .body(text.body)
                .words(words)
                .await
        }
        None => AdminSearchDocument::create()
            .kind(kind)
            .record_id(record)
            .site(text.site)
            .scope(text.scope)
            .title(text.title)
            .body(text.body)
            .words(words)
            .await
            .map(|_| ()),
    }
}

/// Writes every document anew and drops those of things that are gone.
pub async fn rebuild() -> laravel::Result<()> {
    let collections = Collection::all().await?;
    let mut kept = HashSet::new();

    for entry in Entry::query().get().await? {
        kept.insert((ENTRY, entry.id));
        put(ENTRY, entry.id, Some(entry_text(&collections, entry))).await?;
    }

    for term in Term::query().get().await? {
        kept.insert((TERM, term.id));
        put(TERM, term.id, Some(term_text(term))).await?;
    }

    for asset in Asset::query().get().await? {
        kept.insert((ASSET, asset.id));
        put(ASSET, asset.id, Some(asset_text(asset))).await?;
    }

    for user in User::query().get().await? {
        kept.insert((USER, user.id));
        put(USER, user.id, Some(user_text(user))).await?;
    }

    for document in AdminSearchDocument::query().get().await? {
        if !kept.contains(&(kind_of(&document.kind), document.record_id)) {
            document.delete().await?;
        }
    }

    Ok(())
}
