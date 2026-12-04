use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::events::ExampleEvent;
use crate::models::Entry;
use crate::search;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

/// The search of the site follows every entry: what's published is found, and nothing else.
#[listener]
async fn index_created_entry(event: Event<Created<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await
}

#[listener]
async fn index_updated_entry(event: Event<Updated<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await
}

#[listener]
async fn forget_deleted_entry(event: Event<Deleted<Entry>>) -> laravel::Result<()> {
    search::refresh(event.model.id).await
}
