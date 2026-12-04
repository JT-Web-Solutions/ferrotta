use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::events::ExampleEvent;
use crate::models::{Asset, Entry, Term, User};
use crate::{admin_search, redirects, search};

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// The searches follow every entry: the site's finds what's published, the admin's everything.
#[listener]
async fn index_created_entry(event: Event<Created<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await?;
    admin_search::refresh_entry(event.model.id).await
}

#[listener]
async fn index_updated_entry(event: Event<Updated<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await?;
    admin_search::refresh_entry(event.model.id).await
}

#[listener]
async fn forget_deleted_entry(event: Event<Deleted<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await?;
    admin_search::refresh_entry(event.model.id).await
}

/// A published entry whose slug changes leaves a redirect behind, so its old address still works.
#[listener]
async fn redirect_moved_entry(event: Event<Updated<Entry>>) -> laravel::Result<()> {
    let entry = &event.model;
    let was_live = !event.changes.has(Entry::published) || *event.changes.old(Entry::published);

    if entry.published && was_live && event.changes.has(Entry::slug) {
        redirects::follow(entry, event.changes.old(Entry::slug)).await?;
    }

    Ok(())
}

/// The admin's search also follows terms, files, and users.
#[listener]
async fn index_created_term(event: Event<Created<Term>>) -> laravel::Result<()> {
    admin_search::refresh_term(event.model.id).await
}

#[listener]
async fn index_updated_term(event: Event<Updated<Term>>) -> laravel::Result<()> {
    admin_search::refresh_term(event.model.id).await
}

#[listener]
async fn forget_deleted_term(event: Event<Deleted<Term>>) -> laravel::Result<()> {
    admin_search::refresh_term(event.model.id).await
}

#[listener]
async fn index_created_asset(event: Event<Created<Asset>>) -> laravel::Result<()> {
    admin_search::refresh_asset(event.model.id).await
}

#[listener]
async fn index_updated_asset(event: Event<Updated<Asset>>) -> laravel::Result<()> {
    admin_search::refresh_asset(event.model.id).await
}

#[listener]
async fn forget_deleted_asset(event: Event<Deleted<Asset>>) -> laravel::Result<()> {
    admin_search::refresh_asset(event.model.id).await
}

#[listener]
async fn index_created_user(event: Event<Created<User>>) -> laravel::Result<()> {
    admin_search::refresh_user(event.model.id).await
}

#[listener]
async fn index_updated_user(event: Event<Updated<User>>) -> laravel::Result<()> {
    admin_search::refresh_user(event.model.id).await
}

#[listener]
async fn forget_deleted_user(event: Event<Deleted<User>>) -> laravel::Result<()> {
    admin_search::refresh_user(event.model.id).await
}
