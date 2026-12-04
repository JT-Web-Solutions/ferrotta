use std::collections::BTreeMap;
use std::path::PathBuf;

use indexmap::IndexMap;

use laravel::prelude::*;
use laravel::time::civil;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::config::services::Content;
use crate::locale;
use crate::richtext;

/// Field handles that every entry already has, as columns or as what templates are given.
const RESERVED_HANDLES: [&str; 5] = ["id", "title", "slug", "published", "url"];

/// Where a route puts the entry's slug.
const SLUG: &str = "{slug}";

/// The slug of the entry that answers `/` in a collection whose entries sit at the top of the site.
pub const HOME: &str = "home";

/// The file name of a collection's feed.
pub const FEED: &str = "feed.xml";

/// First path segments that belong to the application, so no collection may claim them.
const RESERVED_SEGMENTS: [&str; 6] = ["admin", "api", "build", "forms", "storage", "up"];

/// A group of entries that share the same fields, defined in `content/collections/{handle}.yaml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Collection {
    /// The file's name without `.yaml`, which also names the collection in URLs and the database.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The address of the collection's entries on the site, such as `/blog/{slug}`. Without one,
    /// its entries have no pages of their own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<String>,
    /// Whether the site lists the collection's entries at the route's folder, such as `/blog`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub list: bool,
    /// Whether the site offers the collection's newest entries as a feed, such as `/blog/feed.xml`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub feed: bool,
    /// Whether the entries are arranged as a tree of pages, whose addresses hold the slugs of
    /// the pages above them, as in `/services/design`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tree: bool,
    /// Whether the collection keeps the versions of its entries, and lets a published entry be
    /// changed without the changes going live.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub revisions: bool,
    /// The handle of the workflow that entries pass before they're published. It needs `revisions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<String>,
    /// The fields of a collection whose form has a single page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The pages of the form, each with its own fields. A collection has either `fields` or `tabs`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tabs: Vec<Tab>,
    /// The fields every collection with pages of its own brings along, for what a page tells
    /// search engines. They aren't part of the file; see [`Collection::with_seo`].
    #[serde(skip)]
    pub seo: Vec<Field>,
}

/// The fields an entry overrides the site's defaults for search engines with, and their types.
pub const SEO_FIELDS: [(&str, FieldType); 4] = [
    ("meta_title", FieldType::Text),
    ("meta_description", FieldType::Textarea),
    ("og_image", FieldType::Image),
    ("noindex", FieldType::Toggle),
];

/// One page of an entry's form.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Tab {
    pub title: Label,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
}

/// The shares of the form's width a field may take, in percent.
pub const WIDTHS: [u8; 6] = [25, 33, 50, 66, 75, 100];

fn full_width() -> u8 {
    100
}

fn is_full_width(width: &u8) -> bool {
    *width == 100
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub handle: String,
    #[serde(rename = "type")]
    pub kind: FieldType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instructions: Option<Label>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The choices of a `select` field as stored value and label, in the order the form lists them.
    #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
    pub options: IndexMap<String, Label>,
    /// How much of the form's width the field takes, in percent. Narrower fields sit side by side.
    #[serde(default = "full_width", skip_serializing_if = "is_full_width")]
    pub width: u8,
    /// The collection an `entries` field picks its entries from, or a `link` field may lead into.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    /// The taxonomy a `terms` field picks its terms from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taxonomy: Option<String>,
    /// The most entries an `entries` field may link, terms a `terms` field may hold, files an `images` or `files` field may
    /// hold, users a `users` field may name, items a `list` field may have, rows a `group` field may have, or blocks a
    /// `blocks` field may have.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<u32>,
    /// The fields of each row of a `group` field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The kinds of block a `blocks` field offers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sets: Vec<BlockSet>,
    /// When a form shows the field. Without it, the field is always there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_if: Option<Condition>,
}

/// What an earlier answer must be for a form to show a field.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    /// The handle of the field whose answer decides.
    pub field: String,
    pub is: Comparison,
    /// What the answer is compared with. `filled` and `empty` need none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Comparison {
    Equal,
    Different,
    Filled,
    Empty,
}

impl Condition {
    /// Whether the answers that were given so far let the field show.
    pub fn holds(&self, answers: &Map<String, Value>) -> bool {
        let answer = answers.get(&self.field);
        let given: Vec<String> = match answer {
            Some(Value::Array(values)) => values.iter().filter_map(as_answer).collect(),
            Some(value) => as_answer(value).into_iter().collect(),
            None => Vec::new(),
        };

        match self.is {
            Comparison::Equal => given.contains(&self.value),
            Comparison::Different => !given.contains(&self.value),
            Comparison::Filled => !given.is_empty(),
            Comparison::Empty => given.is_empty(),
        }
    }
}

/// An answer as the text a condition compares, or nothing for an answer that wasn't given.
fn as_answer(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(true) => Some("true".to_owned()),
        // A file that was sent along counts as an answer, under its name.
        Value::Object(file) => file.get("name").and_then(Value::as_str).map(str::to_owned),
        _ => None,
    }
}

/// A kind of block, such as a quote or a gallery, with the fields a block of that kind holds.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BlockSet {
    pub handle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Label>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
}

/// Where a stored block names its kind, which is why no field of a block may use that handle.
pub const BLOCK_TYPE: &str = "type";

/// The most items a `list` field holds, and the most rows and columns of a `table` field.
const LIST_ITEMS: usize = 200;
const TABLE_ROWS: usize = 200;
const TABLE_COLUMNS: usize = 20;
/// How long an item of a list or a cell of a table may be.
const CELL_LENGTH: usize = 1000;

