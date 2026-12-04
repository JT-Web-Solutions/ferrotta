use laravel::prelude::*;

use crate::content::Collection;
use crate::models::{Entry, Term};
use crate::pages::entries_with;
use crate::site;
use crate::taxonomies::Taxonomy;
use crate::websites::Website;

/// The most addresses one sitemap may hold.
const LIMIT: usize = 50_000;

/// Lists the site's pages for search engines: every published entry's page and every overview
/// page, of every website that's reached under the domain that was asked.
///
/// A hidden site has no sitemap, and an entry that hides its page is left out.
pub async fn show(request: Request) -> laravel::Result<Response> {
    if site::is_hidden().await? {
        laravel::abort!(404);
    }

    let websites = Website::all().await?;
    let collections = Collection::all().await?;
    let taxonomies = Taxonomy::all().await?;
    let mut pages = Vec::new();

    for website in Website::on_host(&websites, request.header("host")) {
        for taxonomy in &taxonomies {
            let Some(list) = taxonomy.list_path() else {
                continue;
            };

            pages.push(page(&website.absolute(list), None));

            for term in Term::query().filter(Term::taxonomy.eq(&taxonomy.handle)).get().await? {
                let held = entries_with(&collections, taxonomy, &term, website).await?;
                let changed = held.iter().map(|entry| entry.updated_at).max();

                // A term no published entry holds has an empty page, which is left out.
                if let (Some(changed), Some(path)) = (changed, taxonomy.url_for(&term.slug)) {
                    pages.push(page(&website.absolute(&path), Some(day(changed))));
                }
            }
        }

        for collection in collections.iter().filter(|collection| collection.route.is_some()) {
            let entries = Entry::query()
                .filter(Entry::collection.eq(&collection.handle))
                .filter(Entry::site.eq(&website.handle))
                .filter(Entry::published.eq(true))
                .order_by(Entry::id.asc())
                .get()
                .await?;
            let entries = Entry::inherited(entries).await?;

            if let Some(list) = collection.list_path() {
                // The list changes whenever one of its entries does.
                let changed = entries.iter().map(|entry| entry.updated_at).max();

                pages.push(page(&website.absolute(list), changed.map(day)));
            }

            for entry in entries.iter().filter(|entry| !site::hides(entry)) {
                if let Some(path) = collection.url_for(&entry.slug) {
                    pages.push(page(&website.absolute(&path), Some(day(entry.updated_at))));
                }
            }
        }
    }

    pages.truncate(LIMIT);

    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n{}</urlset>\n",
        pages.concat()
    );

    Ok(xml.with_header("content-type", "application/xml; charset=utf-8"))
}

fn page(address: &str, changed: Option<String>) -> String {
    let address = address.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let changed = changed
        .map(|day| format!("<lastmod>{day}</lastmod>"))
        .unwrap_or_default();

    format!("  <url><loc>{address}</loc>{changed}</url>\n")
}

fn day(at: laravel::time::Timestamp) -> String {
    at.format("%Y-%m-%d").to_string()
}
