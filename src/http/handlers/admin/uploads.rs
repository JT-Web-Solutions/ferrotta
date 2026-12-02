use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage;
use serde::Serialize;

use crate::content::UPLOADS;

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

/// Stores an image for an entry's image field.
pub async fn store(Valid(form): Valid<StoreUpload>) -> laravel::Result<Json<Upload>> {
    let path = form.image.store(UPLOADS).disk("public").await?;
    let url = storage::disk("public")?.url(&path).await?;

    Ok(Json(Upload { path, url }))
}
