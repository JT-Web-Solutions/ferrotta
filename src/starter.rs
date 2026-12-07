//! The small example website a fresh installation can start with: a few pages and the two menus
//! the stock layout shows. What they say is in `resources/starter.yaml`.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::content::{Collection, HOME, Label};
use crate::models::Entry;
use crate::navigation::{Item, Navigation};
use crate::websites::Website;
use crate::{admin_search, pages, search};

/// The collection the example's pages belong to.
const COLLECTION: &str = "pages";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Starter {
    pages: Vec<Page>,
    menus: Vec<Menu>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    key: String,
    en: Version,
    de: Version,
}

impl Page {
    fn version(&self, german: bool) -> &Version {
        if german { &self.de } else { &self.en }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Version {
    title: String,
    /// Left out by the page at the top of the site.
    #[serde(default)]
    slug: Option<String>,
    blocks: Value,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Menu {
    handle: String,
    title: Label,
    /// The keys of the pages the menu leads to.
    pages: Vec<String>,
}

/// Creates the example website on the default website, and says whether it did. An installation
/// that has entries already or no `pages` collection is left as it is.
pub async fn create() -> laravel::Result<bool> {
    let starter: Starter = serde_norway::from_str(include_str!("../resources/starter.yaml"))
        .map_err(|problem| laravel::Error::msg(format!("the example website: {problem}")))?;

    let Some(collection) = Collection::find(COLLECTION).await? else {
        return Ok(false);
    };

    if Entry::query().exists().await? {
        return Ok(false);
    }

    let Some(website) = Website::all().await?.into_iter().next() else {
        return Ok(false);
    };
    let german = website.lang.starts_with("de");

    // Every page exists before any of them is filled, so a button can lead to a later one.
    let mut ids = HashMap::new();

    for page in &starter.pages {
        let version = page.version(german);
        let entry = Entry::create()
            .collection(&collection.handle)
            .site(&website.handle)
            .slug(version.slug.as_deref().unwrap_or(HOME))
            .title(&version.title)
            .data(json!({}))
            .await?;

        ids.insert(page.key.as_str(), entry.id);
    }

    for page in &starter.pages {
        let blocks = with_ids(&page.version(german).blocks, &ids);
        let data = collection
            .validate(&Map::from_iter([("blocks".to_owned(), blocks)]))
            .map_err(|problems| laravel::Error::msg(format!("the example page `{}`: {problems:?}", page.key)))?;

        if let Some(mut entry) = Entry::find(ids[page.key.as_str()]).await? {
            entry
                .update()
                .published(true)
                .publish_at(Some(laravel::now()))
                .data(Value::Object(data))
                .await?;
        }
    }

    for menu in starter.menus {
        // A menu left from an earlier database leads to entries that are gone, and makes way.
        // One that leads anywhere else is somebody's work and stays.
        if let Some(existing) = Navigation::find(&menu.handle).await?
            && !leads_only_to_entries(&existing)
        {
            continue;
        }

        let items = menu
            .pages
            .iter()
            .filter_map(|key| ids.get(key.as_str()))
            .map(|id| Item {
                entry: Some(*id),
                ..Item::default()
            })
            .collect();

        Navigation {
            handle: menu.handle,
            title: menu.title,
            items,
            websites: Default::default(),
        }
        .save()
        .await?;
    }

    search::rebuild().await?;
    admin_search::rebuild().await?;
    pages::clear().await?;

    Ok(true)
}

fn leads_only_to_entries(menu: &Navigation) -> bool {
    std::iter::once(&menu.items)
        .chain(menu.websites.values())
        .flatten()
        .flat_map(|item| std::iter::once(item).chain(&item.children))
        .all(|item| item.entry.is_some())
}

/// A value with every `@page:about` in it replaced by the id of that page's entry.
fn with_ids(value: &Value, ids: &HashMap<&str, i64>) -> Value {
    match value {
        Value::Array(items) => items.iter().map(|item| with_ids(item, ids)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| (name.clone(), with_ids(value, ids)))
            .collect(),
        Value::String(text) => match text.split_once("@page:") {
            Some((before, key)) => ids.get(key).map_or(Value::Null, |id| json!(format!("{before}{id}"))),
            None => value.clone(),
        },
        other => other.clone(),
    }
}
