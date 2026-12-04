use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use super::assets::list_url;
use crate::assets::{Container, MAIN, PRIVATE_DISK};
use crate::content::Label;
use crate::locale;
use crate::models::{Asset, AssetFolder};

/// One text per locale. A text left empty arrives as nothing.
type Texts = BTreeMap<String, Option<String>>;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveContainer {
    /// Only read while creating; a container keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    disk: Option<String>,
    path: Option<String>,
    /// Only read while creating: whether the files are kept away from visitors.
    private: Option<bool>,
}

pub async fn create() -> Page {
    inertia::render("Admin/AssetContainers/Create", props! { disks => Container::disks() })
}

pub async fn store(form: Valid<SaveContainer>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Container::is_handle(&handle) {
        errors.add("handle", "validation.navigation_handle");
    } else if Container::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.container_taken");
    }

    let container = build(handle, &form, form.private.unwrap_or(false), errors).await?;

    container.save().await?;

    Ok(Redirect::to(list_url(&container.handle, "")).with("status", "assets.containers.created"))
}

pub async fn edit(Params(container): Params<String>) -> laravel::Result<Page> {
    let container = Container::find(&container).await?.or_abort(404)?;
    let assets = Asset::query()
        .filter(Asset::container.eq(&container.handle))
        .count()
        .await?;

    Ok(inertia::render(
        "Admin/AssetContainers/Edit",
        props! {
            disks => Container::disks(),
            container => json!({
                "handle": container.handle,
                "title": container.title.texts(),
                "disk": container.disk,
                "path": container.path,
                "private": container.private,
                "assets": assets,
                // The main container always exists, so it can be changed but not deleted.
                "main": container.handle == MAIN,
            }),
        },
    ))
}

pub async fn update(Params(container): Params<String>, form: Valid<SaveContainer>) -> laravel::Result<Redirect> {
    let container = Container::find(&container).await?.or_abort(404)?;
    let mut errors = InvalidInput::new();
    let holds_assets = Asset::query()
        .filter(Asset::container.eq(&container.handle))
        .exists()
        .await?;
    let wanted = |text: &Option<String>| text.as_deref().map(str::trim).unwrap_or_default().to_owned();

    // The files stay where they are, so a container that holds some can't move elsewhere.
    if holds_assets && (wanted(&form.disk) != container.disk || wanted(&form.path) != container.path) {
        errors.add("disk", "validation.container_in_use");
    }

    build(container.handle, &form, container.private, errors)
        .await?
        .save()
        .await?;

    Ok(Redirect::back().with("status", "assets.containers.updated"))
}

/// Deletes a container that holds no assets.
pub async fn destroy(Params(container): Params<String>) -> laravel::Result<Redirect> {
    let container = Container::find(&container).await?.or_abort(404)?;

    if container.handle == MAIN {
        laravel::abort!(404);
    }

    if Asset::query()
        .filter(Asset::container.eq(&container.handle))
        .exists()
        .await?
    {
        return Ok(Redirect::back().with("status", "assets.containers.not_empty"));
    }

    AssetFolder::query()
        .filter(AssetFolder::container.eq(&container.handle))
        .delete()
        .await?;

    container.delete().await?;

    Ok(Redirect::to("/admin/assets").with("status", "assets.containers.deleted"))
}

/// Builds the container a form describes, or reports what's wrong with it under the form's own field names.
async fn build(
    handle: String,
    form: &SaveContainer,
    private: bool,
    mut errors: InvalidInput,
) -> laravel::Result<Container> {
    let title = form.title.as_ref().and_then(Label::from_texts);
    // A private container lives on the server's own disk, whatever the form names.
    let disk = match private {
        true => PRIVATE_DISK,
        false => form.disk.as_deref().map(str::trim).unwrap_or_default(),
    };
    let path = form
        .path
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .trim_matches('/');

    if form
        .title
        .as_ref()
        .and_then(|title| title.get(locale::DEFAULT)?.as_deref())
        .is_none_or(|text| text.trim().is_empty())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    if disk.is_empty() {
        errors.add("disk", "validation.required");
    } else if !private && !Container::disks().iter().any(|known| known == disk) {
        errors.add("disk", "validation.container_disk");
    }

    if path.is_empty() {
        errors.add("path", "validation.required");
    } else if path.len() > 255 || !Container::is_path(path) || (private && !Container::is_free_privately(path)) {
        errors.add("path", "validation.container_path");
    } else if Container::all()
        .await?
        .iter()
        .any(|other| other.handle != handle && other.disk == disk && overlap(&other.path, path))
    {
        errors.add("path", "validation.container_path_taken");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Container {
        handle,
        title: title.unwrap_or_else(|| Label::Plain(String::new())),
        disk: disk.to_owned(),
        path: path.to_owned(),
        private,
    })
}

/// Whether one folder is the other or lies inside it, so that two containers would share files.
fn overlap(one: &str, other: &str) -> bool {
    let inside = |inner: &str, outer: &str| inner == outer || inner.starts_with(&format!("{outer}/"));

    inside(one, other) || inside(other, one)
}
