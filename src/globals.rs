//! Values that belong to the whole site rather than to one entry, such as its search engine
//! settings. Each set is defined and filled in `content/globals/{handle}.yaml`.

use std::collections::BTreeMap;
use std::path::PathBuf;

use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::content::{self, Field, FieldType, Label, Tab};
use crate::locale;
use crate::websites::Website;

/// A set of global values with the fields that describe them.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GlobalSet {
    /// The file's name without `.yaml`, which templates use to ask for the set.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The fields of a set whose form has a single page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The pages of the form, each with its own fields. A set has either `fields` or `tabs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<Tab>,
    /// The values of the fields, keyed by field handle.
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub data: Map<String, Value>,
    /// The values other websites have of their own, by the website's handle. Where a website
    /// has none for a field, the default website's value in `data` counts.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub websites: BTreeMap<String, Map<String, Value>>,
    /// The fields CRUST adds to the set for search engines, which the layout knows how to write
    /// out. They aren't part of the file's `fields`; see [`GlobalSet::fill_built_in`].
    #[serde(skip)]
    pub built_in: Vec<Field>,
}

/// The handle of the set that holds what the site tells search engines.
pub const SEO: &str = "seo";

/// The fields the set for search engines brings along, and their types.
const SEO_FIELDS: [(&str, FieldType); 7] = [
    ("organization_name", FieldType::Text),
    ("organization_logo", FieldType::Image),
    ("social_profiles", FieldType::List),
    ("x_handle", FieldType::Text),
    ("favicon", FieldType::Image),
    ("google_verification", FieldType::Text),
    ("bing_verification", FieldType::Text),
];

impl GlobalSet {
    /// Every set, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        // A site without a globals folder simply has no sets yet.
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

        let mut sets = Vec::with_capacity(handles.len());

        for handle in handles {
            sets.extend(Self::find(&handle).await?);
        }

        Ok(sets)
    }

    /// Whether a name can be a set's handle. Templates write `globals.{handle}`, so it has no hyphens.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the globals folder is no set.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid global set: {problem}", path.display())))
    }

    /// Writes the set to its YAML file, creating the globals folder if needed.
    pub async fn save(&mut self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;
        self.fill_built_in();

        // Values of fields the set no longer has would otherwise stay in the file forever.
        let handles: Vec<String> = self.all_fields().map(|field| field.handle.clone()).collect();

        self.data.retain(|handle, _| handles.contains(handle));

        for own in self.websites.values_mut() {
            own.retain(|handle, _| handles.contains(handle));
        }

        self.websites.retain(|_, own| !own.is_empty());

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

    /// Reads a set from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut set: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        set.handle = handle.to_owned();
        set.check()?;
        set.fill_built_in();

        Ok(set)
    }

    /// Gives the set for search engines the fields CRUST adds to it. A field the set defines
    /// under one of their handles stays the set's.
    fn fill_built_in(&mut self) {
        self.built_in = if self.handle == SEO {
            SEO_FIELDS
                .into_iter()
                .filter(|(handle, _)| self.own_fields().all(|field| field.handle != *handle))
                .map(|(handle, kind)| Field::plain(handle, kind))
                .collect()
        } else {
            Vec::new()
        };
    }

    /// The values a website shows: its own, and the default website's wherever it has none.
    pub fn data_on(&self, website: &Website) -> Map<String, Value> {
        let mut data = self.data.clone();

        if !website.is_default() {
            data.extend(self.websites.get(&website.handle).cloned().unwrap_or_default());
        }

        data
    }

    /// The fields the set's file defines, across all tabs.
    fn own_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields
            .iter()
            .chain(self.tabs.iter().flat_map(|tab| tab.fields.iter()))
    }

    /// Every field of the set, across all tabs, in the order the form shows them.
    pub fn all_fields(&self) -> impl Iterator<Item = &Field> {
        self.own_fields().chain(self.built_in.iter())
    }

    /// How many fields the set defines that hold a value, which leaves out section headings.
    pub fn count_fields(&self) -> usize {
        self.own_fields()
            .filter(|field| field.kind != FieldType::Section)
            .count()
    }

    fn check(&self) -> Result<(), String> {
        if !self.fields.is_empty() && !self.tabs.is_empty() {
            return Err("a global set has either `fields` or `tabs`, not both".to_owned());
        }

        let fields: Vec<&Field> = self.own_fields().collect();

        content::check_fields(&fields, true, &[], content::Purpose::Globals)
    }

    /// Checks submitted values against the fields and returns what to store.
    ///
    /// Values for handles the set doesn't define are dropped. Errors are keyed by the value's
    /// path, such as `data.{handle}`, and carry translation keys.
    pub fn validate(&self, submitted: &Map<String, Value>) -> Result<Map<String, Value>, InvalidInput> {
        let mut errors = InvalidInput::new();
        let data = content::clean_fields(self.all_fields(), submitted, "data", &mut errors);

        if errors.is_empty() { Ok(data) } else { Err(errors) }
    }

    /// The set as the blueprint editor needs it, with every text in every locale.
    pub fn for_editing(&self) -> Value {
        serde_json::json!({
            "handle": self.handle,
            "title": self.title.texts(),
            "tabs": content::tabs_for_editing(&self.fields, &self.tabs),
        })
    }

    /// The set as the admin shows it, with labels in the given locale and the stored values.
    pub fn for_admin(&self, locale: &str) -> Value {
        let mut tabs = content::tabs_for_admin(&self.fields, &self.tabs, locale);

        // The built-in fields follow the set's own on the form's last page, named and explained
        // in the admin's language.
        if let Some(fields) = tabs.last_mut().and_then(|tab| tab["fields"].as_array_mut()) {
            fields.extend(self.built_in.iter().map(|field| {
                let mut shown = field.for_admin(locale);
                let key = format!("globals.seo.{}", field.handle);

                shown["instructions"] = locale::translate(locale, &format!("{key}.instructions")).into();
                shown["label"] = locale::translate(locale, &key).into();

                shown
            }));
        }

        serde_json::json!({
            "handle": self.handle,
            "title": self.title.in_locale(locale),
            "tabs": tabs,
            "data": self.data,
        })
    }
}

fn directory() -> PathBuf {
    content::folder("globals")
}
