use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::assets::folder_exists;
use crate::assets::Container;
use crate::models::Asset;

/// How many files one request may change. A page of the list holds far fewer.
const AT_ONCE: usize = 200;

#[laravel::input]
#[validate(authenticated)]
pub struct SelectedAssets {
    ids: Option<Vec<i64>>,
    /// While updating: the folder of the files' container they move to. Empty for its root.
    folder: Option<String>,
}

impl SelectedAssets {
    async fn chosen(&self) -> laravel::Result<Vec<Asset>> {
        let ids: Vec<i64> = self.ids.iter().flatten().copied().take(AT_ONCE).collect();

        Asset::query().filter(Asset::id.is_in(ids)).get().await
    }
}

/// Moves the chosen files to another folder of their container.
pub async fn update(form: Valid<SelectedAssets>) -> laravel::Result<Redirect> {
    let folder = form.folder.as_deref().map(str::trim).unwrap_or_default();
    let assets = form.chosen().await?;

    for asset in &assets {
        if !folder.is_empty() && !folder_exists(&asset.container, folder).await? {
            let mut errors = InvalidInput::new();
            errors.add("folder", "validation.folder_missing");

            return Err(errors.into());
        }
    }

    for mut asset in assets {
        asset.update().folder(folder).await?;
    }

    Ok(Redirect::back().with("status", "assets.selection.moved"))
}

/// Deletes the chosen files.
pub async fn destroy(form: Valid<SelectedAssets>) -> laravel::Result<Redirect> {
    let containers = Container::all().await?;

    for asset in form.chosen().await? {
        asset.remove(&containers).await?;
    }

    Ok(Redirect::back().with("status", "assets.selection.deleted"))
}
