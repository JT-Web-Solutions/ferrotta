//! Turns entries into what the site's templates show.

use std::collections::HashMap;

use laravel::storage;
use markdown::Options;
use serde_json::{Map, Value, json};

use crate::assets::Container;
use crate::content::{BLOCK_TYPE, Collection, Field, FieldType, Link, UPLOADS};
use crate::globals::{GlobalSet, SEO};
use crate::models::{Asset, Entry, Term, User};
use crate::navigation::{Item, Navigation};
use crate::richtext;
use crate::taxonomies::Taxonomy;
use crate::tree;
use crate::websites::Website;

/// The template that frames every page, which is no page of its own.
const LAYOUT: &str = "layout";
/// The stock template that lists a collection's entries; a collection's own one ends in the suffix.
const LIST: &str = "list";
const LIST_SUFFIX: &str = "-list";
/// The stock templates of a taxonomy: the page of one term, and the list of all terms. A
/// taxonomy's own ones end in the suffixes.
const TERM: &str = "term";
const TERMS: &str = "terms";
const TERM_SUFFIX: &str = "-term";
const TERMS_SUFFIX: &str = "-terms";
/// The template of the page that shows what a search found.
pub const SEARCH: &str = "search";

/// The view of an entry's page: the template the entry chose, else `site/{handle}.html` if the
/// site has one for its collection, else the stock page.
pub fn template(collection: &Collection, entry: &Entry) -> String {
    let chosen = entry.template.as_deref().filter(|name| is_template(name));

    [chosen, Some(collection.handle.as_str())]
        .into_iter()
        .flatten()
        .map(|name| format!("site.{name}"))
        .find(|view| laravel::view::exists(view))
        .unwrap_or_else(|| "site.entry".to_owned())
}

/// The view that lists a collection's entries: the collection's own one if it exists, or the stock list.
pub fn list_template(collection: &Collection) -> String {
    let own = format!("site.{}{LIST_SUFFIX}", collection.handle);

    if laravel::view::exists(&own) {
        own
    } else {
        format!("site.{LIST}")
    }
}

/// The view of a term's page: `site/{handle}-term.html` if the site has one, or the stock page.
pub fn term_template(taxonomy: &Taxonomy) -> String {
    own_or_stock(&format!("site.{}{TERM_SUFFIX}", taxonomy.handle), TERM)
}

/// The view that lists a taxonomy's terms: `site/{handle}-terms.html` if the site has one.
pub fn terms_template(taxonomy: &Taxonomy) -> String {
    own_or_stock(&format!("site.{}{TERMS_SUFFIX}", taxonomy.handle), TERMS)
}

fn own_or_stock(own: &str, stock: &str) -> String {
    if laravel::view::exists(own) {
        own.to_owned()
    } else {
        format!("site.{stock}")
    }
}

/// The templates an entry may choose: the HTML files in `resources/views/site`, by name.
///
/// The layout and files that start with `_`, which templates include, are left out.
pub async fn templates() -> laravel::Result<Vec<String>> {
    let folder = laravel::config().app.base_path.join("resources/views/site");
    let mut names = Vec::new();

    if let Ok(mut files) = tokio::fs::read_dir(folder).await {
        while let Some(file) = files.next_entry().await? {
            let path = file.path();

            if path.extension().is_some_and(|extension| extension == "html")
                && let Some(name) = path.file_stem().and_then(|stem| stem.to_str())
                && is_template(name)
            {
                names.push(name.to_owned());
            }
        }
    }

    names.sort();

    Ok(names)
}

