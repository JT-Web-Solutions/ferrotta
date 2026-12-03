use std::collections::{BTreeMap, HashMap};

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::{Value, json};

use crate::content::{Collection, Label};
use crate::locale;
use crate::models::{Entry, User};
use crate::navigation::{Item, Navigation};
use crate::websites::Workspace;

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
    collection: Option<String>,
    title: Option<String>,
    url: Option<String>,
    new_tab: Option<bool>,
    children: Option<Vec<ChildInput>>,
}

/// An item below another one. It has everything an item has except items of its own.
#[laravel::input]
pub struct ChildInput {
    entry: Option<i64>,
    collection: Option<String>,
    title: Option<String>,
    url: Option<String>,
    new_tab: Option<bool>,
}

#[derive(Serialize)]
struct Summary {
    handle: String,
    title: String,
    items: usize,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let menus: Vec<Summary> = Navigation::all()
        .await?
        .into_iter()
        .map(|menu| Summary {
            title: menu.title.in_locale(locale),
            items: menu.items_on(website).iter().map(|item| 1 + item.children.len()).sum(),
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
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let collections = Collection::all().await?;
    let linked = linked(&collections, menu.entry_ids(website).collect(), locale).await?;

    let describe = |item: &Item| {
        let listed = item.collection.as_deref().and_then(|handle| {
            let collection = collections.iter().find(|collection| collection.handle == handle)?;

            Some(json!({ "title": collection.title.in_locale(locale), "url": collection.list_path() }))
        });

        json!({
            "entry": item.entry,
            "collection": item.collection,
            // Nothing for a collection that was deleted since the item was added.
            "listed": listed,
            "title": item.title.clone().unwrap_or_default(),
            "url": item.url.clone().unwrap_or_default(),
            "new_tab": item.new_tab,
            // Nothing for an entry that was deleted since the item was added.
            "linked": item.entry.and_then(|id| linked.get(&id)),
        })
    };

    let items: Vec<Value> = menu
        .items_on(website)
        .iter()
        .map(|item| {
            let mut described = describe(item);

            described["children"] = item.children.iter().map(describe).collect();
            described
        })
        .collect();

    let targets: Vec<Value> = collections
        .iter()
        .map(|collection| json!({ "handle": collection.handle, "title": collection.title.in_locale(locale), "page": collection.route.is_some(), "list_url": collection.list_path() }))
        .collect();

    Ok(inertia::render(
        "Admin/Navigation/Edit",
        props! {
            menu => json!({ "handle": menu.handle, "title": menu.title.texts(), "items": items }),
            // On another website than the default one: whether it has a menu of its own, or
            // shows the default website's until this one is saved.
            own => (!website.is_default()).then(|| menu.is_own_on(website)),
            // The collections whose entries an item can lead to.
            collections => targets,
        },
    ))
}

pub async fn update(
    Params(menu): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: Valid<SaveNavigation>,
) -> laravel::Result<Redirect> {
    let mut menu = Navigation::find(&menu).await?.or_abort(404)?;
    let workspace = Workspace::with(&auth, &session).await?;
    let website = workspace.current()?;
    let saved = build(menu.handle.clone(), &form, InvalidInput::new()).await?;

    menu.title = saved.title;

    // Saving on another website gives that website its own menu and leaves the others alone.
    if website.is_default() {
        menu.items = saved.items;
    } else {
        menu.websites.insert(website.handle.clone(), saved.items);
    }

    menu.save().await?;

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

    let collections = Collection::all().await?;
    let known = Known {
        entries: existing,
        collections: collections
            .iter()
            .map(|collection| collection.handle.as_str())
            .collect(),
    };

    let mut items = Vec::new();

    for (position, input) in inputs.iter().enumerate() {
        let path = format!("items.{position}");
        let target = (input.entry, input.collection.as_deref(), input.url.as_deref());
        let mut item = build_item(target, &input.title, &path, &known, &mut errors);

        item.new_tab = input.new_tab.unwrap_or_default();

        for (index, child) in input.children.iter().flatten().enumerate() {
            let path = format!("{path}.children.{index}");

            let target = (child.entry, child.collection.as_deref(), child.url.as_deref());
            let mut below = build_item(target, &child.title, &path, &known, &mut errors);

            below.new_tab = child.new_tab.unwrap_or_default();
            item.children.push(below);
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
        websites: Default::default(),
    })
}

/// What an item may lead to.
struct Known<'a> {
    entries: Vec<i64>,
    collections: Vec<&'a str>,
}

/// Builds one item, reporting its problems under `path`. The target is its entry, its collection,
/// or its address, in that order of precedence.
fn build_item(
    (entry, collection, url): (Option<i64>, Option<&str>, Option<&str>),
    title: &Option<String>,
    path: &str,
    known: &Known<'_>,
    errors: &mut InvalidInput,
) -> Item {
    let title = title.as_deref().map(str::trim).filter(|title| !title.is_empty());
    let collection = collection.filter(|_| entry.is_none());

    if title.is_some_and(|title| title.chars().count() > MAX_LENGTH) {
        errors.add(format!("{path}.title"), "validation.too_long");
    }

    if entry.is_some_and(|id| !known.entries.contains(&id)) {
        errors.add(format!("{path}.entry"), "validation.entry_missing");
    }

    if collection.is_some_and(|handle| !known.collections.contains(&handle)) {
        errors.add(format!("{path}.collection"), "validation.collection_missing");
    }

    let url = if entry.is_some() || collection.is_some() {
        None
    } else {
        let url = url.map(str::trim).unwrap_or_default();

        if title.is_none() {
            errors.add(format!("{path}.title"), "validation.required");
        }

        if url.is_empty() {
            errors.add(format!("{path}.url"), "validation.required");
        } else if url.len() > 2048 || !Navigation::is_url(url) {
            errors.add(format!("{path}.url"), "validation.navigation_url");
        }

        Some(url.to_owned())
    };

    Item {
        entry,
        collection: collection.map(str::to_owned),
        title: title.map(str::to_owned),
        url,
        new_tab: false,
        children: Vec::new(),
    }
}
