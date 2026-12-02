use laravel::prelude::*;
use laravel::validation::InvalidInput;

use super::assets::list_url;
use crate::assets::{self, Container};
use crate::models::{Asset, AssetFolder};

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveFolder {
    /// Only read while creating: the container the folder belongs to.
    container: Option<String>,
    /// Only read while creating: the path of the folder the new one goes into.
    parent: Option<String>,
    name: Option<String>,
}

pub async fn store(form: Valid<SaveFolder>) -> laravel::Result<Redirect> {
    let handle = form.container.as_deref().unwrap_or_default();
    let container = Container::find(handle).await?.or_abort(404)?;
    let parent = form.parent.as_deref().map(str::trim).unwrap_or_default();

    if !parent.is_empty() && !exists(&container.handle, parent).await? {
        laravel::abort!(404);
    }

    let path = checked(&container.handle, parent, &form.name).await?;

    AssetFolder::create().container(&container.handle).path(&path).await?;

    Ok(Redirect::back().with("status", "assets.folders.created"))
}

/// Renames a folder. What's inside it comes along.
pub async fn update(Params(folder): Params<i64>, form: Valid<SaveFolder>) -> laravel::Result<Redirect> {
    let folder = AssetFolder::find(folder).await?.or_abort(404)?;
    let unchanged = form.name.as_deref().map(str::trim) == Some(folder.name());

    if unchanged {
        return Ok(Redirect::to(list_url(&folder.container, &folder.path)));
    }

    let path = checked(&folder.container, folder.parent(), &form.name).await?;
    let below = format!("{}/", folder.path);

    let inside = AssetFolder::query()
        .filter(AssetFolder::container.eq(&folder.container))
        .filter(AssetFolder::path.eq(&folder.path) | AssetFolder::path.starts_with(&below))
        .get()
        .await?;

    for mut other in inside {
        let moved = format!("{path}{}", &other.path[folder.path.len()..]);

        other.update().path(&moved).await?;
    }

    let assets = Asset::query()
        .filter(Asset::container.eq(&folder.container))
        .filter(Asset::folder.eq(&folder.path) | Asset::folder.starts_with(&below))
        .get()
        .await?;

    for mut asset in assets {
        let moved = format!("{path}{}", &asset.folder[folder.path.len()..]);

        asset.update().folder(&moved).await?;
    }

    Ok(Redirect::to(list_url(&folder.container, &path)).with("status", "assets.folders.updated"))
}

/// Deletes a folder that has nothing in it.
pub async fn destroy(Params(folder): Params<i64>) -> laravel::Result<Redirect> {
    let folder = AssetFolder::find(folder).await?.or_abort(404)?;
    let below = format!("{}/", folder.path);

    let holds_folders = AssetFolder::query()
        .filter(AssetFolder::container.eq(&folder.container))
        .filter(AssetFolder::path.starts_with(&below))
        .exists()
        .await?;
    let holds_assets = Asset::query()
        .filter(Asset::container.eq(&folder.container))
        .filter(Asset::folder.eq(&folder.path))
        .exists()
        .await?;

    if holds_folders || holds_assets {
        return Ok(Redirect::back().with("status", "assets.folders.not_empty"));
    }

    let back = list_url(&folder.container, folder.parent());

    folder.delete().await?;

    Ok(Redirect::to(back).with("status", "assets.folders.deleted"))
}

/// The path a folder gets from its name, or what's wrong with the name.
async fn checked(container: &str, parent: &str, name: &Option<String>) -> laravel::Result<String> {
    let name = name.as_deref().map(str::trim).unwrap_or_default();
    let path = if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    };
    let mut errors = InvalidInput::new();

    if name.is_empty() {
        errors.add("name", "validation.required");
    } else if !assets::is_name(name) {
        errors.add("name", "validation.folder_name");
    } else if exists(container, &path).await? {
        errors.add("name", "validation.folder_taken");
    }

    if errors.is_empty() {
        Ok(path)
    } else {
        Err(errors.into())
    }
}

async fn exists(container: &str, path: &str) -> laravel::Result<bool> {
    AssetFolder::query()
        .filter(AssetFolder::container.eq(container))
        .filter(AssetFolder::path.eq(path))
        .exists()
        .await
}
