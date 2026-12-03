use laravel::prelude::*;

use crate::pages;
use crate::settings::Settings;

/// Warms the cache: draws every page of the site, so the first visitor already gets a stored one.
pub async fn store() -> laravel::Result<Redirect> {
    if !Settings::load().await?.cache.enabled {
        return Ok(Redirect::back().with("status", "settings.cache.disabled"));
    }

    pages::clear().await?;

    pages::warm().await?;

    Ok(Redirect::back().with("status", "settings.cache.warmed"))
}

/// Clears the cache, so every page is drawn again the next time it's asked for.
pub async fn destroy() -> laravel::Result<Redirect> {
    pages::clear().await?;

    Ok(Redirect::back().with("status", "settings.cache.cleared"))
}
