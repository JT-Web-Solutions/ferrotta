use laravel::prelude::*;
use laravel::storage;

use crate::assets::Container;
use crate::config::services::Assets;
use crate::images::{self, Variant};
use crate::models::Asset;

/// Serves a variant of a picture, making it the first time it's asked for.
pub async fn show(Params((asset, signature, name)): Params<(i64, String, String)>) -> laravel::Result<Response> {
    let variant = Variant::parse(&name).or_abort(404)?;

    if !images::is_signed(asset, &name, &signature) {
        laravel::abort!(404);
    }

    let kept = storage::disk(images::DISK)?;
    let path = format!("{}/{name}", images::folder(asset));

    let file = if kept.exists(&path).await? {
        kept.get_with_limit(&path, u64::MAX).await?.to_vec()
    } else {
        let asset = Asset::find(asset).await?.or_abort(404)?;
        let container = Container::find(&asset.container).await?.or_abort(404)?;
        let limit = laravel::config().section::<Assets>().max_upload_mb.max(64) * 1024 * 1024;
        let picture = storage::disk(&container.disk)?
            .get_with_limit(&asset.path, limit)
            .await?;

        // Resizing keeps a processor busy, so it stays off the threads that answer requests.
        let file = tokio::task::spawn_blocking(move || variant.render(&picture))
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))??;

        kept.put(&path, file.clone()).await?;

        file
    };

    // The address changes whenever the variant would, so browsers may keep it for good.
    Ok(file.into_response().with_headers([
        ("content-type", variant.format.mime()),
        ("cache-control", "public, max-age=31536000, immutable"),
    ]))
}