/// Whether a name can be a page's template. Names come from forms, so they must stay inside the folder.
fn is_template(name: &str) -> bool {
    name != LAYOUT
        && ![LIST, TERM, TERMS, SEARCH].contains(&name)
        && ![LIST_SUFFIX, TERM_SUFFIX, TERMS_SUFFIX]
            .iter()
            .any(|suffix| name.ends_with(suffix))
        && !name.starts_with('_')
        && !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Everything a template is given to show an entry.
pub async fn page(
    collections: &[Collection],
    collection: &Collection,
    entry: &Entry,
    website: &Website,
) -> laravel::Result<Value> {
    let locale = website.locale();
    let current = collection.url_of(entry).map(|path| website.address(&path));
    let nav = menus(collections, current.as_deref(), website).await?;
    let fields: Vec<&Field> = collection.all_fields().collect();
    let site = Site::showing(collections, &fields, entry.data.as_object(), website).await?;
    let shown = site.entry(collection, &fields, entry);
    let globals = globals(collections, website).await?;
    let translations = translations_of(collection, entry, website).await?;
    let path = collection.url_of(entry).unwrap_or_default();
    let (above, below) = match collection.tree {
        true => (tree::ancestors(entry).await?, tree::children(entry).await?),
        false => (Vec::new(), Vec::new()),
    };
    // The list the entry belongs on comes between the home page and the entry, and so do the
    // pages above it in a tree.
    let mut parents: Vec<(String, String)> = collection
        .list_path()
        .map(|list| (collection.title.in_locale(locale), list.to_owned()))
        .into_iter()
        .collect();

    parents.extend(
        above
            .iter()
            .filter_map(|parent| Some((parent.title.clone(), collection.url_of(parent)?))),
    );

    let mut breadcrumbs: Vec<Value> = parents
        .iter()
        .map(|(title, path)| json!({ "title": title, "url": website.address(path), "current": false }))
        .collect();

    breadcrumbs.push(json!({ "title": entry.title, "url": current, "current": true }));

    let place = Place {
        website,
        path: &path,
        page: 1,
        parents,
        entry: Some((entry, collection.list || collection.feed)),
    };

    Ok(json!({
        "translations": translations,
        "fields": listed(&fields, &shown, locale),
        "seo": seo(&globals, &entry.title, Some(&shown), &place),
        "entry": shown,
        // The way to the page from the top of the site, the page itself last.
        "breadcrumbs": breadcrumbs,
        // In a tree: the page above this one, and the published pages below it in their order.
        "parent": above.last().map(|parent| summary(collection, parent, website)),
        "children": below.iter().map(|child| summary(collection, child, website)).collect::<Vec<_>>(),
        // Whether the page is shown to someone in the admin before it's published.
        "preview": false,
        "collection": described(collection, website),
        "site": described_site(website),
        "nav": nav,
        "globals": globals,
        "taxonomies": taxonomies(website).await?,
    }))
}

/// The same page on every website that has it, the page being shown included, in the websites'
/// order. A language switcher and the `hreflang` links of the layout are made from it.
async fn translations_of(collection: &Collection, entry: &Entry, website: &Website) -> laravel::Result<Vec<Value>> {
    let websites = Website::all().await?;
    let origin = entry.origin_id.unwrap_or(entry.id);

    let versions = Entry::query()
        .filter(Entry::id.eq(origin) | Entry::origin_id.eq(origin))
        .filter(Entry::published.eq(true))
        .get()
        .await?;

    Ok(websites
        .iter()
        .filter_map(|other| {
            // The page being shown is its own version, also while it's a draft in a preview.
            let version = if other.handle == website.handle {
                entry
            } else {
                versions.iter().find(|version| version.site == other.handle)?
            };

            let path = collection.url_of(version)?;

            Some(translation(other, &path, other.handle == website.handle))
        })
        .collect())
}

fn translation(website: &Website, path: &str, current: bool) -> Value {
    json!({
        "handle": website.handle,
        "title": website.name,
        "locale": website.lang,
        "url": website.address(path),
        // With the domain, as `hreflang` links need it.
        "absolute_url": website.absolute(path),
        "current": current,
    })
}

/// Everything the layout is given for a page that shows no entry, such as a form's own page.
/// `path` is the page's address inside the website.
pub async fn plain(collections: &[Collection], website: &Website, title: &str, path: &str) -> laravel::Result<Value> {
    let current = website.address(path);
    let nav = menus(collections, Some(&current), website).await?;
    let globals = globals(collections, website).await?;

    Ok(json!({
        "translations": [],
        "seo": seo(&globals, title, None, &Place::at(website, path, 1)),
        "site": described_site(website),
        "nav": nav,
        "globals": globals,
        "taxonomies": taxonomies(website).await?,
    }))
}

/// Every term of every taxonomy as templates see it, by the taxonomy's handle and ordered by name.
pub async fn taxonomies(website: &Website) -> laravel::Result<Map<String, Value>> {
    let known = Taxonomy::all().await?;

    if known.is_empty() {
        return Ok(Map::new());
    }

    let terms = Term::query().order_by(Term::title.asc()).get().await?;

    Ok(known
        .iter()
        .map(|taxonomy| {
            let mut terms: Vec<&Term> = terms.iter().filter(|term| term.taxonomy == taxonomy.handle).collect();

            terms.sort_by_key(|term| term.title_on(website).to_lowercase());

            let shown: Vec<Value> = terms.iter().map(|term| taxonomy.shown(term, website)).collect();

            (taxonomy.handle.clone(), Value::Array(shown))
        })
        .collect())
}

/// Everything a template is given to show a term's page: the term and the published entries that
/// hold it. `pagination` says which part of them `entries` are.
pub async fn term_page(
    collections: &[Collection],
    taxonomy: &Taxonomy,
    term: &Term,
    entries: &[Entry],
    pagination: Value,
    website: &Website,
) -> laravel::Result<Value> {
    let path = taxonomy.url_for(&term.slug).unwrap_or_default();
    let mut title = term.title_on(website).to_owned();

    if pagination["page"].as_u64().is_some_and(|page| page > 1) {
        title = format!("{title} ({}/{})", pagination["page"], pagination["pages"]);
    }

    let mut data = plain(collections, website, &title, &path).await?;

    data["translations"] = same_path_everywhere(&path, website).await?;
    data["taxonomy"] = taxonomy.described(website);
    data["term"] = taxonomy.shown(term, website);
    data["entries"] = json!(mixed(collections, entries, website).await?);
    // Each part of the list is a page of its own to search engines.
    data["seo"]["canonical"] = json!(Place::at(website, &path, pagination["page"].as_u64().unwrap_or(1)).url());
    data["pagination"] = pagination;

    Ok(data)
}

/// Everything a template is given to list a taxonomy's terms.
pub async fn terms_page(collections: &[Collection], taxonomy: &Taxonomy, website: &Website) -> laravel::Result<Value> {
    let path = taxonomy.list_path().unwrap_or_default();
    let title = taxonomy.title.in_locale(website.locale());
    let mut data = plain(collections, website, &title, path).await?;

    data["translations"] = same_path_everywhere(path, website).await?;
    data["terms"] = data["taxonomies"][&taxonomy.handle].clone();
    data["taxonomy"] = taxonomy.described(website);

    Ok(data)
}

/// A page that every website has at the same path, as the language switcher lists it.
async fn same_path_everywhere(path: &str, website: &Website) -> laravel::Result<Value> {
    let websites = Website::all().await?;

    Ok(websites
        .iter()
        .map(|other| translation(other, path, other.handle == website.handle))
        .collect())
}

/// Entries of several collections as templates see them, in the order they were given.
async fn mixed(
    collections: &[Collection],
    entries: &[Entry],
    website: &Website,
) -> laravel::Result<Vec<Map<String, Value>>> {
    let mut shown: HashMap<i64, Map<String, Value>> = HashMap::new();

    for collection in collections {
        let own: Vec<Entry> = entries
            .iter()
            .filter(|entry| entry.collection == collection.handle)
            .cloned()
            .collect();

        if !own.is_empty() {
            let drawn = self::entries(collections, collection, &own, website).await?;

            shown.extend(own.iter().map(|entry| entry.id).zip(drawn));
        }
    }

    Ok(entries.iter().filter_map(|entry| shown.remove(&entry.id)).collect())
}

/// What templates know about the website a page belongs to.
pub fn described_site(website: &Website) -> Value {
    json!({
        "name": laravel::config().app.name,
        // The language of the page, as `<html lang>` takes it.
        "locale": website.lang,
        "handle": website.handle,
        "title": website.name,
        // The website's home page.
        "url": website.address("/"),
    })
}

/// Everything a template is given to list a collection's entries. `pagination` says which part
/// of the list `entries` are.
pub async fn listing(
    collections: &[Collection],
    collection: &Collection,
    entries: &[Entry],
    pagination: Value,
    website: &Website,
) -> laravel::Result<Value> {
    let current = collection.list_path().map(|path| website.address(path));
    let nav = menus(collections, current.as_deref(), website).await?;
    let shown = self::entries(collections, collection, entries, website).await?;
    let globals = globals(collections, website).await?;
    let mut title = collection.title.in_locale(website.locale());

    if pagination["page"].as_u64().is_some_and(|page| page > 1) {
        title = format!("{title} ({}/{})", pagination["page"], pagination["pages"]);
    }

    let websites = Website::all().await?;
    let translations: Vec<Value> = websites
        .iter()
        .filter_map(|other| {
            Some(translation(
                other,
                collection.list_path()?,
                other.handle == website.handle,
            ))
        })
        .collect();

    Ok(json!({
        "translations": translations,
        "entries": shown,
        "seo": seo(
            &globals,
            &title,
            None,
            &Place::at(
                website,
                collection.list_path().unwrap_or_default(),
                pagination["page"].as_u64().unwrap_or(1),
            ),
        ),
        "pagination": pagination,
        "collection": described(collection, website),
        "site": described_site(website),
        "nav": nav,
        "globals": globals,
        "taxonomies": taxonomies(website).await?,
    }))
}

/// Entries of one collection as templates see them, with the values of all their fields.
pub async fn entries(
    collections: &[Collection],
    collection: &Collection,
    entries: &[Entry],
    website: &Website,
) -> laravel::Result<Vec<Map<String, Value>>> {
    let fields: Vec<&Field> = collection.all_fields().collect();
    let stored = entries.iter().filter_map(|entry| entry.data.as_object());
    let site = Site::showing(collections, &fields, stored, website).await?;

    Ok(entries
        .iter()
        .map(|entry| site.entry(collection, &fields, entry))
        .collect())
}

/// The handle of the toggle that hides the site, in the set, or one page, in an entry.
const NOINDEX: &str = "noindex";

/// The values of the site's global sets as templates see them, by the set's handle.
pub async fn globals(collections: &[Collection], website: &Website) -> laravel::Result<Map<String, Value>> {
    let mut shown = Map::new();

    for set in GlobalSet::all().await? {
        let fields: Vec<&Field> = set.all_fields().collect();
        let data = set.data_on(website);
        let site = Site::showing(collections, &fields, [&data], website).await?;

        shown.insert(set.handle.clone(), Value::Object(site.values(&fields, &data)));
    }

    Ok(shown)
}

/// What search engines show of a page that says nothing about itself, for the preview in the admin.
pub async fn search_result(website: &Website) -> laravel::Result<Value> {
    let defaults = GlobalSet::find(SEO)
        .await?
        .map(|set| set.data_on(website))
        .unwrap_or_default();
    let text = |handle: &str| {
        defaults
            .get(handle)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };

    Ok(json!({
        "site_name": text("site_name").unwrap_or(&laravel::config().app.name),
        "description": text("meta_description"),
        "home": website.absolute("/"),
    }))
}

/// Whether the site asks search engines to stay away from all of its pages.
pub async fn is_hidden() -> laravel::Result<bool> {
    let seo = GlobalSet::find(SEO).await?;

    Ok(seo.is_some_and(|seo| seo.data.get(NOINDEX) == Some(&json!(true))))
}

/// Whether an entry asks search engines to leave its page out.
pub fn hides(entry: &Entry) -> bool {
    entry.data.get(NOINDEX) == Some(&json!(true))
}

/// Where a page is on its website, for what it tells search engines about itself.
struct Place<'a> {
    website: &'a Website,
    /// The page's address inside the website.
    path: &'a str,
    /// The part of a list the page shows, counted from 1.
    page: u64,
    /// The titles and addresses of the pages between the home page and this one, such as the
    /// list an article belongs on or the pages above it in a tree.
    parents: Vec<(String, String)>,
    /// The entry the page shows, and whether it's an article rather than a page: one of a
    /// collection that lists its entries or offers them as a feed.
    entry: Option<(&'a Entry, bool)>,
}

impl<'a> Place<'a> {
    fn at(website: &'a Website, path: &'a str, page: u64) -> Self {
        Self {
            website,
            path,
            page,
            parents: Vec::new(),
            entry: None,
        }
    }

    /// The one address search engines should know the page by.
    fn url(&self) -> String {
        let url = self.website.absolute(self.path);

        if self.page > 1 {
            format!("{url}?page={}", self.page)
        } else {
            url
        }
    }
}

/// What a page tells search engines and social networks.
///
/// The `seo` global set holds the site's defaults. An entry overrides one for its own page when its
/// collection has a field with the same handle and the entry fills it in; `meta_title` stands in for
/// the entry's title.
fn seo(globals: &Map<String, Value>, title: &str, entry: Option<&Map<String, Value>>, place: &Place) -> Value {
    let config = laravel::config();
    let defaults = globals.get(SEO).and_then(Value::as_object);
    let text = |values: Option<&Map<String, Value>>, handle: &str| {
        values?
            .get(handle)?
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    // Social networks and search engines fetch a picture from outside, so its address has to be
    // a whole one.
    let whole = |url: &str| {
        if url.starts_with('/') {
            format!("{}{url}", config.app.url.trim_end_matches('/'))
        } else {
            url.to_owned()
        }
    };
    let picture = |values: Option<&Map<String, Value>>| {
        let picture = values?.get("og_image")?;
        let url = picture.get("url")?.as_str()?;

        Some((whole(url), picture.clone()))
    };
    let is_hidden =
        |values: Option<&Map<String, Value>>| values.and_then(|values| values.get(NOINDEX)) == Some(&json!(true));

    let site_name = text(defaults, "site_name").unwrap_or_else(|| config.app.name.clone());
    let page_title = text(entry, "meta_title").unwrap_or_else(|| title.trim().to_owned());
    let description = text(entry, "meta_description").or_else(|| text(defaults, "meta_description"));
    let image = picture(entry).or_else(|| picture(defaults));
    let url = place.url();
    let published_at = place
        .entry
        .and_then(|(entry, _)| entry.publish_at)
        .map(|at| at.to_string());
    let modified_at = place.entry.map(|(entry, _)| entry.updated_at.to_string());
    let is_article = place.entry.is_some_and(|(_, article)| article);

    let home = place.website.absolute("/");
    let organization_name = text(defaults, "organization_name");
    let organization_logo = defaults
        .and_then(|values| values.get("organization_logo")?.get("url")?.as_str())
        .map(whole);
    // Only addresses are of use to a search engine that looks for the same organization elsewhere.
    let profiles: Vec<&str> = defaults
        .and_then(|values| values.get("social_profiles")?.as_array())
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|profile| profile.starts_with("https://") || profile.starts_with("http://"))
        .collect();
    let organization = (organization_name.is_some() || organization_logo.is_some()).then(|| {
        json!({
            "id": format!("{home}#organization"),
            "name": organization_name.unwrap_or_else(|| site_name.clone()),
            "logo": organization_logo,
            "url": home,
        })
    });

    let mut seo = json!({
        "organization": organization,
        "profiles": profiles,
        // Written with or without the `@`, or as the profile's whole address.
        "x_handle": text(defaults, "x_handle")
            .map(|handle| handle.rsplit('/').next().unwrap_or_default().trim_start_matches('@').to_owned())
            .filter(|handle| !handle.is_empty())
            .map(|handle| format!("@{handle}")),
        "icon": defaults.and_then(|values| values.get("favicon")).filter(|icon| icon.get("url").is_some()),
        "verification": {
            "google": text(defaults, "google_verification"),
            "bing": text(defaults, "bing_verification"),
        },
        "title": if page_title.is_empty() || page_title == site_name {
            site_name.clone()
        } else {
            format!("{page_title} | {site_name}")
        },
        "page_title": page_title,
        "site_name": site_name,
        "description": description,
        "image": image.as_ref().map(|(url, _)| url),
        "image_alt": image.as_ref().and_then(|(_, picture)| picture["alt"].as_str()).filter(|alt| !alt.is_empty()),
        "image_width": image.as_ref().map(|(_, picture)| &picture["width"]),
        "image_height": image.as_ref().map(|(_, picture)| &picture["height"]),
        "noindex": is_hidden(entry) || is_hidden(defaults),
        // The one address of the page, whatever was added to it on the way here.
        "canonical": url,
        "type": if is_article { "article" } else { "website" },
        // As Open Graph writes a language: `de_DE` rather than `de-DE`.
        "locale": place.website.lang.replace('-', "_"),
        "published_at": published_at,
        "modified_at": modified_at,
    });

    seo["json_ld"] = json!(json_ld(&seo, place));

    seo
}

/// The page described for search engines as schema.org data: the website with its search, the
/// page or article itself, and the way to it from the home page.
fn json_ld(seo: &Value, place: &Place) -> String {
    let website = place.website;
    let home = website.absolute("/");
    let site_id = format!("{home}#website");
    let search = website.absolute(crate::pages::SEARCH);
    let optional = |value: &Value| Some(value).filter(|value| !value.is_null()).cloned();

    let mut page = Map::new();

    page.insert(
        "@type".to_owned(),
        json!(if seo["type"] == "article" { "Article" } else { "WebPage" }),
    );
    page.insert(
        "@id".to_owned(),
        json!(format!("{}#page", seo["canonical"].as_str().unwrap_or_default())),
    );
    page.insert("url".to_owned(), seo["canonical"].clone());
    page.insert(
        if seo["type"] == "article" { "headline" } else { "name" }.to_owned(),
        seo["page_title"].clone(),
    );
    page.insert("inLanguage".to_owned(), json!(website.lang));
    page.insert("isPartOf".to_owned(), json!({ "@id": site_id }));

    for (name, value) in [
        ("description", &seo["description"]),
        ("image", &seo["image"]),
        ("datePublished", &seo["published_at"]),
        ("dateModified", &seo["modified_at"]),
    ] {
        page.extend(optional(value).map(|value| (name.to_owned(), value)));
    }

    let mut site = json!({
        "@type": "WebSite",
        "@id": site_id,
        "url": home,
        "name": seo["site_name"],
        "inLanguage": website.lang,
        "potentialAction": {
            "@type": "SearchAction",
            "target": format!("{search}?q={{search_term_string}}"),
            "query-input": "required name=search_term_string",
        },
    });
    let mut graph = Vec::new();

    // Who is behind the website, and so behind each of its articles.
    if let Some(organization) = seo["organization"].as_object() {
        let publisher = json!({ "@id": organization["id"] });
        let mut described = json!({
            "@type": "Organization",
            "@id": organization["id"],
            "name": organization["name"],
            "url": organization["url"],
        });

        if !organization["logo"].is_null() {
            described["logo"] = organization["logo"].clone();
        }

        if seo["profiles"].as_array().is_some_and(|profiles| !profiles.is_empty()) {
            described["sameAs"] = seo["profiles"].clone();
        }

        site["publisher"] = publisher.clone();

        if seo["type"] == "article" {
            page.insert("publisher".to_owned(), publisher);
        }

        graph.push(described);
    }

    graph.push(site);
    graph.push(Value::Object(page));

    // The home page is where every way starts, so it has none of its own.
    if !place.path.trim_end_matches('/').is_empty() {
        let mut steps = vec![(seo["site_name"].clone(), home)];

        steps.extend(
            place
                .parents
                .iter()
                .map(|(title, path)| (json!(title), website.absolute(path))),
        );
        steps.push((seo["page_title"].clone(), website.absolute(place.path)));

        let steps: Vec<Value> = steps
            .into_iter()
            .enumerate()
            .map(|(position, (name, url))| {
                json!({ "@type": "ListItem", "position": position + 1, "name": name, "item": url })
            })
            .collect();

        graph.push(json!({ "@type": "BreadcrumbList", "itemListElement": steps }));
    }

    // Inside a `<script>`, `</` would end the element early.
    json!({ "@context": "https://schema.org", "@graph": graph })
        .to_string()
        .replace("</", "<\\/")
}

pub fn described(collection: &Collection, website: &Website) -> Value {
    json!({
        "handle": collection.handle,
        "title": collection.title.in_locale(website.locale()),
        // Where the collection's entries are listed, or nothing without such a page.
        "url": collection.list_path().map(|path| website.address(path)),
    })
}

/// A website's menus as templates show them, by handle. `current` is the address of the page being shown.
///
/// Items that lead to a draft, a scheduled entry, an entry without a page, an entry the website
/// doesn't have, or a collection without a list are left out, along with the items below them.
pub async fn menus(
    collections: &[Collection],
    current: Option<&str>,
    website: &Website,
) -> laravel::Result<Map<String, Value>> {
    let menus = Navigation::all().await?;
    let ids: Vec<i64> = menus.iter().flat_map(|menu| menu.entry_ids(website)).collect();
    let pages = linked_entries(collections, ids, website).await?;

    let targets = Targets {
        pages,
        collections,
        website,
    };

    Ok(menus
        .into_iter()
        .map(|menu| {
            let items: Value = menu
                .items_on(website)
                .iter()
                .filter_map(|item| menu_item(item, &targets, current))
                .collect();

            (menu.handle, items)
        })
        .collect())
}

/// What menu items can lead to on the site.
struct Targets<'a> {
    /// The published entries the menus lead to, as templates see them.
    pages: HashMap<i64, Value>,
    collections: &'a [Collection],
    website: &'a Website,
}