/// What a `link` field holds: an address as it is, or `entry::12` and `asset::7` for an entry
/// and a file, whose addresses are looked up when the page is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link<'a> {
    Address(&'a str),
    Entry(i64),
    Asset(i64),
}

impl<'a> Link<'a> {
    pub fn parse(stored: &'a str) -> Option<Self> {
        let id = |id: &str| id.parse::<i64>().ok().filter(|id| *id > 0);

        if let Some(entry) = stored.strip_prefix("entry::") {
            return id(entry).map(Self::Entry);
        }

        if let Some(asset) = stored.strip_prefix("asset::") {
            return id(asset).map(Self::Asset);
        }

        is_address(stored, &["http://", "https://", "mailto:", "tel:", "/", "#"]).then_some(Self::Address(stored))
    }
}

/// Whether a text is an address that starts in one of these ways and has something after it.
fn is_address(text: &str, starts: &[&str]) -> bool {
    !text.contains(char::is_whitespace)
        && starts.iter().any(|start| {
            text.strip_prefix(start)
                .is_some_and(|rest| !rest.is_empty() || *start == "/")
        })
}

/// The text of an item of a list or a cell of a table. An empty one arrives as nothing.
fn text_of(value: &Value) -> Option<&str> {
    match value {
        Value::Null => Some(""),
        Value::String(text) => Some(text.trim()),
        _ => None,
    }
}

/// A color as `#rrggbb`, from that or the short `#rgb`.
fn color(text: &str) -> Option<String> {
    let digits = text.strip_prefix('#')?;

    if !digits.chars().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }

    match digits.len() {
        6 => Some(format!("#{}", digits.to_ascii_lowercase())),
        3 => Some(
            std::iter::once('#')
                .chain(digits.chars().flat_map(|digit| [digit, digit]))
                .collect::<String>()
                .to_ascii_lowercase(),
        ),
        _ => None,
    }
}

/// A time of day as `HH:MM`. Browsers may send seconds along, which are dropped.
fn time(text: &str) -> Option<String> {
    let mut parts = text.split(':');
    let (hours, minutes) = (parts.next()?, parts.next()?);
    let two_digits = |part: &str| part.len() == 2 && part.chars().all(|digit| digit.is_ascii_digit());

    if !two_digits(hours) || !two_digits(minutes) || parts.count() > 1 {
        return None;
    }

    (hours.parse::<u8>().ok()? < 24 && minutes.parse::<u8>().ok()? < 60).then(|| format!("{hours}:{minutes}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldType {
    Text,
    Textarea,
    Markdown,
    Richtext,
    Number,
    Toggle,
    Date,
    Select,
    /// Links to entries of a collection.
    Entries,
    /// Terms of a taxonomy, such as the topics of an article.
    Terms,
    /// An uploaded image.
    Image,
    /// Several pictures from the asset library, in an order of their own: a gallery.
    Images,
    /// Several files of any kind from the asset library, such as downloads.
    Files,
    /// Rows that each hold the same set of fields.
    Group,
    /// Blocks of different kinds in an order of the editor's choice, each with its kind's fields.
    Blocks,
    /// A form of the site that the page shows, by its handle.
    Form,
    /// A color, as `#rrggbb`.
    Color,
    /// A time of day, as `HH:MM`.
    Time,
    /// Text that keeps its line breaks and spaces, such as a code sample or an embed code.
    Code,
    /// The address of a video on YouTube or Vimeo, or of a video file.
    Video,
    /// Where a button or a teaser leads: an address, an entry, or a file. See [`Link`].
    Link,
    /// Users of the admin, such as the authors of an article, by their ids.
    Users,
    /// Short texts in an order, such as the steps of a recipe.
    List,
    /// Rows of cells, each a short text.
    Table,
    /// An email address.
    Email,
    Phone,
    /// One of the options, all of them in view.
    Radio,
    /// Any number of the options.
    Checkboxes,
    /// A number of stars, from one to five.
    Rating,
    /// A file the visitor sends along, kept where only the admin reaches it.
    Upload,
    /// A heading that divides the form; it stores nothing.
    Section,
}

impl FieldType {
    /// Whether a field of this type may be part of a `group` field's rows or of a block.
    pub fn fits_in_group(self) -> bool {
        !matches!(self, Self::Group | Self::Blocks | Self::Section)
    }

    /// Whether only forms on the site have fields of this type.
    pub fn only_in_forms(self) -> bool {
        matches!(self, Self::Rating | Self::Upload)
    }

    /// Whether a visitor of the site can fill in a field of this type.
    pub fn fits_in_form(self) -> bool {
        self.only_in_forms()
            || matches!(
                self,
                Self::Text
                    | Self::Textarea
                    | Self::Number
                    | Self::Toggle
                    | Self::Date
                    | Self::Select
                    | Self::Section
                    | Self::Email
                    | Self::Phone
                    | Self::Radio
                    | Self::Checkboxes
            )
    }

    /// Whether a field of this type offers options to choose from.
    pub fn has_options(self) -> bool {
        matches!(self, Self::Select | Self::Radio | Self::Checkboxes)
    }

    /// Whether a field of this type holds a list of assets, by their ids.
    pub fn lists_assets(self) -> bool {
        matches!(self, Self::Images | Self::Files)
    }
}

/// Text shown in the admin: either the same in every language, or one text per locale.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Label {
    Plain(String),
    Translated(BTreeMap<String, String>),
}

impl Label {
    /// A label from one text per locale, or nothing when every text is empty.
    ///
    /// A label that only has an English text is stored as plain text.
    ///
    /// Forms send an empty text as nothing at all, so each text may be missing.
    pub fn from_texts(texts: &BTreeMap<String, Option<String>>) -> Option<Self> {
        let texts: BTreeMap<String, String> = locale::SUPPORTED
            .iter()
            .filter_map(|locale| {
                let text = texts.get(*locale)?.as_deref()?.trim();

                (!text.is_empty()).then(|| ((*locale).to_owned(), text.to_owned()))
            })
            .collect();

        match texts.len() {
            0 => None,
            1 if texts.contains_key(locale::DEFAULT) => texts.into_values().next().map(Self::Plain),
            _ => Some(Self::Translated(texts)),
        }
    }

    /// The label's text in every supported locale, empty where it has none.
    pub fn texts(&self) -> BTreeMap<&'static str, String> {
        locale::SUPPORTED
            .iter()
            .map(|locale| {
                let text = match self {
                    Self::Plain(text) if *locale == locale::DEFAULT => text.clone(),
                    Self::Plain(_) => String::new(),
                    Self::Translated(texts) => texts.get(*locale).cloned().unwrap_or_default(),
                };

                (*locale, text)
            })
            .collect()
    }

    /// The text for a locale, falling back to English and then to any language the label has.
    pub fn in_locale(&self, locale: &str) -> String {
        match self {
            Self::Plain(text) => text.clone(),
            Self::Translated(texts) => texts
                .get(locale)
                .or_else(|| texts.get(locale::DEFAULT))
                .or_else(|| texts.values().next())
                .cloned()
                .unwrap_or_default(),
        }
    }
}

