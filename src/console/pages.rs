use laravel::console::{Console, command};

use crate::pages;
use crate::settings::Settings;

/// Forget every page of the site that the page cache holds.
#[command("pages:clear")]
async fn clear_pages(console: &mut Console) -> laravel::Result<u8> {
    pages::clear().await?;

    console.success("The page cache is empty.");

    Ok(0)
}

/// Draw every page of the site and keep it in the page cache.
#[command("pages:warm")]
async fn warm_pages(console: &mut Console) -> laravel::Result<u8> {
    if !Settings::load().await?.cache.enabled {
        console.error("The page cache is turned off. Turn it on under Settings in the admin.");

        return Ok(1);
    }

    pages::clear().await?;

    let drawn = pages::warm().await?;

    console.success(format!("{drawn} pages are in the page cache."));

    Ok(0)
}
