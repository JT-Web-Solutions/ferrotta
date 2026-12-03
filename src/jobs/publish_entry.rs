use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

use crate::models::Entry;
use crate::pages;

/// Publishes a scheduled entry once its publication date has come.
///
/// The job is dispatched with a delay until that date. An entry that was deleted, published by
/// hand, set back to a draft, or moved to a later date in the meantime is left alone; moving the
/// date dispatches a job of its own.
#[derive(Queueable)]
pub struct PublishEntry {
    pub entry_id: i64,
}

#[job]
impl PublishEntry {
    pub async fn handle(self) -> laravel::Result<()> {
        let Some(mut entry) = Entry::find(self.entry_id).await? else {
            return Ok(());
        };

        let now: Timestamp = laravel::now().into();
        let due = entry.publish_at.is_some_and(|at| at <= now);

        if entry.is_scheduled() && due {
            entry.update().published(true).await?;

            // The entry's page and the lists it belongs on were drawn without it.
            pages::clear().await?;
        }

        Ok(())
    }
}