fn menu_item(item: &Item, targets: &Targets<'_>, current: Option<&str>) -> Option<Value> {
    let listed;
    let list;

    let (title, url) = if let Some(id) = item.entry {
        let page = targets.pages.get(&id)?;

        (item.title.as_deref().or(page["title"].as_str())?, page["url"].as_str()?)
    } else if let Some(handle) = item.collection.as_deref() {
        let collection = targets
            .collections
            .iter()
            .find(|collection| collection.handle == handle)?;

        listed = collection.title.in_locale(targets.website.locale());
        list = targets.website.address(collection.list_path()?);

        (item.title.as_deref().unwrap_or(&listed), list.as_str())
    } else {
        (item.title.as_deref()?, item.url.as_deref()?)
    };

    let children: Vec<Value> = item
        .children
        .iter()
        .filter_map(|child| menu_item(child, targets, current))
        .collect();

    Some(json!({
        "title": title,
        "url": url,
        "active": current == Some(url),
        // Whether the page being shown is one of the items below this one.
        "open": children.iter().any(|child| child["active"] == true),
        "external": url.starts_with("http://") || url.starts_with("https://"),
        "new_tab": item.new_tab,
        "children": children,
    }))
}

/// The fields in the form's order with their values, for templates that show whatever a collection has.
fn listed(fields: &[&Field], values: &Map<String, Value>, locale: &str) -> Vec<Value> {
    fields
        .iter()
        .map(|field| {
            let value = values.get(&field.handle);
            let rows: Vec<Vec<Value>> = field
                .rows(value)
                .iter()
                .map(|(fields, row)| listed(fields, row, locale))
                .collect();

            json!({
                "handle": field.handle,
                "type": field.kind,
                "label": field.label.as_ref().map(|label| label.in_locale(locale)),
                "value": value,
                "rows": rows,
            })
        })
        .collect()
}

