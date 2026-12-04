use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::locale;
use crate::models::User;
use crate::tree;
use crate::websites::Workspace;

#[laravel::input]
#[validate(authenticated)]
pub struct ArrangeEntries {
    /// Every entry of the collection on the website being worked on, in the order of the tree.
    items: Option<Vec<Placed>>,
}

#[laravel::input]
pub struct Placed {
    id: Option<i64>,
    /// The entry this one is below. Nothing for a page at the top.
    parent: Option<i64>,
}

async fn tree_of(collection: &str) -> laravel::Result<Collection> {
    let collection = Collection::find(collection).await?.or_abort(404)?;

    laravel::abort_unless(collection.tree, 404)?;

    Ok(collection)
}

/// The collection's pages on the website being worked on, as the tree they form.
pub async fn edit(Params(collection): Params<String>, request: Request) -> laravel::Result<Page> {
    let collection = tree_of(&collection).await?;
    let workspace = Workspace::of(&request).await?;
    let items: Vec<Value> = tree::ordered(&collection, &workspace.current()?.handle)
        .await?
        .into_iter()
        .map(|(entry, depth)| {
            json!({
                "id": entry.id,
                "title": entry.title,
                "slug": entry.slug,
                "depth": depth,
                "published": entry.published,
                // The home page stays at the top and has no pages below it.
                "fixed": !tree::takes_children(&collection, &entry),
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Entries/Tree",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            items => items,
        },
    ))
}

pub async fn update(
    Params(collection): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: Valid<ArrangeEntries>,
) -> laravel::Result<Redirect> {
    let collection = tree_of(&collection).await?;
    let site = Workspace::with(&auth, &session).await?.current()?.handle.clone();
    let wanted: Vec<(i64, Option<i64>)> = form
        .items
        .iter()
        .flatten()
        .filter_map(|item| Some((item.id?, item.parent)))
        .collect();

    // Someone else may have added or deleted a page since the tree was opened.
    if !tree::arrange(&collection, &site, &wanted).await? {
        return Ok(Redirect::back().with("status", "entries.tree.outdated"));
    }

    Ok(Redirect::back().with("status", "entries.tree.updated"))
}