impl Collection {
    /// Every collection, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        // A site without a collections folder simply has no collections yet.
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

        let mut collections = Vec::with_capacity(handles.len());

        for handle in handles {
            collections.extend(Self::find(&handle).await?);
        }

        Ok(collections)
    }

    /// Whether a name can be a collection's handle and so its file name.
    pub fn is_handle(handle: &str) -> bool {
        !handle.is_empty()
            && handle
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }

    /// Whether a name can be a field's handle.
    pub fn is_field_handle(handle: &str) -> bool {
        !handle.is_empty()
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    /// Whether every entry already has a value of this name, such as its title.
    pub fn is_reserved(field_handle: &str) -> bool {
        RESERVED_HANDLES.contains(&field_handle)
    }

    /// Whether a pattern can be a collection's route: fixed lowercase segments that end in `{slug}`.
    pub fn is_route(route: &str) -> bool {
        let Some(segments) = route.strip_prefix('/') else {
            return false;
        };
        let mut segments: Vec<&str> = segments.split('/').collect();
        let is_fixed = |segment: &&str| {
            !segment.is_empty()
                && segment
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        };

        segments.pop() == Some(SLUG) && segments.iter().all(is_fixed)
    }

    /// Whether a route starts where the application's own pages live, such as `/admin`.
    pub fn is_reserved_route(route: &str) -> bool {
        route
            .trim_start_matches('/')
            .split('/')
            .next()
            .is_some_and(|segment| RESERVED_SEGMENTS.contains(&segment))
    }

    /// The path of the entry with this slug, when the collection's entries have pages.
    pub fn url_for(&self, slug: &str) -> Option<String> {
        let route = self.route.as_deref()?;

        Some(if route.len() == SLUG.len() + 1 && slug == HOME {
            "/".to_owned()
        } else {
            route.replace(SLUG, slug)
        })
    }

    /// The path of an entry's page, when the collection's entries have pages. In a tree, it
    /// holds the slugs of the pages above the entry.
    pub fn url_of(&self, entry: &crate::models::Entry) -> Option<String> {
        match entry.path.as_deref().filter(|_| self.tree) {
            Some(path) => self.url_for(path),
            None => self.url_for(&entry.slug),
        }
    }

    /// Whether one of the entries can be the site's home page: they sit at the top of the site.
    pub fn has_home(&self) -> bool {
        self.route.as_deref().is_some_and(|route| route.len() == SLUG.len() + 1)
    }

    /// Where a list of this route's entries would live: `/blog` for `/blog/{slug}`, nowhere for `/{slug}`.
    pub fn folder_of(route: &str) -> Option<&str> {
        route
            .strip_suffix(SLUG)
            .map(|folder| folder.trim_end_matches('/'))
            .filter(|folder| !folder.is_empty())
    }

    /// The path of the page that lists the collection's entries, when it has one.
    pub fn list_path(&self) -> Option<&str> {
        self.route.as_deref().filter(|_| self.list).and_then(Self::folder_of)
    }

    /// Where the collection's feed lives: next to its entries' pages, as in `/blog/feed.xml`.
    pub fn feed_path(&self) -> Option<String> {
        let route = self.route.as_deref().filter(|_| self.feed)?;

        Some(format!("{}/{FEED}", Self::folder_of(route).unwrap_or_default()))
    }

    /// The slug of the entry a path asks for, when the path fits the collection's route.
    pub fn slug_for<'a>(&self, path: &'a str) -> Option<&'a str> {
        let folder = self.route.as_deref()?.strip_suffix(SLUG)?;

        if path == "/" {
            return (folder == "/").then_some(HOME);
        }

        let slug = path.strip_prefix(folder)?.trim_end_matches('/');

        // Only a tree has pages below pages.
        (!slug.is_empty() && (self.tree || !slug.contains('/'))).then_some(slug)
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the collections folder is no collection.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid collection: {problem}", path.display())))
    }

    /// Writes the collection to its YAML file, creating the collections folder if needed.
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

    /// Removes the collection's YAML file. Its entries are a separate matter.
    pub async fn delete(self) -> laravel::Result<()> {
        tokio::fs::remove_file(directory().join(format!("{}.yaml", self.handle))).await?;

        Ok(())
    }

    /// Reads a collection from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut collection: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        collection.handle = handle.to_owned();
        collection.check()?;

        Ok(collection.with_seo())
    }

    /// Adds the fields for search engines to a collection whose entries have pages of their own.
    ///
    /// A field the collection defines under one of their handles stays as it is, so collections
    /// from before these fields were built in keep working.
    pub fn with_seo(mut self) -> Self {
        self.seo = if self.route.is_some() {
            SEO_FIELDS
                .into_iter()
                .filter(|(handle, _)| self.own_fields().all(|field| field.handle != *handle))
                .map(|(handle, kind)| Field::plain(handle, kind))
                .collect()
        } else {
            Vec::new()
        };

        self
    }

    /// The fields the collection's file defines, across all tabs.
    fn own_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields
            .iter()
            .chain(self.tabs.iter().flat_map(|tab| tab.fields.iter()))
    }

    /// Every field of the collection, across all tabs, in the order the form shows them.
    pub fn all_fields(&self) -> impl Iterator<Item = &Field> {
        self.own_fields().chain(self.seo.iter())
    }

    /// How many fields the collection defines that hold a value, which leaves out section headings.
    pub fn count_fields(&self) -> usize {
        self.own_fields()
            .filter(|field| field.kind != FieldType::Section)
            .count()
    }

    fn check(&self) -> Result<(), String> {
        if !self.fields.is_empty() && !self.tabs.is_empty() {
            return Err("a collection has either `fields` or `tabs`, not both".to_owned());
        }

        if let Some(route) = &self.route
            && (!Self::is_route(route) || Self::is_reserved_route(route))
        {
            return Err(format!(
                "the route `{route}` must look like `/{SLUG}` or `/blog/{SLUG}` and stay clear of the admin"
            ));
        }

        if self.tree && self.route.is_none() {
            return Err("a collection needs a `route` to arrange its entries as a tree of pages".to_owned());
        }

        if self.feed && self.route.is_none() {
            return Err("a collection needs a `route` to offer a feed".to_owned());
        }

        if self.list && self.list_path().is_none() {
            return Err(format!(
                "`list` needs a route with a folder, such as `/blog/{SLUG}`, where the list can live"
            ));
        }

        if self.workflow.is_some() && !self.revisions {
            return Err("`workflow` needs `revisions: true`, which keeps what waits for approval".to_owned());
        }

        let fields: Vec<&Field> = self.own_fields().collect();

        check_fields(&fields, true, &RESERVED_HANDLES, Purpose::Entries)
    }

    /// Checks submitted values against the fields and returns what to store.
    ///
    /// Values for handles the collection doesn't define are dropped. Errors are keyed by the
    /// value's path, such as `data.{handle}`, and carry translation keys.
    pub fn validate(&self, submitted: &Map<String, Value>) -> Result<Map<String, Value>, InvalidInput> {
        let mut errors = InvalidInput::new();
        let data = clean_fields(self.all_fields(), submitted, "data", &mut errors);

        if errors.is_empty() { Ok(data) } else { Err(errors) }
    }

    /// The collection as the blueprint editor needs it, with every text in every locale.
    pub fn for_editing(&self) -> Value {
        serde_json::json!({
            "handle": self.handle,
            "title": self.title.texts(),
            "route": self.route,
            "list": self.list,
            "feed": self.feed,
            "tree": self.tree,
            "revisions": self.revisions,
            "workflow": self.workflow,
            "tabs": tabs_for_editing(&self.fields, &self.tabs),
        })
    }

    /// The collection as the admin shows it, with labels in the given locale.
    pub fn for_admin(&self, locale: &str) -> Value {
        serde_json::json!({
            "handle": self.handle,
            "route": self.route,
            "list_url": self.list_path(),
            "tree": self.tree,
            "revisions": self.revisions,
            "title": self.title.in_locale(locale),
            "tabs": tabs_for_admin(&self.fields, &self.tabs, locale),
            // The form shows these on a page of their own, which it names and explains itself.
            "seo": self.seo.iter().map(|field| field.for_admin(locale)).collect::<Vec<Value>>(),
        })
    }
}

