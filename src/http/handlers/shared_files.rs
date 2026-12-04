use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::assets::{self, Container};
use crate::models::Asset;

/// Hands out a private file to whoever was given a link to it, until the link runs out.
pub async fn show(Params((asset, expires, signature)): Params<(i64, i64, String)>) -> laravel::Result<FileResponse> {
    laravel::abort_unless(assets::is_shared(asset, expires, &signature), 404)?;

    let asset = Asset::find(asset).await?.or_abort(404)?;
    let container = Container::find(&asset.container).await?.or_abort(404)?;

    Ok(storage::disk(&container.disk)?
        .download(&asset.path)?
        .name(&asset.name)
        .content_type(&asset.mime))
}
