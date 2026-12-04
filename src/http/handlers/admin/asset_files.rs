use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::validation::InvalidInput;

use crate::assets::Container;
use crate::config::services::Assets;
use crate::models::{Accepted, Asset};

#[laravel::input]
#[validate(authenticated)]
pub struct ReplaceFile {
    #[validate(required.message("validation.required"))]
    file: UploadedFile,
}

/// Shows a file to someone who is signed in. That's the only way to a file of a private container.
pub async fn show(Params(asset): Params<i64>) -> laravel::Result<FileResponse> {
    let asset = Asset::find(asset).await?.or_abort(404)?;
    let container = Container::find(&asset.container).await?.or_abort(404)?;

    Ok(storage::disk(&container.disk)?
        .response(&asset.path)?
        .name(&asset.name)
        .content_type(&asset.mime))
}

/// Puts another file of the same type in an asset's place, which keeps its address.
pub async fn update(Params(asset): Params<i64>, form: Valid<ReplaceFile>) -> laravel::Result<Redirect> {
    let mut asset = Asset::find(asset).await?.or_abort(404)?;
    let container = Container::find(&asset.container).await?.or_abort(404)?;
    let limit = laravel::config().section::<Assets>().max_upload_mb;
    let mut errors = InvalidInput::new();

    if form.file.size() > limit * 1024 * 1024 {
        errors.add("file", "validation.asset_too_large");

        return Err(errors.into());
    }

    // The address ends in the type's extension, so only a file of the same type can take the place.
    let Some(accepted) = Accepted::of(&form.file)
        .await?
        .filter(|accepted| accepted.mime() == asset.mime)
    else {
        errors.add("file", "validation.asset_other_type");

        return Err(errors.into());
    };

    asset.replace(&container, &form.file, accepted).await?;

    Ok(Redirect::back().with("status", "assets.replaced"))
}