/// The pages of a form as the blueprint editor needs them, with every text in every locale.
pub(crate) fn tabs_for_editing(fields: &[Field], tabs: &[Tab]) -> Vec<Value> {
    let tab = |title: Value, fields: &[Field]| {
        let fields: Vec<Value> = fields.iter().map(Field::for_editing).collect();

        serde_json::json!({ "title": title, "fields": fields })
    };

    if tabs.is_empty() {
        vec![tab(serde_json::json!(no_texts()), fields)]
    } else {
        tabs.iter()
            .map(|page| tab(serde_json::json!(page.title.texts()), &page.fields))
            .collect()
    }
}

/// The pages of a form as the admin shows them, with labels in the given locale.
pub(crate) fn tabs_for_admin(fields: &[Field], tabs: &[Tab], locale: &str) -> Vec<Value> {
    let tab = |title: String, fields: &[Field]| {
        let fields: Vec<Value> = fields.iter().map(|field| field.for_admin(locale)).collect();

        serde_json::json!({ "title": title, "fields": fields })
    };

    // A form with a single page has one tab without a name.
    if tabs.is_empty() {
        vec![tab(String::new(), fields)]
    } else {
        tabs.iter()
            .map(|page| tab(page.title.in_locale(locale), &page.fields))
            .collect()
    }
}