struct Site<'a> {
    website: &'a Website,
    /// The published entries that fields link to, as templates see them.
    linked: HashMap<i64, Value>,
    /// The address the uploads folder is served under.
    uploads: String,
    /// The files in image, images, and files fields as templates see them, by the asset's id.
    pictures: HashMap<i64, Value>,
    /// The terms that fields hold, as templates see them, by the term's id.
    terms: HashMap<i64, Value>,
    /// The users that fields name, as templates see them, by the user's id.
    users: HashMap<i64, Value>,
}

impl<'a> Site<'a> {
    /// Prepares showing these stored values, looking up everything their fields link to at once.
    async fn showing(
        collections: &[Collection],
        fields: &[&Field],
        stored: impl IntoIterator<Item = &Map<String, Value>>,
        website: &'a Website,
    ) -> laravel::Result<Self> {
        let mut ids = Vec::new();
        let mut images = Vec::new();
        let mut held = Vec::new();
        let mut named = Vec::new();

        for data in stored {
            linked_ids(fields, data, FieldType::Entries, &mut ids);
            linked_ids(fields, data, FieldType::Terms, &mut held);
            linked_ids(fields, data, FieldType::Users, &mut named);
            image_ids(fields, data, &mut images);
            link_ids(fields, data, &mut ids, &mut images);
        }

        let mut users = HashMap::new();

        if !named.is_empty() {
            for user in User::query().filter(User::id.is_in(named)).get().await? {
                // Only the name leaves the admin; how to reach or sign in as a user stays inside.
                users.insert(user.id, json!({ "id": user.id, "name": user.name }));
            }
        }

        let mut terms = HashMap::new();

        if !held.is_empty() {
            let taxonomies = Taxonomy::all().await?;

            for term in Term::query().filter(Term::id.is_in(held)).get().await? {
                // A term whose taxonomy is gone is left out.
                if let Some(taxonomy) = taxonomies.iter().find(|taxonomy| taxonomy.handle == term.taxonomy) {
                    terms.insert(term.id, taxonomy.shown(&term, website));
                }
            }
        }

        let mut pictures = HashMap::new();

        if !images.is_empty() {
            let containers = Container::all().await?;

            for asset in Asset::query().filter(Asset::id.is_in(images)).get().await? {
                // A picture whose container is gone has no address, so it's left out.
                if let Some(url) = asset.url(&containers).await? {
                    let picture = json!({
                        "id": asset.id,
                        "url": url,
                        "alt": asset.alt.as_deref().unwrap_or_default(),
                        "name": asset.name,
                        "type": asset.mime,
                        "size": asset.size,
                        "is_image": asset.is_image(),
                        "is_video": asset.is_video(),
                        // Sizes and the focal point describe what's shown of the picture: its crop.
                        "width": asset.shown_size().map(|(width, _)| width),
                        "height": asset.shown_size().map(|(_, height)| height),
                        "crop": asset.crop(),
                        "version": asset.version,
                        "focus_x": asset.shown_focus().0,
                        "focus_y": asset.shown_focus().1,
                        // Ready for CSS, as in `object-position: {{ picture.focus }}`.
                        "focus": format!("{}% {}%", asset.shown_focus().0, asset.shown_focus().1),
                    });

                    pictures.insert(asset.id, picture);
                }
            }
        }

        Ok(Self {
            pictures,
            terms,
            users,
            website,
            linked: linked_entries(collections, ids, website).await?,
            uploads: storage::disk("public")?.url(UPLOADS).await?,
        })
    }

