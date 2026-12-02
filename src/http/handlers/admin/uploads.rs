use laravel::http::UploadedFile;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::Asset;

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUpload {
    #[validate(
        required.message("validation.required"),
        image.message("validation.image"),
        max_kilobytes(8192).message("validation.image_too_large")
    )]
    image: UploadedFile,
}

#[derive(Serialize)]
pub struct Upload {
    /// What an entry stores: the file's place on the public disk.
    path: String,
    url: String,
}

/// Stores an image for an entry's image field. It joins the other assets.
pub async fn store(Valid(form): Valid<StoreUpload>) -> laravel::Result<Json<Upload>> {
    let asset = Asset::keep(&form.image).await?;
    let url = asset.url().await?;

    Ok(Json(Upload { path: asset.path, url }))
}
