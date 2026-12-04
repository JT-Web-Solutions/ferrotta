//! The feeds of the site: for each collection that offers one, its newest entries as Atom, which
//! feed readers ask for again and again to learn about new entries.

use laravel::prelude::Dates;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::models::Entry;
use crate::search;
use crate::site;
use crate::websites::Website;

/// How many entries a feed holds, newest first.
const ENTRIES: u64 = 30;

/// About how many characters of an entry's text a feed gives.
const SUMMARY: usize = 300;

/// The feeds a website offers, as templates link them: `title` and `url`.
pub fn of(collections: &[Collection], website: &Website) -> Vec<Value> {
    collections
        .iter()
        .filter_map(|collection| {
            Some(json!({
                "title": collection.title.in_locale(website.locale()),
                "url": website.address(&collection.feed_path()?),
                "absolute_url": website.absolute(&collection.feed_path()?),
            }))
        })
        .collect()
}

/// The feed at an address of the site, as XML. `host` is the domain that was asked, which picks
/// the website together with the path.
pub async fn show(host: Option<&str>, path: &str) -> laravel::Result<Option<String>> {
    let websites = Website::all().await?;
    let (website, path) = Website::answering(&websites, host, path);
    let collections = Collection::all().await?;

    let Some(collection) = collections
        .iter()
        .find(|collection| collection.feed_path().as_deref() == Some(path.as_str()))
    else {
        return Ok(None);
    };

    let entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::published.eq(true))
        .order_by(Entry::publish_at.desc())
        .order_by(Entry::id.desc())
        .limit(ENTRIES)
        .get()
        .await?;
    let entries: Vec<Entry> = Entry::inherited(entries)
        .await?
        .into_iter()
        .filter(|entry| !site::hides(entry))
        .collect();

    let address = website.absolute(&path);
    let home = website.absolute(collection.list_path().unwrap_or("/"));
    let title = format!(
        "{} – {}",
        collection.title.in_locale(website.locale()),
        laravel::config().app.name
    );
    let updated = entries
        .iter()
        .map(|entry| entry.updated_at)
        .max()
        .unwrap_or_else(|| laravel::now().into());
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<feed xmlns=\"http://www.w3.org/2005/Atom\" xml:lang=\"{}\">\n  <title>{}</title>\n  <id>{}</id>\n  <link rel=\"self\" type=\"application/atom+xml\" href=\"{}\"/>\n  <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n  <updated>{}</updated>\n",
        escaped(&website.lang),
        escaped(&title),
        escaped(&address),
        escaped(&address),
        escaped(&home),
        moment(updated),
    );

    for entry in &entries {
        let Some(url) = collection.url_for(&entry.slug).map(|path| website.absolute(&path)) else {
            continue;
        };
        let summary = summary_of(collection, entry);

        xml.push_str(&format!(
            "  <entry>\n    <title>{}</title>\n    <id>{}</id>\n    <link rel=\"alternate\" type=\"text/html\" href=\"{}\"/>\n    <published>{}</published>\n    <updated>{}</updated>\n",
            escaped(&entry.title),
            escaped(&url),
            escaped(&url),
            moment(entry.publish_at.unwrap_or(entry.created_at)),
            moment(entry.updated_at),
        ));

        if !summary.is_empty() {
            xml.push_str(&format!("    <summary>{}</summary>\n", escaped(&summary)));
        }

        xml.push_str("  </entry>\n");
    }

    xml.push_str("</feed>\n");

    Ok(Some(xml))
}

/// What a feed says about an entry: its description for search engines if it has one, or the
/// beginning of its text.
fn summary_of(collection: &Collection, entry: &Entry) -> String {
    let described = entry
        .data
        .get("meta_description")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty());

    if let Some(described) = described {
        return described.to_owned();
    }

    let text = search::text_of(collection, &entry.data);
    let mut summary: String = text.chars().take(SUMMARY).collect();

    if summary.len() < text.len() {
        // The summary ends with a whole word.
        if let Some(end) = summary.rfind(char::is_whitespace) {
            summary.truncate(end);
        }

        summary.push_str(" …");
    }

    summary
}

fn moment(at: Timestamp) -> String {
    at.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