fn no_texts() -> BTreeMap<&'static str, String> {
    Label::Plain(String::new()).texts()
}

/// What a list of fields is for, which decides the types it may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Purpose {
    /// The fields of entries, which every entry adds its title, slug, and status to.
    Entries,
    Globals,
    /// The questions of a form on the site.
    Form,
}

impl Purpose {
    pub fn allows(self, kind: FieldType) -> bool {
        match self {
            Self::Form => kind.fits_in_form(),
            Self::Entries | Self::Globals => !kind.only_in_forms(),
        }
    }
}

/// Says what's wrong with a form's fields. `reserved` are the handles every entry already has.
pub(crate) fn check_fields(
    fields: &[&Field],
    top_level: bool,
    reserved: &[&str],
    purpose: Purpose,
) -> Result<(), String> {
    for (index, field) in fields.iter().enumerate() {
        let handle = field.handle.as_str();

        if !Collection::is_field_handle(handle) {
            return Err(format!("the field handle `{handle}` may only use a-z, 0-9, and `_`"));
        }

        if reserved.contains(&handle) {
            return Err(format!(
                "every entry already has a `{handle}`, so no field may use that handle"
            ));
        }

        if fields[..index].iter().any(|earlier| earlier.handle == handle) {
            return Err(format!("the field handle `{handle}` is used twice"));
        }

        if !WIDTHS.contains(&field.width) {
            return Err(format!("the width of `{handle}` must be 25, 33, 50, 66, 75, or 100"));
        }

        if !purpose.allows(field.kind) {
            return Err(format!("the field `{handle}` has a type that doesn't belong here"));
        }

        if field.show_if.is_some() && purpose != Purpose::Form {
            return Err(format!("only a form's field can have `show_if`, not `{handle}`"));
        }

        if let Some(condition) = &field.show_if
            && !fields[..index].iter().any(|earlier| earlier.handle == condition.field)
        {
            return Err(format!(
                "`show_if` of `{handle}` must name a field that comes before it"
            ));
        }

        if !top_level && !field.kind.fits_in_group() {
            return Err(format!("the field `{handle}` can't be part of a group or a block"));
        }

        match field.kind {
            kind if kind.has_options() && field.options.is_empty() => {
                return Err(format!("the field `{handle}` needs `options`"));
            }
            FieldType::Entries if !field.collection.as_deref().is_some_and(Collection::is_handle) => {
                return Err(format!("the entries field `{handle}` needs a `collection`"));
            }
            FieldType::Terms
                if !field
                    .taxonomy
                    .as_deref()
                    .is_some_and(crate::taxonomies::Taxonomy::is_handle) =>
            {
                return Err(format!("the terms field `{handle}` needs a `taxonomy`"));
            }
            FieldType::Group => {
                if field.fields.is_empty() {
                    return Err(format!("the group field `{handle}` needs `fields`"));
                }

                let rows: Vec<&Field> = field.fields.iter().collect();

                check_fields(&rows, false, &[], purpose)?;
            }
            FieldType::Blocks => {
                if field.sets.is_empty() {
                    return Err(format!("the blocks field `{handle}` needs `sets`"));
                }

                for (index, set) in field.sets.iter().enumerate() {
                    let kind = set.handle.as_str();

                    if !Collection::is_field_handle(kind) {
                        return Err(format!("the set handle `{kind}` may only use a-z, 0-9, and `_`"));
                    }

                    if field.sets[..index].iter().any(|earlier| earlier.handle == kind) {
                        return Err(format!("the set handle `{kind}` is used twice"));
                    }

                    let fields: Vec<&Field> = set.fields.iter().collect();

                    check_fields(&fields, false, &[BLOCK_TYPE], purpose)?;
                }
            }
            _ => {}
        }
    }

    Ok(())
}

/// Cleans the values of some fields, collecting problems under `{path}.{handle}`.
pub(crate) fn clean_fields<'a>(
    fields: impl Iterator<Item = &'a Field>,
    submitted: &Map<String, Value>,
    path: &str,
    errors: &mut InvalidInput,
) -> Map<String, Value> {
    let mut data = Map::new();

    for field in fields.filter(|field| field.kind != FieldType::Section) {
        let path = format!("{path}.{}", field.handle);
        let value = submitted.get(&field.handle);

        let cleaned = match field.kind {
            FieldType::Group => field.clean_rows(value, &path, errors),
            FieldType::Blocks => field.clean_blocks(value, &path, errors),
            _ => field.clean(value),
        };

        match cleaned {
            Ok(value) => {
                data.insert(field.handle.clone(), value);
            }
            Err(message) => {
                errors.add(path, message);
            }
        }
    }

    data
}

impl Field {
    /// A field with nothing but a handle and a type.
    pub(crate) fn plain(handle: &str, kind: FieldType) -> Self {
        Self {
            handle: handle.to_owned(),
            kind,
            label: None,
            instructions: None,
            required: false,
            options: IndexMap::new(),
            width: full_width(),
            collection: None,
            taxonomy: None,
            max: None,
            fields: Vec::new(),
            sets: Vec::new(),
            show_if: None,
        }
    }

    /// Cleans the rows of a group. Problems inside a row are collected under `{path}.{row}.{handle}`.
    fn clean_rows(&self, value: Option<&Value>, path: &str, errors: &mut InvalidInput) -> Result<Value, &'static str> {
        let rows = match value {
            None | Some(Value::Null) => &Vec::new(),
            Some(Value::Array(rows)) => rows,
            Some(_) => return Err("validation.invalid"),
        };

