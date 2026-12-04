use laravel::auth::Auth;
use laravel::prelude::*;
use serde_json::json;

use super::entries;
use crate::content::Collection;
use crate::models::{Entry, User};
use crate::websites::{SESSION_KEY, Website, Workspace};

#[laravel::input]
#[validate(authenticated)]
pub struct Localize {
    /// The handle of the website to make the entry for.
    #[validate(required)]
    website: String,
}

/// Makes an entry of the default website for another website, as a draft that takes over every
/// value until it's given its own.
pub async fn store(
    Params((collection, entry)): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    form: Valid<Localize>,
) -> laravel::Result<Redirect> {
    let collection = Collection::find(&collection).await?.or_abort(404)?;
    let website = Website::find(&form.website)
        .await?
        .filter(|website| !website.is_default())
        .or_abort(404)?;

    Workspace::with(&auth, &session).await?.check(&website.handle)?;

    let origin = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(entry))
        .filter(Entry::origin_id.is_null())
        .filter(Entry::site.eq(crate::websites::DEFAULT))
        .first()
        .await?
        .or_abort(404)?;

    let existing = Entry::query()
        .filter(Entry::origin_id.eq(origin.id))
        .filter(Entry::site.eq(&website.handle))
        .first()
        .await?;

    session.put(SESSION_KEY, &website.handle);

    if let Some(existing) = existing {
        return Ok(redirect!(entries::edit, (collection.handle, existing.id)));
    }

    // The new entry goes below the page its origin is below, where the website has that page.
    let parent = match origin.parent_id.filter(|_| collection.tree) {
        Some(parent) => Entry::query()
            .filter(Entry::origin_id.eq(parent))
            .filter(Entry::site.eq(&website.handle))
            .first()
            .await?
            .map(|parent| parent.id),
        None => None,
    };

    let created = Entry::create()
        .collection(&collection.handle)
        .site(&website.handle)
        .origin_id(Some(origin.id))
        .parent_id(parent)
        .slug(free_slug(&collection, &website, &origin.slug).await?)
        .title(&origin.title)
        .template(origin.template.clone())
        .data(json!({}))
        .await?;

    Ok(redirect!(entries::edit, (collection.handle, created.id)).with("status", "entries.localized"))
}

/// The origin's slug, or the next free one when the website has an entry of its own under it.
async fn free_slug(collection: &Collection, website: &Website, slug: &str) -> laravel::Result<String> {
    let taken: Vec<String> = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::slug.starts_with(slug))
        .get()
        .await?
        .into_iter()
        .map(|entry| entry.slug)
        .collect();

    let mut free = slug.to_owned();
    let mut number = 2;

    while taken.contains(&free) {
        free = format!("{slug}-{number}");
        number += 1;
    }

    Ok(free)
}
