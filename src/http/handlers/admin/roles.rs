use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use crate::content::{Collection, Label};
use crate::locale;
use crate::models::User;
use crate::roles::{PERMISSIONS, Role};
use crate::websites::Website;

/// One text per locale. A text left empty arrives as nothing.
type Texts = BTreeMap<String, Option<String>>;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveRole {
    /// Only read while creating; a role keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    permissions: Option<Vec<String>>,
    /// The websites the role works on. None of them means all of them.
    websites: Option<Vec<String>>,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let mut roles = Vec::new();

    for role in Role::all().await? {
        roles.push(json!({
            "title": role.title.in_locale(locale),
            "users": User::query().filter(User::role.eq(&role.handle)).count().await?,
            // The administrator is built in and can't be changed.
            "fixed": role.is_admin(),
            "handle": role.handle,
        }));
    }

    Ok(inertia::render("Admin/Roles/Index", props! { roles => roles }))
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Roles/Create",
        props! {
            permissions => PERMISSIONS,
            collections => collections(&request).await?,
            every_website => every_website().await?,
        },
    ))
}

pub async fn store(form: Valid<SaveRole>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Role::is_handle(&handle) {
        errors.add("handle", "validation.role_handle");
    } else if Role::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.role_taken");
    }

    let role = build(handle, &form, errors).await?;

    role.save().await?;

    Ok(redirect!(index).with("status", "roles.created"))
}

pub async fn edit(Params(role): Params<String>, request: Request) -> laravel::Result<Page> {
    let role = find(&role).await?;

    Ok(inertia::render(
        "Admin/Roles/Edit",
        props! {
            role => json!({
                "handle": role.handle,
                "title": role.title.texts(),
                "permissions": role.permissions,
                "websites": role.websites,
                "users": User::query().filter(User::role.eq(&role.handle)).count().await?,
            }),
            permissions => PERMISSIONS,
            collections => collections(&request).await?,
            every_website => every_website().await?,
        },
    ))
}

/// The websites a role can be limited to, whichever of them the person editing the role works on.
async fn every_website() -> laravel::Result<Vec<Value>> {
    Ok(Website::all()
        .await?
        .into_iter()
        .map(|website| json!({ "handle": website.handle, "name": website.name }))
        .collect())
}

pub async fn update(Params(role): Params<String>, form: Valid<SaveRole>) -> laravel::Result<Redirect> {
    let role = find(&role).await?;
    let role = build(role.handle, &form, InvalidInput::new()).await?;

    role.save().await?;

    Ok(redirect!(index).with("status", "roles.updated"))
}

/// Deletes a role nobody has. With users left, they'd be shut out of everything at once.
pub async fn destroy(Params(role): Params<String>) -> laravel::Result<Redirect> {
    let role = find(&role).await?;

    if User::query().filter(User::role.eq(&role.handle)).exists().await? {
        let mut invalid = InvalidInput::new();
        invalid.add("role", "roles.in_use");

        return Err(invalid.into());
    }

    role.delete().await?;

    Ok(redirect!(index).with("status", "roles.deleted"))
}

/// A role that has a file. The administrator has none, so it can't be opened, changed, or deleted.
async fn find(handle: &str) -> laravel::Result<Role> {
    Role::find(handle).await?.filter(|role| !role.is_admin()).or_abort(404)
}

/// The collections whose entries a role can be allowed one by one.
async fn collections(request: &Request) -> laravel::Result<Vec<Value>> {
    let locale = locale::resolve(request);

    Ok(Collection::all()
        .await?
        .into_iter()
        .map(|collection| json!({ "handle": collection.handle, "title": collection.title.in_locale(locale) }))
        .collect())
}

async fn build(handle: String, form: &SaveRole, mut errors: InvalidInput) -> laravel::Result<Role> {
    let title = form.title.as_ref().and_then(Label::from_texts);

    if form
        .title
        .as_ref()
        .and_then(|title| title.get(locale::DEFAULT)?.as_deref())
        .is_none_or(|text| text.trim().is_empty())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let mut permissions: Vec<String> = Vec::new();

    for permission in form.permissions.iter().flatten() {
        if !Role::is_permission(permission) {
            errors.add("permissions", "validation.invalid");
        } else if !permissions.contains(permission) {
            permissions.push(permission.clone());
        }
    }

    // The entries of every collection include those of each single one.
    if permissions.iter().any(|permission| permission == crate::roles::ENTRIES) {
        permissions.retain(|permission| !permission.starts_with("entries:"));
    }

    if permissions
        .iter()
        .any(|permission| permission == crate::roles::VIEW_ENTRIES)
    {
        permissions.retain(|permission| !permission.starts_with("entries.view:"));
    }

    let known = Website::all().await?;
    let mut websites: Vec<String> = Vec::new();

    for website in form.websites.iter().flatten() {
        if !known.iter().any(|known| &known.handle == website) {
            errors.add("websites", "validation.invalid");
        } else if !websites.contains(website) {
            websites.push(website.clone());
        }
    }

    let Some(title) = title.filter(|_| errors.is_empty()) else {
        return Err(errors.into());
    };

    Ok(Role {
        handle,
        title,
        permissions,
        websites,
    })
}
