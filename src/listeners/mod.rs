use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::activity::Subject;
use crate::events::ExampleEvent;
use crate::models::{Asset, Entry, Redirection, Term, User};
use crate::{activity, admin_search, redirects, search};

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

/// The activity log follows what users change. Each listener leaves out the updates CRUST makes
/// by itself, such as counting a redirect's visitors.
fn entry_subject(entry: &Entry) -> Subject<'_> {
    Subject::new("entry", &entry.title)
        .detail(&entry.collection)
        .site(&entry.site)
}

#[listener]
async fn log_created_entry(event: Event<Created<Entry>>) -> laravel::Result<()> {
    activity::record("created", entry_subject(&event.model)).await
}

#[listener]
async fn log_updated_entry(event: Event<Updated<Entry>>) -> laravel::Result<()> {
    let action = match event.changes.has(Entry::published) {
        true if event.model.published => "published",
        true => "unpublished",
        false => "updated",
    };

    activity::record(action, entry_subject(&event.model)).await
}

#[listener]
async fn log_deleted_entry(event: Event<Deleted<Entry>>) -> laravel::Result<()> {
    activity::record("deleted", entry_subject(&event.model)).await
}

fn term_subject(term: &Term) -> Subject<'_> {
    Subject::new("term", &term.title).detail(&term.taxonomy)
}

#[listener]
async fn log_created_term(event: Event<Created<Term>>) -> laravel::Result<()> {
    activity::record("created", term_subject(&event.model)).await
}

#[listener]
async fn log_updated_term(event: Event<Updated<Term>>) -> laravel::Result<()> {
    activity::record("updated", term_subject(&event.model)).await
}

#[listener]
async fn log_deleted_term(event: Event<Deleted<Term>>) -> laravel::Result<()> {
    activity::record("deleted", term_subject(&event.model)).await
}

#[listener]
async fn log_created_asset(event: Event<Created<Asset>>) -> laravel::Result<()> {
    activity::record("created", Subject::new("asset", &event.model.name)).await
}

#[listener]
async fn log_updated_asset(event: Event<Updated<Asset>>) -> laravel::Result<()> {
    activity::record("updated", Subject::new("asset", &event.model.name)).await
}

#[listener]
async fn log_deleted_asset(event: Event<Deleted<Asset>>) -> laravel::Result<()> {
    activity::record("deleted", Subject::new("asset", &event.model.name)).await
}

#[listener]
async fn log_created_user(event: Event<Created<User>>) -> laravel::Result<()> {
    activity::record("created", Subject::new("user", &event.model.name)).await
}

#[listener]
async fn log_updated_user(event: Event<Updated<User>>) -> laravel::Result<()> {
    let changes = &event.changes;

    // Signing in and out renews the token that remembers a user, which is no change to them.
    if changes.has(User::name)
        || changes.has(User::email)
        || changes.has(User::role)
        || changes.has(User::password)
        || changes.has(User::two_factor_confirmed_at)
    {
        activity::record("updated", Subject::new("user", &event.model.name)).await?;
    }

    Ok(())
}

#[listener]
async fn log_deleted_user(event: Event<Deleted<User>>) -> laravel::Result<()> {
    activity::record("deleted", Subject::new("user", &event.model.name)).await
}

fn redirect_subject(redirect: &Redirection) -> Subject<'_> {
    Subject::new("redirect", &redirect.source).site(&redirect.site)
}

#[listener]
async fn log_created_redirect(event: Event<Created<Redirection>>) -> laravel::Result<()> {
    activity::record("created", redirect_subject(&event.model)).await
}

#[listener]
async fn log_updated_redirect(event: Event<Updated<Redirection>>) -> laravel::Result<()> {
    let changes = &event.changes;

    if changes.has(Redirection::source) || changes.has(Redirection::target) || changes.has(Redirection::status) {
        activity::record("updated", redirect_subject(&event.model)).await?;
    }

    Ok(())
}

#[listener]
async fn log_deleted_redirect(event: Event<Deleted<Redirection>>) -> laravel::Result<()> {
    activity::record("deleted", redirect_subject(&event.model)).await
}
