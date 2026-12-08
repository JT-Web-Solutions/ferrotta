use laravel::prelude::*;

use crate::images::{self, Variant};

/// Serves a variant of a picture, making it the first time it's asked for.
pub async fn show(Params((asset, signature, name)): Params<(i64, String, String)>) -> laravel::Result<Response> {
    let variant = Variant::parse(&name).or_abort(404)?;

    if !images::is_signed(asset, &name, &signature) {
        laravel::abort!(404);
    }

    let file = images::file(asset, &variant).await?.or_abort(404)?;

    // The address changes whenever the variant would, so browsers may keep it for good.
    Ok(file.into_response().with_headers([
        ("content-type", variant.format.mime()),
        ("cache-control", "public, max-age=31536000, immutable"),
    ]))
}
