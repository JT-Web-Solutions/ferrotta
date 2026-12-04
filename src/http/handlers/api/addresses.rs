use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::models::Entry;
use crate::redirects;
use crate::site;
use crate::taxonomies::Taxonomy;
use crate::websites::Website;

#[laravel::query]
pub struct Asked {
    /// An address of the site, such as `/about` or `https://example.com/de/artikel/brot`.
    url: Option<String>,
}

/// What the site has at an address: an entry, a collection's list, a term, a taxonomy's list, or
/// a redirect to somewhere else. The address picks the website, as it does for a visitor.
pub async fn show(Query(asked): Query<Asked>) -> laravel::Result<Json<Value>> {
    let url = asked.url.unwrap_or_default();
    let (host, address) = match url.split_once("://") {
        Some((_, rest)) => match rest.find('/') {
            Some(start) => (Some(&rest[..start]), &rest[start..]),
            None => (Some(rest), "/"),
        },
        None => (None, url.as_str()),
    };
    let address = address.split('#').next().unwrap_or(address);
    let (path, query) = address
        .split_once('?')
        .map_or((address, None), |(path, query)| (path, Some(query)));

    laravel::abort_unless(path.starts_with('/'), 404)?;

    let websites = Website::all().await?;
    let (website, inside) = Website::answering(&websites, host, path);
    let folder = match inside.trim_end_matches('/') {
        "" => "/",
        folder => folder,
    };
    let collections = Collection::all().await?;
    let found = |data: Value| {
        let mut data = data;

        data["site"] = json!(website.handle);

        Ok(Json(json!({ "data": data })))
    };

    // The order is the site's own: lists first, then terms, then entries, then redirects.
    if let Some(collection) = collections
        .iter()
        .find(|collection| collection.list_path() == Some(folder))
    {
        return found(json!({ "type": "collection", "collection": site::described(collection, website) }));
    }

    for taxonomy in Taxonomy::all().await? {
        if taxonomy.list_path() == Some(folder) {
            return found(json!({ "type": "taxonomy", "taxonomy": taxonomy.handle }));
        }

        if let Some(slug) = taxonomy.slug_for(&inside) {
            let terms = site::taxonomies(website).await?;
            let term = terms
                .get(&taxonomy.handle)
                .and_then(Value::as_array)
                .and_then(|terms| terms.iter().find(|term| term["slug"] == slug))
                .or_abort(404)?;

            return found(json!({ "type": "term", "taxonomy": taxonomy.handle, "term": term }));
        }
    }

    for collection in &collections {
        let Some(slug) = collection.slug_for(&inside) else {
            continue;
        };

        let entry = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::site.eq(&website.handle))
            .filter(Entry::slug.eq(slug))
            .filter(Entry::published.eq(true))
            .get()
            .await?;
        let entry = Entry::inherited(entry).await?;

        if let Some(entry) = site::entries(&collections, collection, &entry, website).await?.pop() {
            return found(json!({ "type": "entry", "collection": collection.handle, "entry": entry }));
        }
    }

    if let Some(destination) = redirects::resolve(host, path, query).await? {
        return found(json!({ "type": "redirect", "to": destination.url, "status": destination.status }));
    }

    laravel::abort!(404)
}
