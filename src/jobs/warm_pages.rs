use laravel::queue::{Queueable, job};

use crate::pages;
use crate::settings::Settings;

/// Empties the page cache and draws every page of the site into it again.
///
/// A large site has more pages than one request may take to draw, so the admin hands the work
/// to the queue.
#[derive(Queueable)]
pub struct WarmPages;

#[job(timeout = 1.hours())]
impl WarmPages {
    pub async fn handle(self) -> laravel::Result<()> {
        // The cache may have been turned off while the job waited.
        if !Settings::load().await?.cache.enabled {
            return pages::forget_warming().await;
        }

        pages::clear().await?;
        pages::warm().await?;

        Ok(())
    }
}
