use std::collections::{BTreeMap, HashMap};

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::content::{Collection, Label};
use crate::locale;
use crate::models::Entry;
use crate::navigation::{Item, Navigation};

const MAX_LENGTH: usize = 255;

/// One text per locale. A text left empty arrives as nothing.
type Texts = BTreeMap<String, Option<String>>;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveNavigation {
    /// Only read while creating; a menu keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    items: Option<Vec<ItemInput>>,
}

#[laravel::input]
pub struct ItemInput {
    entry: Option<i64>,
    title: Option<String>,
    url: Option<String>,
    children: Option<Vec<ChildInput>>,
}

/// An item below another one. It has everything an item has except items of its own.
#[laravel::input]
pub struct ChildInput {
    entry: Option<i64>,
    title: Option<String>,
    url: Option<String>,
}

#[derive(Serialize)]
struct Summary {
    handle: String,
    title: String,
    items: usize,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let menus: Vec<Summary> = Navigation::all()
        .await?
        .into_iter()
        .map(|menu| Summary {
            title: menu.title.in_locale(locale),
            items: menu.items.iter().map(|item| 1 + item.children.len()).sum(),
            handle: menu.handle,
        })
        .collect();

    Ok(inertia::render("Admin/Navigation/Index", props! { menus => menus }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Navigation/Create", props! {})
}

pub async fn store(form: Valid<SaveNavigation>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Navigation::is_handle(&handle) {
        errors.add("handle", "validation.navigation_handle");
    } else if Navigation::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.navigation_taken");
    }

    let menu = build(handle, &form, errors).await?;

    menu.save().await?;

    Ok(redirect!(edit, menu.handle).with("status", "navigation.created"))
}

pub async fn edit(Params(menu): Params<String>, request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let menu = Navigation::find(&menu).await?.or_abort(404)?;
    let collections = Collection::all().await?;
    let linked = linked(&collections, menu.entry_ids().collect(), locale).await?;

    let describe = |item: &Item| {
        json!({
            "entry": item.entry,
            "title": item.title.clone().unwrap_or_default(),
            "url": item.url.clone().unwrap_or_default(),
            // Nothing for an entry that was deleted since the item was added.
            "linked": item.entry.and_then(|id| linked.get(&id)),
        })
    };

    let items: Vec<Value> = menu
        .items
        .iter()
        .map(|item| {
            let mut described = describe(item);

            described["children"] = item.children.iter().map(describe).collect();
            described
        })
        .collect();

    let targets: Vec<Value> = collections
        .iter()
        .map(|collection| json!({ "handle": collection.handle, "title": collection.title.in_locale(locale), "page": collection.route.is_some() }))
        .collect();

    Ok(inertia::render(
        "Admin/Navigation/Edit",
        props! {
            menu => json!({ "handle": menu.handle, "title": menu.title.texts(), "items": items }),
            // The collections whose entries an item can lead to.
            collections => targets,
        },
    ))
}

pub async fn update(Params(menu): Params<String>, form: Valid<SaveNavigation>) -> laravel::Result<Redirect> {
    let menu = Navigation::find(&menu).await?.or_abort(404)?;

    build(menu.handle, &form, InvalidInput::new()).await?.save().await?;

    Ok(Redirect::back().with("status", "navigation.updated"))
}

pub async fn destroy(Params(menu): Params<String>) -> laravel::Result<Redirect> {
    Navigation::find(&menu).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(index).with("status", "navigation.deleted"))
}

/// What the editor shows about the entries a menu leads to, by entry id.
async fn linked(collections: &[Collection], ids: Vec<i64>, locale: &str) -> laravel::Result<HashMap<i64, Value>> {
    if ids.is_empty() {
        return Ok(HashMap::new());
    }

    let entries = Entry::query().filter(Entry::id.is_in(ids)).get().await?;

    Ok(entries
        .into_iter()
        .map(|entry| {
            let collection = collections
                .iter()
                .find(|collection| collection.handle == entry.collection);

            let described = json!({
                "title": entry.title,
                "published": entry.published,
                "collection": collection.map(|collection| collection.title.in_locale(locale)),
                // Without an address, the entry has no page a menu could lead to.
                "page": collection.is_some_and(|collection| collection.route.is_some()),
            });

            (entry.id, described)
        })
        .collect())
}

/// Builds the menu a form describes, or reports what's wrong with it under the form's own field names.
async fn build(handle: String, form: &SaveNavigation, mut errors: InvalidInput) -> laravel::Result<Navigation> {
    let title = form.title.as_ref().and_then(Label::from_texts);

    if form
        .title
        .as_ref()
        .and_then(|title| title.get(locale::DEFAULT)?.as_deref())
        .is_none_or(|text| text.trim().is_empty())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let inputs = form.items.as_deref().unwrap_or_default();
    let ids: Vec<i64> = inputs
        .iter()
        .flat_map(|item| std::iter::once(item.entry).chain(item.children.iter().flatten().map(|child| child.entry)))
        .flatten()
        .collect();

    let existing: Vec<i64> = if ids.is_empty() {
        Vec::new()
    } else {
        let entries = Entry::query().filter(Entry::id.is_in(ids)).get().await?;

        entries.into_iter().map(|entry| entry.id).collect()
    };

    let mut items = Vec::new();

    for (position, input) in inputs.iter().enumerate() {
        let path = format!("items.{position}");
        let mut item = build_item(input.entry, &input.title, &input.url, &path, &existing, &mut errors);

        for (index, child) in input.children.iter().flatten().enumerate() {
            let path = format!("{path}.children.{index}");

            item.children.push(build_item(
                child.entry,
                &child.title,
                &child.url,
                &path,
                &existing,
                &mut errors,
            ));
        }

        items.push(item);
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Navigation {
        handle,
        title: title.unwrap_or_else(|| Label::Plain(String::new())),
        items,
    })
}

/// Builds one item, reporting its problems under `path`.
fn build_item(
    entry: Option<i64>,
    title: &Option<String>,
    url: &Option<String>,
    path: &str,
    existing: &[i64],
    errors: &mut InvalidInput,
) -> Item {
    let title = title.as_deref().map(str::trim).filter(|title| !title.is_empty());

    if title.is_some_and(|title| title.chars().count() > MAX_LENGTH) {
        errors.add(format!("{path}.title"), "validation.too_long");
    }

    let url = match entry {
        Some(id) => {
            if !existing.contains(&id) {
                errors.add(format!("{path}.entry"), "validation.entry_missing");
            }

            None
        }
        None => {
            let url = url.as_deref().map(str::trim).unwrap_or_default();

            if title.is_none() {
                errors.add(format!("{path}.title"), "validation.required");
            }

            if url.is_empty() {
                errors.add(format!("{path}.url"), "validation.required");
            } else if url.len() > 2048 || !Navigation::is_url(url) {
                errors.add(format!("{path}.url"), "validation.navigation_url");
            }

            Some(url.to_owned())
        }
    };

    Item {
        entry,
        title: title.map(str::to_owned),
        url,
        children: Vec::new(),
    }
}