    /// An entry as templates see it: its fields' values and what every entry has.
    fn entry(&self, collection: &Collection, fields: &[&Field], entry: &Entry) -> Map<String, Value> {
        let data = entry.data.as_object().cloned().unwrap_or_default();

        // What every entry has comes last, so no field can stand in for it.
        let mut shown = self.values(fields, &data);
        shown.extend(summary(collection, entry, self.website));
        shown.insert("published_at".to_owned(), json!(entry.publish_at));

        shown
    }

    fn values(&self, fields: &[&Field], data: &Map<String, Value>) -> Map<String, Value> {
        fields
            .iter()
            .filter(|field| field.kind != FieldType::Section)
            .map(|field| (field.handle.clone(), self.value(field, data.get(&field.handle))))
            .collect()
    }

    /// Where a link leads: its address, what kind of thing is there, and the title of an entry or
    /// the name of a file. A link to something visitors can't see leads nowhere.
    fn link(&self, stored: &str) -> Value {
        match Link::parse(stored) {
            Some(Link::Address(url)) => json!({ "type": "url", "url": url }),
            Some(Link::Entry(id)) => self.linked.get(&id).map_or(
                Value::Null,
                |entry| json!({ "type": "entry", "url": entry["url"], "title": entry["title"], "id": entry["id"] }),
            ),
            Some(Link::Asset(id)) => self.pictures.get(&id).map_or(
                Value::Null,
                |file| json!({ "type": "asset", "url": file["url"], "title": file["name"], "id": file["id"] }),
            ),
            None => Value::Null,
        }
    }