        if rows.is_empty() && self.required {
            return Err("validation.required");
        }

        if self.max.is_some_and(|max| rows.len() > max as usize) {
            return Err("validation.too_many");
        }

        let mut cleaned = Vec::with_capacity(rows.len());

        for (index, row) in rows.iter().enumerate() {
            let Some(row) = row.as_object() else {
                return Err("validation.invalid");
            };

            cleaned.push(Value::Object(clean_fields(
                self.fields.iter(),
                row,
                &format!("{path}.{index}"),
                errors,
            )));
        }

        Ok(Value::Array(cleaned))
    }

    /// Cleans the blocks of a blocks field. Problems inside a block are collected under
    /// `{path}.{position}.{handle}`, counting every block that was sent.
    ///
    /// A block of a kind the field no longer offers is dropped, like any value without a field.
    fn clean_blocks(
        &self,
        value: Option<&Value>,
        path: &str,
        errors: &mut InvalidInput,
    ) -> Result<Value, &'static str> {
        let blocks = match value {
            None | Some(Value::Null) => &Vec::new(),
            Some(Value::Array(blocks)) => blocks,
            Some(_) => return Err("validation.invalid"),
        };

        let mut cleaned = Vec::with_capacity(blocks.len());

        for (index, block) in blocks.iter().enumerate() {
            let Some(block) = block.as_object() else {
                return Err("validation.invalid");
            };

            let Some(set) = self.set_of(block) else {
                continue;
            };

            let mut values = clean_fields(set.fields.iter(), block, &format!("{path}.{index}"), errors);

            values.insert(BLOCK_TYPE.to_owned(), Value::String(set.handle.clone()));
            cleaned.push(Value::Object(values));
        }

        if cleaned.is_empty() && self.required {
            return Err("validation.required");
        }

        if self.max.is_some_and(|max| cleaned.len() > max as usize) {
            return Err("validation.too_many");
        }

        Ok(Value::Array(cleaned))
    }

    /// The kind of a stored block, if the field still offers it.
    pub fn set_of(&self, block: &Map<String, Value>) -> Option<&BlockSet> {
        let kind = block.get(BLOCK_TYPE)?.as_str()?;

        self.sets.iter().find(|set| set.handle == kind)
    }

    /// The rows of a group or the blocks of a blocks field, each with the fields it holds.
    /// Any other field has none.
    pub fn rows<'a>(&'a self, stored: Option<&'a Value>) -> Vec<(Vec<&'a Field>, &'a Map<String, Value>)> {
        let rows = stored
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_object);

        match self.kind {
            FieldType::Group => rows.map(|row| (self.fields.iter().collect(), row)).collect(),
            FieldType::Blocks => rows
                .filter_map(|block| Some((self.set_of(block)?.fields.iter().collect(), block)))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Every field that rows or blocks of this field can hold.
    pub fn inner_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields
            .iter()
            .chain(self.sets.iter().flat_map(|set| set.fields.iter()))
    }

    /// Cleans the ids of the entries, terms, or assets a field links, keeping their order and dropping repeats.
    fn clean_ids(&self, value: Option<&Value>) -> Result<Value, &'static str> {
        let id = |value: &Value| match value {
            Value::Number(number) => number.as_i64(),
            Value::String(text) => text.trim().parse().ok(),
            _ => None,
        };

        let submitted = match value {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(ids)) => ids.iter().map(id).collect(),
            Some(single) => vec![id(single)],
        };

        let mut ids: Vec<i64> = Vec::with_capacity(submitted.len());

        for id in submitted {
            let id = id.filter(|id| *id > 0).ok_or("validation.invalid")?;

            if !ids.contains(&id) {
                ids.push(id);
            }
        }

        if ids.is_empty() && self.required {
            return Err("validation.required");
        }

        if self.max.is_some_and(|max| ids.len() > max as usize) {
            return Err("validation.too_many");
        }

        Ok(serde_json::json!(ids))
    }

    /// Short texts in their order, without the empty ones.
    fn clean_list(&self, value: Option<&Value>) -> Result<Value, &'static str> {
        let items: Vec<&str> = match value {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items
                .iter()
                .map(|item| text_of(item).ok_or("validation.invalid"))
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("validation.invalid"),
        };
        let items: Vec<&str> = items.into_iter().filter(|item| !item.is_empty()).collect();

        if items.is_empty() && self.required {
            return Err("validation.required");
        }

        if items.len() > self.max.map_or(LIST_ITEMS, |max| max as usize) {
            return Err("validation.too_many");
        }

        if items.iter().any(|item| item.chars().count() > CELL_LENGTH) {
            return Err("validation.too_long");
        }

        Ok(serde_json::json!(items))
    }

    /// Rows of the same number of cells, without the rows that are empty all through.
    fn clean_table(&self, value: Option<&Value>) -> Result<Value, &'static str> {
        let mut rows: Vec<Vec<String>> = Vec::new();

        for row in value.and_then(Value::as_array).into_iter().flatten() {
            let cells = row
                .as_array()
                .ok_or("validation.invalid")?
                .iter()
                .map(|cell| text_of(cell).map(str::to_owned).ok_or("validation.invalid"))
                .collect::<Result<Vec<_>, _>>()?;

            if cells.iter().any(|cell| !cell.is_empty()) {
                rows.push(cells);
            }
        }

        if !matches!(value, None | Some(Value::Null | Value::Array(_))) {
            return Err("validation.invalid");
        }

        if rows.is_empty() && self.required {
            return Err("validation.required");
        }

        let columns = rows.iter().map(Vec::len).max().unwrap_or_default();

        if rows.len() > TABLE_ROWS || columns > TABLE_COLUMNS {
            return Err("validation.too_many");
        }

        if rows.iter().flatten().any(|cell| cell.chars().count() > CELL_LENGTH) {
            return Err("validation.too_long");
        }

        for row in &mut rows {
            row.resize(columns, String::new());
        }

        Ok(serde_json::json!(rows))
    }

    pub(crate) fn clean(&self, value: Option<&Value>) -> Result<Value, &'static str> {
        if matches!(self.kind, FieldType::Entries | FieldType::Terms | FieldType::Users) || self.kind.lists_assets() {
            return self.clean_ids(value);
        }

        if self.kind == FieldType::List {
            return self.clean_list(value);
        }

        if self.kind == FieldType::Table {
            return self.clean_table(value);
        }

        if self.kind == FieldType::Toggle {
            let on = match value {
                None | Some(Value::Null) => false,
                Some(Value::Bool(on)) => *on,
                // Plain HTML forms send text instead of a boolean.
                Some(Value::String(text)) if matches!(text.as_str(), "1" | "true" | "on") => true,
                Some(Value::String(text)) if matches!(text.as_str(), "" | "0" | "false") => false,
                Some(_) => return Err("validation.invalid"),
            };

            // A form asks for consent with a box that has to be ticked.
            return if self.required && !on {
                Err("validation.accepted")
            } else {
                Ok(Value::Bool(on))
            };
        }

        if self.kind == FieldType::Checkboxes {
            let chosen: Vec<&str> = match value {
                None | Some(Value::Null) => Vec::new(),
                Some(Value::String(one)) if one.is_empty() => Vec::new(),
                Some(Value::String(one)) => vec![one.as_str()],
                Some(Value::Array(several)) => several
                    .iter()
                    .map(|choice| choice.as_str().ok_or("validation.invalid"))
                    .collect::<Result<_, _>>()?,
                Some(_) => return Err("validation.invalid"),
            };

            if chosen.iter().any(|choice| !self.options.contains_key(*choice)) {
                return Err("validation.option");
            }

            if chosen.is_empty() && self.required {
                return Err("validation.required");
            }

            // In the order the form lists the options, each one once.
            let chosen: Vec<&String> = self
                .options
                .keys()
                .filter(|option| chosen.contains(&option.as_str()))
                .collect();

            return Ok(serde_json::json!(chosen));
        }

        if self.kind == FieldType::Rating {
            let stars = match value {
                None | Some(Value::Null) => None,
                Some(Value::Number(stars)) => stars.as_u64(),
                Some(Value::String(text)) if text.trim().is_empty() => None,
                Some(Value::String(text)) => Some(text.trim().parse::<u64>().map_err(|_| "validation.invalid")?),
                Some(_) => return Err("validation.invalid"),
            };

            return match stars {
                Some(stars) if (1..=STARS).contains(&stars) => Ok(serde_json::json!(stars)),
                Some(_) => Err("validation.invalid"),
                None if self.required => Err("validation.required"),
                None => Ok(Value::Null),
            };
        }

        if self.kind == FieldType::Upload {
            return match value {
                // Only the server puts a file's record here; see `form_uploads::keep`.
                Some(file) if crate::form_uploads::is_kept(file) => Ok(file.clone()),
                None | Some(Value::Null) if self.required => Err("validation.required"),
                None | Some(Value::Null) => Ok(Value::Null),
                Some(_) => Err("validation.invalid"),
            };
        }

        if self.kind == FieldType::Number {
            let number = match value {
                None | Some(Value::Null) => None,
                Some(Value::Number(number)) => number.as_f64(),
                Some(Value::String(text)) if text.trim().is_empty() => None,
                // Plain HTML forms send text, and German keyboards type a decimal comma.
                Some(Value::String(text)) => Some(
                    text.trim()
                        .replace(',', ".")
                        .parse::<f64>()
                        .ok()
                        .filter(|number| number.is_finite())
                        .ok_or("validation.number")?,
                ),
                Some(_) => return Err("validation.number"),
            };

            return match number {
                Some(number) => Ok(serde_json::json!(number)),
                None if self.required => Err("validation.required"),
                None => Ok(Value::Null),
            };
        }

        if self.kind == FieldType::Image {
            return match value {
                None | Some(Value::Null) if self.required => Err("validation.required"),
                None | Some(Value::Null) => Ok(Value::Null),
                Some(Value::String(text)) if text.is_empty() && self.required => Err("validation.required"),
                Some(Value::String(text)) if text.is_empty() => Ok(Value::Null),
                // The id of the picture in the asset library.
                Some(Value::Number(id)) if id.as_i64().is_some_and(|id| id > 0) => {
                    Ok(value.cloned().unwrap_or_default())
                }
                // Entries saved before the asset library existed hold the file's path instead.
                Some(Value::String(path)) if is_upload_path(path) => Ok(Value::String(path.clone())),
                Some(_) => Err("validation.invalid"),
            };
        }

        let text = match value {
            None | Some(Value::Null) => "",
            Some(Value::String(text)) => text.trim(),
            Some(_) => return Err("validation.invalid"),
        };

        let clean_html;
        let text = if self.kind == FieldType::Richtext {
            clean_html = richtext::clean(text);
            clean_html.as_str()
        } else {
            text
        };

        if text.is_empty() {
            return if self.required {
                Err("validation.required")
            } else {
                Ok(Value::String(String::new()))
            };
        }

        match self.kind {
            FieldType::Date if text.parse::<civil::Date>().is_err() => Err("validation.date"),
            FieldType::Select | FieldType::Radio if !self.options.contains_key(text) => Err("validation.option"),
            FieldType::Email if !is_email(text) => Err("validation.email"),
            FieldType::Phone if !is_phone(text) => Err("validation.phone"),
            FieldType::Form if crate::forms::Form::find_now(text).is_none() => Err("validation.form_missing"),
            FieldType::Email | FieldType::Phone if text.chars().count() > 255 => Err("validation.too_long"),
            FieldType::Text if text.contains('\n') => Err("validation.single_line"),
            FieldType::Color => color(text).map(Value::String).ok_or("validation.color"),
            FieldType::Time => time(text).map(Value::String).ok_or("validation.time"),
            FieldType::Video if !is_address(text, &["http://", "https://", "/"]) => Err("validation.video"),
            FieldType::Link => match Link::parse(text) {
                Some(Link::Entry(_)) if self.collection.is_none() => Err("validation.link"),
                Some(_) => Ok(Value::String(text.to_owned())),
                None => Err("validation.link"),
            },
            _ => Ok(Value::String(text.to_owned())),
        }
    }

    /// The field's name in a language, which is made from its handle when it has none.
    pub fn label_in(&self, locale: &str) -> String {
        self.label
            .as_ref()
            .map_or_else(|| self.handle.headline(), |label| label.in_locale(locale))
    }

    pub(crate) fn for_admin(&self, locale: &str) -> Value {
        let options: Vec<Value> = self
            .options
            .iter()
            .map(|(value, label)| serde_json::json!({ "value": value, "label": label.in_locale(locale) }))
            .collect();
        // An editor chooses among the forms the site has right now.
        let options = if self.kind == FieldType::Form {
            crate::forms::Form::choices(locale)
        } else {
            options
        };
        let fields: Vec<Value> = self.fields.iter().map(|field| field.for_admin(locale)).collect();
        let sets: Vec<Value> = self
            .sets
            .iter()
            .map(|set| {
                let fields: Vec<Value> = set.fields.iter().map(|field| field.for_admin(locale)).collect();

                serde_json::json!({
                    "handle": set.handle,
                    "label": set.label.as_ref().map_or_else(|| set.handle.headline(), |label| label.in_locale(locale)),
                    "fields": fields,
                })
            })
            .collect();

        serde_json::json!({
            "handle": self.handle,
            "type": self.kind,
            "label": self.label.as_ref().map_or_else(|| self.handle.headline(), |label| label.in_locale(locale)),
            "instructions": self.instructions.as_ref().map(|text| text.in_locale(locale)),
            "required": self.required,
            "options": options,
            "width": self.width,
            "collection": self.collection,
            "taxonomy": self.taxonomy,
            "max": self.max,
            "fields": fields,
            "sets": sets,
            "show_if": self.show_if,
        })
    }

    fn for_editing(&self) -> Value {
        let texts = |label: Option<&Label>| label.map_or_else(no_texts, Label::texts);
        let options: Vec<Value> = self
            .options
            .iter()
            .map(|(value, label)| serde_json::json!({ "value": value, "label": label.texts() }))
            .collect();
        let fields: Vec<Value> = self.fields.iter().map(Self::for_editing).collect();
        let sets: Vec<Value> = self
            .sets
            .iter()
            .map(|set| {
                let fields: Vec<Value> = set.fields.iter().map(Self::for_editing).collect();

                serde_json::json!({ "handle": set.handle, "label": texts(set.label.as_ref()), "fields": fields })
            })
            .collect();

        serde_json::json!({
            "handle": self.handle,
            "type": self.kind,
            "label": texts(self.label.as_ref()),
            "instructions": texts(self.instructions.as_ref()),
            "required": self.required,
            "options": options,
            "width": self.width,
            "collection": self.collection,
            "taxonomy": self.taxonomy,
            "max": self.max,
            "fields": fields,
            "sets": sets,
            "show_if": self.show_if,
        })
    }
}

