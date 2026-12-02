//! Turns entries into what the site's templates show.

use std::collections::HashMap;

use laravel::storage;
use markdown::Options;
use serde_json::{Map, Value, json};

use crate::content::{Collection, Field, FieldType, UPLOADS};
use crate::models::Entry;
use crate::navigation::{Item, Navigation};

/// The template that frames every page, which is no page of its own.
const LAYOUT: &str = "layout";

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
        && !name.starts_with('_')
        && !name.is_empty()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Everything a template is given to show an entry.
pub async fn page(
    collections: &[Collection],
    collection: &Collection,
    entry: &Entry,
    locale: &str,
) -> laravel::Result<Value> {
    let nav = menus(collections, collection.url_for(&entry.slug).as_deref()).await?;

    let fields: Vec<&Field> = collection.all_fields().collect();
    let data = entry.data.as_object().cloned().unwrap_or_default();

    let mut ids = Vec::new();
    linked_ids(&fields, &data, &mut ids);

    let site = Site {
        locale,
        linked: linked_entries(collections, ids).await?,
        uploads: storage::disk("public")?.url(UPLOADS).await?,
    };

    let values = site.values(&fields, &data);

    let listed = listed(&fields, &values, locale);

    // What every entry has comes last, so no field can stand in for it.
    let mut shown = values;
    shown.extend(summary(collection, entry));
    shown.insert("published_at".to_owned(), json!(entry.publish_at));

    Ok(json!({
        "entry": shown,
        "fields": listed,
        "collection": { "handle": collection.handle, "title": collection.title.in_locale(locale) },
        "site": { "name": laravel::config().app.name, "locale": locale },
        "nav": nav,
    }))
}

/// The site's menus as templates show them, by handle. `current` is the address of the page being shown.
///
/// Items that lead to a draft, a scheduled entry, or an entry without a page are left out, along
/// with the items below them.
pub async fn menus(collections: &[Collection], current: Option<&str>) -> laravel::Result<Map<String, Value>> {
    let menus = Navigation::all().await?;
    let ids: Vec<i64> = menus.iter().flat_map(Navigation::entry_ids).collect();
    let pages = linked_entries(collections, ids).await?;

    Ok(menus
        .into_iter()
        .map(|menu| {
            let items = menu.items.iter().filter_map(|item| menu_item(item, &pages, current));

            (menu.handle, items.collect())
        })
        .collect())
}

fn menu_item(item: &Item, pages: &HashMap<i64, Value>, current: Option<&str>) -> Option<Value> {
    let page = item.entry.map(|id| pages.get(&id));

    let (title, url) = match page {
        Some(page) => {
            let page = page?;

            (item.title.as_deref().or(page["title"].as_str())?, page["url"].as_str()?)
        }
        None => (item.title.as_deref()?, item.url.as_deref()?),
    };

    let children: Vec<Value> = item
        .children
        .iter()
        .filter_map(|child| menu_item(child, pages, current))
        .collect();

    Some(json!({
        "title": title,
        "url": url,
        "active": current == Some(url),
        // Whether the page being shown is one of the items below this one.
        "open": children.iter().any(|child| child["active"] == true),
        "external": url.starts_with("http://") || url.starts_with("https://"),
        "children": children,
    }))
}

/// The fields in the form's order with their values, for templates that show whatever a collection has.
fn listed(fields: &[&Field], values: &Map<String, Value>, locale: &str) -> Vec<Value> {
    fields
        .iter()
        .map(|field| {
            let value = values.get(&field.handle);
            let row_fields: Vec<&Field> = field.fields.iter().collect();
            let rows: Vec<Vec<Value>> = rows_in(value).map(|row| listed(&row_fields, row, locale)).collect();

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
    locale: &'a str,
    /// The published entries that fields link to, as templates see them.
    linked: HashMap<i64, Value>,
    /// The address the uploads folder is served under.
    uploads: String,
}

impl Site<'_> {
    fn values(&self, fields: &[&Field], data: &Map<String, Value>) -> Map<String, Value> {
        fields
            .iter()
            .filter(|field| field.kind != FieldType::Section)
            .map(|field| (field.handle.clone(), self.value(field, data.get(&field.handle))))
            .collect()
    }

    fn value(&self, field: &Field, stored: Option<&Value>) -> Value {
        let text = stored.and_then(Value::as_str).unwrap_or_default();

        match field.kind {
            FieldType::Markdown => json!(html_from_markdown(text)),
            FieldType::Select => json!({
                "value": text,
                "label": field.options.get(text).map(|label| label.in_locale(self.locale)),
            }),
            FieldType::Image if !text.is_empty() => json!({
                "path": text,
                "url": format!("{}{}", self.uploads, text.strip_prefix(UPLOADS).unwrap_or(text)),
            }),
            FieldType::Image => Value::Null,
            FieldType::Entries => ids_in(stored).filter_map(|id| self.linked.get(&id)).cloned().collect(),
            FieldType::Group => {
                let fields: Vec<&Field> = field.fields.iter().collect();

                rows_in(stored)
                    .map(|row| Value::Object(self.values(&fields, row)))
                    .collect()
            }
            FieldType::Toggle => json!(stored.and_then(Value::as_bool).unwrap_or_default()),
            FieldType::Number | FieldType::Date => stored.cloned().unwrap_or_default(),
            FieldType::Text | FieldType::Textarea | FieldType::Richtext | FieldType::Section => json!(text),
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

fn rows_in(stored: Option<&Value>) -> impl Iterator<Item = &Map<String, Value>> {
    stored
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_object)
}

fn linked_ids(fields: &[&Field], data: &Map<String, Value>, ids: &mut Vec<i64>) {
    for field in fields {
        let stored = data.get(&field.handle);

        match field.kind {
            FieldType::Entries => ids.extend(ids_in(stored)),
            FieldType::Group => {
                let fields: Vec<&Field> = field.fields.iter().collect();

                for row in rows_in(stored) {
                    linked_ids(&fields, row, ids);
                }
            }
            _ => {}
        }
    }
}

/// The linked entries a visitor may see: drafts and scheduled entries are left out.
async fn linked_entries(collections: &[Collection], ids: Vec<i64>) -> laravel::Result<HashMap<i64, Value>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let entries = Entry::query()
        .filter(Entry::id.is_in(ids))
        .filter(Entry::published.eq(true))
        .get()
        .await?;

    Ok(entries
        .iter()
        .filter_map(|entry| {
            let collection = collections
                .iter()
                .find(|collection| collection.handle == entry.collection)?;

            Some((entry.id, Value::Object(summary(collection, entry))))
        })
        .collect())
}

/// What every entry has, whatever its collection's fields.
fn summary(collection: &Collection, entry: &Entry) -> Map<String, Value> {
    let summary = json!({
        "id": entry.id,
        "title": entry.title,
        "slug": entry.slug,
        "url": collection.url_for(&entry.slug),
    });

    summary.as_object().cloned().unwrap_or_default()
}