    fn value(&self, field: &Field, stored: Option<&Value>) -> Value {
        let text = stored.and_then(Value::as_str).unwrap_or_default();

        match field.kind {
            FieldType::Markdown => json!(html_from_markdown(text)),
            FieldType::Select => json!({
                "value": text,
                "label": field.options.get(text).map(|label| label.in_locale(self.website.locale())),
            }),
            // An entry saved before the asset library existed holds the file's path on the public disk.
            FieldType::Image if !text.is_empty() => json!({
                "alt": "",
                "url": format!("{}{}", self.uploads, text.strip_prefix(UPLOADS).unwrap_or(text)),
            }),
            FieldType::Image => stored
                .and_then(Value::as_i64)
                .and_then(|id| self.pictures.get(&id))
                .cloned()
                .unwrap_or_default(),
            FieldType::Entries => ids_in(stored).filter_map(|id| self.linked.get(&id)).cloned().collect(),
            // A term that was deleted, or that belongs to another taxonomy by now, is left out.
            FieldType::Terms => ids_in(stored)
                .filter_map(|id| self.terms.get(&id))
                .filter(|term| term["taxonomy"].as_str() == field.taxonomy.as_deref())
                .cloned()
                .collect(),
            // A file that was deleted, or whose container is gone, is left out of the list.
            FieldType::Files => ids_in(stored)
                .filter_map(|id| self.pictures.get(&id))
                .cloned()
                .collect(),
            FieldType::Images => ids_in(stored)
                .filter_map(|id| self.pictures.get(&id))
                .filter(|picture| picture["is_image"] == true)
                .cloned()
                .collect(),
            FieldType::Group => field
                .rows(stored)
                .iter()
                .map(|(fields, row)| Value::Object(self.values(fields, row)))
                .collect(),
            // A block says which kind it is, so a template can tell a quote from a gallery.
            FieldType::Blocks => field
                .rows(stored)
                .iter()
                .map(|(fields, block)| {
                    let mut values = self.values(fields, block);

                    values.extend(block.get(BLOCK_TYPE).map(|kind| (BLOCK_TYPE.to_owned(), kind.clone())));
                    Value::Object(values)
                })
                .collect(),
            FieldType::Users => ids_in(stored).filter_map(|id| self.users.get(&id)).cloned().collect(),
            FieldType::List | FieldType::Table => {
                stored.filter(|stored| stored.is_array()).cloned().unwrap_or(json!([]))
            }
            FieldType::Video => video(text),
            FieldType::Link => self.link(text),
            FieldType::Toggle => json!(stored.and_then(Value::as_bool).unwrap_or_default()),
            FieldType::Number | FieldType::Date => stored.cloned().unwrap_or_default(),
            FieldType::Richtext => json!(richtext::shown(text, &self.pictures)),
            FieldType::Radio => json!({
                "value": text,
                "label": field.options.get(text).map(|label| label.in_locale(self.website.locale())),
            }),
            FieldType::Checkboxes => stored
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|value| {
                    json!({
                        "value": value,
                        "label": field.options.get(value).map(|label| label.in_locale(self.website.locale())),
                    })
                })
                .collect(),
            FieldType::Rating => stored.cloned().unwrap_or_default(),
            // The handle of the form, which a template hands to `form()`.
            FieldType::Text
            | FieldType::Textarea
            | FieldType::Color
            | FieldType::Time
            | FieldType::Code
            | FieldType::Section
            | FieldType::Email
            | FieldType::Phone
            | FieldType::Form => {
                json!(text)
            }
            // Only forms take files, and their answers aren't shown on the site.
            FieldType::Upload => Value::Null,
        }
    }
}