/// The most stars a rating can give.
pub const STARS: u64 = 5;

/// Whether a text looks like an email address: something, an `@`, and a domain with a dot.
pub fn is_email(text: &str) -> bool {
    let Some((name, domain)) = text.split_once('@') else {
        return false;
    };

    !name.is_empty()
        && !text.contains(char::is_whitespace)
        && !domain.contains('@')
        && domain
            .split_once('.')
            .is_some_and(|(host, rest)| !host.is_empty() && !rest.is_empty() && !rest.ends_with('.'))
}

/// Whether a text looks like a phone number, however its digits are grouped.
fn is_phone(text: &str) -> bool {
    text.chars().filter(char::is_ascii_digit).count() >= 5
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '/' | '(' | ')' | '.'))
}

/// The folder on the public disk that holds what editors upload.
pub const UPLOADS: &str = "uploads";

/// Whether a path names a file an editor uploaded, and nothing outside the uploads folder.
fn is_upload_path(path: &str) -> bool {
    path.strip_prefix(UPLOADS)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|name| {
            !name.is_empty()
                && !name.contains("..")
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/'))
        })
}

fn directory() -> PathBuf {
    folder("collections")
}

/// One of the folders the site's content structure is kept in, such as `collections`.
pub fn folder(name: &str) -> PathBuf {
    let config = laravel::config();

    config.app.base_path.join(&config.section::<Content>().path).join(name)
}
