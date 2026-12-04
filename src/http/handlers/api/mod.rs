//! The API other applications read the site's content through, under `/api/v1`. It gives out
//! what visitors of the site could see: published entries, menus, global values, and terms.

pub mod addresses;
pub mod collections;
pub mod entries;
pub mod globals;
pub mod navigation;
pub mod terms;
pub mod websites;

use laravel::prelude::*;

use crate::websites::Website;

/// Which website's content a request asks for.
#[laravel::query]
pub struct OnSite {
    /// The website's handle. Without it, the default website answers.
    site: Option<String>,
}

impl OnSite {
    async fn website(&self) -> laravel::Result<Website> {
        website(self.site.as_deref()).await
    }
}

/// The website with a handle, or the default one. A handle no website has finds nothing.
async fn website(handle: Option<&str>) -> laravel::Result<Website> {
    let mut websites = Website::all().await?;

    match handle {
        Some(handle) => websites
            .into_iter()
            .find(|website| website.handle == handle)
            .or_abort(404),
        None => Ok(websites.swap_remove(0)),
    }
}
