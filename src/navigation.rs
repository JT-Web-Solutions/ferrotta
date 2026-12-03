//! The site's menus, each defined in `content/navigation/{handle}.yaml`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::content::{self, Label};
use crate::websites::Website;

/// How deep a menu goes: items, and items below them.
pub const LEVELS: usize = 2;

/// A menu of the site, such as the one in its header.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Navigation {
    /// The file's name without `.yaml`, which templates use to ask for the menu.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Item>,
    /// The items of websites that have a menu of their own, by the website's handle. A website
    /// without one shows the default website's `items`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub websites: BTreeMap<String, Vec<Item>>,
}

/// One line of a menu: a link to an entry, to the list of a collection's entries, or to an address
/// written by hand.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// The id of the entry the item leads to, which gives it its address and, by default, its text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry: Option<i64>,
    /// The handle of the collection whose list of entries the item leads to. Its text is the
    /// collection's name by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    /// The item's text. An item that leads to an entry may leave it out to show the entry's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Where an item leads that has neither an entry nor a collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether the item opens in a new browser tab.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new_tab: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Item>,
}

impl Navigation {
    /// Every menu, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        // A site without a navigation folder simply has no menus yet.
        if let Ok(mut files) = tokio::fs::read_dir(directory()).await {
            while let Some(file) = files.next_entry().await? {
                let path = file.path();

                if path.extension().is_some_and(|extension| extension == "yaml")
                    && let Some(handle) = path.file_stem().and_then(|stem| stem.to_str())
                {
                    handles.push(handle.to_owned());
                }
            }
        }

        handles.sort();

        let mut menus = Vec::with_capacity(handles.len());

        for handle in handles {
            menus.extend(Self::find(&handle).await?);
        }

        Ok(menus)
    }

    /// Whether a name can be a menu's handle. Templates write `nav.{handle}`, so it has no hyphens.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    /// Whether an address written by hand leads somewhere a menu may link to.
    pub fn is_url(url: &str) -> bool {
        let known = ["/", "#", "https://", "http://", "mailto:", "tel:"];

        !url.contains(char::is_whitespace) && known.iter().any(|start| url.starts_with(start))
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the navigation folder is no menu.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid menu: {problem}", path.display())))
    }

    /// Writes the menu to its YAML file, creating the navigation folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let directory = directory();
        let path = directory.join(format!("{}.yaml", self.handle));
        // Writing next to the file and renaming keeps a half-written file from ever being read.
        let draft = directory.join(format!(".{}.yaml.tmp", self.handle));

        tokio::fs::create_dir_all(&directory).await?;
        tokio::fs::write(&draft, yaml).await?;
        tokio::fs::rename(&draft, &path).await?;

        Ok(())
    }

    pub async fn delete(self) -> laravel::Result<()> {
        tokio::fs::remove_file(directory().join(format!("{}.yaml", self.handle))).await?;

        Ok(())
    }

    /// Reads a menu from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut menu: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        menu.handle = handle.to_owned();
        menu.check()?;

        Ok(menu)
    }

    /// The items a website shows: its own menu, or the default website's.
    pub fn items_on(&self, website: &Website) -> &[Item] {
        match self.websites.get(&website.handle) {
            Some(own) if !website.is_default() => own,
            _ => &self.items,
        }
    }

    /// Whether a website has a menu of its own rather than the default website's.
    pub fn is_own_on(&self, website: &Website) -> bool {
        !website.is_default() && self.websites.contains_key(&website.handle)
    }

    /// The ids of every entry the menu leads to on a website.
    pub fn entry_ids(&self, website: &Website) -> impl Iterator<Item = i64> {
        self.items_on(website)
            .iter()
            .flat_map(|item| std::iter::once(item).chain(&item.children))
            .filter_map(|item| item.entry)
    }

    fn check(&self) -> Result<(), String> {
        check_items(&self.items, 1)?;

        self.websites.values().try_for_each(|items| check_items(items, 1))
    }
}

fn check_items(items: &[Item], level: usize) -> Result<(), String> {
    for item in items {
        let targets = [item.entry.is_some(), item.collection.is_some(), item.url.is_some()];

        if targets.into_iter().filter(|given| *given).count() != 1 {
            return Err("an item leads to exactly one of `entry`, `collection`, and `url`".to_owned());
        }

        if let Some(url) = item.url.as_deref() {
            if !Navigation::is_url(url) {
                return Err(format!("`{url}` is no address a menu can link to"));
            }

            if item.title.as_deref().is_none_or(str::is_empty) {
                return Err("an item with a `url` needs a `title`".to_owned());
            }
        }

        if !item.children.is_empty() && level == LEVELS {
            return Err(format!("a menu has at most {LEVELS} levels"));
        }

        check_items(&item.children, level + 1)?;
    }

    Ok(())
}

fn directory() -> PathBuf {
    content::folder("navigation")
}