/// Markdown as HTML. HTML written into the Markdown is shown as text rather than run.
fn html_from_markdown(markdown: &str) -> String {
    markdown::to_html_with_options(markdown, &Options::gfm()).unwrap_or_default()
}

fn ids_in(stored: Option<&Value>) -> impl Iterator<Item = i64> {
    stored
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
}

/// The ids that fields of one kind hold, `entries` or `terms`, also inside rows and blocks.
fn linked_ids(fields: &[&Field], data: &Map<String, Value>, kind: FieldType, ids: &mut Vec<i64>) {
    for field in fields {
        let stored = data.get(&field.handle);

        match field.kind {
            held if held == kind => ids.extend(ids_in(stored)),
            FieldType::Group | FieldType::Blocks => {
                for (fields, row) in field.rows(stored) {
                    linked_ids(&fields, row, kind, ids);
                }
            }
            _ => {}
        }
    }
}

/// The entries and files that `link` fields lead to, also inside rows and blocks.
fn link_ids(fields: &[&Field], data: &Map<String, Value>, entries: &mut Vec<i64>, assets: &mut Vec<i64>) {
    for field in fields {
        let stored = data.get(&field.handle);

        match field.kind {
            FieldType::Link => match stored.and_then(Value::as_str).and_then(Link::parse) {
                Some(Link::Entry(id)) => entries.push(id),
                Some(Link::Asset(id)) => assets.push(id),
                _ => {}
            },
            FieldType::Group | FieldType::Blocks => {
                for (fields, row) in field.rows(stored) {
                    link_ids(&fields, row, entries, assets);
                }
            }
            _ => {}
        }
    }
}

/// A video as templates take it: where it is, who hosts it, and the address a player is
/// embedded from. YouTube is embedded from its domain that sets no cookies before the video plays.
fn video(url: &str) -> Value {
    if url.is_empty() {
        return Value::Null;
    }

    let address = url.split_once("://").map_or(url, |(_, address)| address);
    let address = address
        .strip_prefix("www.")
        .or_else(|| address.strip_prefix("m."))
        .unwrap_or(address);
    let id = |rest: &str| {
        let id: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();

        Some(id).filter(|id| !id.is_empty())
    };
    let youtube = address
        .strip_prefix("youtu.be/")
        .or_else(|| address.strip_prefix("youtube.com/embed/"))
        .or_else(|| address.strip_prefix("youtube.com/shorts/"))
        .or_else(|| address.strip_prefix("youtube-nocookie.com/embed/"))
        .or_else(|| {
            address
                .strip_prefix("youtube.com/watch?")
                .and_then(|query| query.split('&').find_map(|pair| pair.strip_prefix("v=")))
        })
        .and_then(id);
    let vimeo = address
        .strip_prefix("vimeo.com/video/")
        .or_else(|| address.strip_prefix("player.vimeo.com/video/"))
        .or_else(|| address.strip_prefix("vimeo.com/"))
        .and_then(id)
        .filter(|id| id.chars().all(|digit| digit.is_ascii_digit()));

    match (youtube, vimeo) {
        (Some(id), _) => json!({
            "url": url,
            "provider": "youtube",
            "id": id,
            "embed_url": format!("https://www.youtube-nocookie.com/embed/{id}"),
        }),
        (None, Some(id)) => json!({
            "url": url,
            "provider": "vimeo",
            "id": id,
            "embed_url": format!("https://player.vimeo.com/video/{id}"),
        }),
        (None, None) => json!({ "url": url, "provider": "file", "id": null, "embed_url": null }),
    }
}

fn image_ids(fields: &[&Field], data: &Map<String, Value>, ids: &mut Vec<i64>) {
    for field in fields {
        let stored = data.get(&field.handle);

        match field.kind {
            FieldType::Image => ids.extend(stored.and_then(Value::as_i64)),
            FieldType::Images | FieldType::Files => ids.extend(ids_in(stored)),
            FieldType::Richtext => ids.extend(richtext::asset_ids(stored.and_then(Value::as_str).unwrap_or_default())),
            FieldType::Group | FieldType::Blocks => {
                for (fields, row) in field.rows(stored) {
                    image_ids(&fields, row, ids);
                }
            }
            _ => {}
        }
    }
}

/// The linked entries a visitor of a website may see, by the id that was linked.
///
/// A link to an entry of another website leads to that entry's counterpart on this one. Drafts,
/// scheduled entries, and entries the website doesn't have are left out.
async fn linked_entries(
    collections: &[Collection],
    ids: Vec<i64>,
    website: &Website,
) -> laravel::Result<HashMap<i64, Value>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let linked = Entry::query().filter(Entry::id.is_in(ids)).get().await?;
    // Counterparts share their origin: the entry of the default website they were made from.
    let origin = |entry: &Entry| entry.origin_id.unwrap_or(entry.id);
    let origins: Vec<i64> = linked.iter().map(origin).collect();

    let shown = Entry::query()
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::published.eq(true))
        .filter(Entry::id.is_in(origins.clone()) | Entry::origin_id.is_in(origins))
        .get()
        .await?;

    Ok(linked
        .iter()
        .filter_map(|entry| {
            let counterpart = shown.iter().find(|shown| origin(shown) == origin(entry))?;
            let collection = collections
                .iter()
                .find(|collection| collection.handle == counterpart.collection)?;

            Some((entry.id, Value::Object(summary(collection, counterpart, website))))
        })
        .collect())
}

/// What every entry has, whatever its collection's fields.
fn summary(collection: &Collection, entry: &Entry, website: &Website) -> Map<String, Value> {
    let summary = json!({
        "id": entry.id,
        "title": entry.title,
        "slug": entry.slug,
        "url": collection.url_of(entry).map(|path| website.address(&path)),
    });
    let mut summary = summary.as_object().cloned().unwrap_or_default();

    // In a tree: the page the entry is below, and how many pages are above it.
    if collection.tree {
        let depth = entry.path.as_deref().map_or(0, |path| path.matches('/').count());

        summary.insert("parent_id".to_owned(), json!(entry.parent_id));
        summary.insert("depth".to_owned(), json!(depth));
    }

    summary
}

/// A file's size for people to read, as in `{{ file.size|filesize }}`: `340 KB`, `1.4 MB`.
pub fn file_size(bytes: f64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];

    if bytes < 1024.0 {
        return format!("{bytes:.0} B");
    }

    let mut size = bytes / 1024.0;
    let mut unit = 0;

    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }

    // Small numbers keep one decimal place, as in `1.4 MB`; larger ones read better without.
    if size < 10.0 && unit > 0 {
        format!("{size:.1} {}", UNITS[unit])
    } else {
        format!("{size:.0} {}", UNITS[unit])
    }
}
