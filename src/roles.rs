//! What users may do in the admin. Each role is defined in `content/roles/{handle}.yaml`, except
//! for the administrator, who is built in and may do everything.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::{Collection, Label};
use crate::content_files;
use crate::models::User;

/// The handle of the built-in role that may do everything. It has no file and can't be changed,
/// so a site always has a role that reaches every part of the admin.
pub const ADMIN: &str = "admin";

/// Working on the entries of every collection. `entries:{handle}` covers one collection.
pub const ENTRIES: &str = "entries";

/// Seeing the entries of every collection without changing them. `entries.view:{handle}` covers
/// one collection.
pub const VIEW_ENTRIES: &str = "entries.view";

/// Signing in as another user, to see the admin the way they do.
pub const IMPERSONATE: &str = "users.impersonate";

/// Everything a role can be allowed besides the entries of single collections, in the order the
/// admin lists it.
pub const PERMISSIONS: [&str; 23] = [
    ENTRIES,
    VIEW_ENTRIES,
    "navigation.view",
    "globals.view",
    "taxonomies.view",
    "assets.view",
    "forms.view",
    "redirects.view",
    "navigation.edit",
    "globals.edit",
    "taxonomies.edit",
    "assets.edit",
    "forms.submissions",
    "redirects.edit",
    "collections.manage",
    "navigation.manage",
    "globals.manage",
    "taxonomies.manage",
    "assets.manage",
    "forms.manage",
    "settings",
    "users",
    IMPERSONATE,
];

/// A named set of permissions that users are given.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    /// The file's name without `.yaml`, which each user of the role stores.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
    /// The handles of the websites the role works on. A role without any works on all of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub websites: Vec<String>,
}

impl Role {
    /// The built-in role that may do everything.
    pub fn admin() -> Self {
        let title = [("en", "Administrator"), ("de", "Administrator")];

        Self {
            handle: ADMIN.to_owned(),
            title: Label::Translated(BTreeMap::from(
                title.map(|(locale, text)| (locale.to_owned(), text.to_owned())),
            )),
            permissions: Vec::new(),
            websites: Vec::new(),
        }
    }

    /// Every role: the administrator first, then the others ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let handles = content_files::names(FOLDER).await?;

        let mut roles = vec![Self::admin()];

        for handle in handles {
            roles.extend(Self::find(&handle).await?.filter(|role| !role.is_admin()));
        }

        Ok(roles)
    }

    /// Whether a name can be the handle of a role with a file. `admin` is taken by the built-in role.
    pub fn is_handle(handle: &str) -> bool {
        handle != ADMIN
            && handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    /// Whether a role can be allowed this: one of [`PERMISSIONS`], or the entries of one collection.
    pub fn is_permission(permission: &str) -> bool {
        PERMISSIONS.contains(&permission)
            || ["entries:", "entries.view:"]
                .iter()
                .filter_map(|prefix| permission.strip_prefix(prefix))
                .any(Collection::is_handle)
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        if handle == ADMIN {
            return Ok(Some(Self::admin()));
        }

        // Handles come from URLs, so anything that could leave the roles folder is no role.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = format!("{FOLDER}/{handle}.yaml");

        let Some(yaml) = content_files::read(&path).await? else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{path}` isn\'t a valid role: {problem}")))
    }

    /// The role a user has. A user whose role was deleted may do nothing until they're given another.
    pub async fn of(user: &User) -> laravel::Result<Self> {
        Ok(Self::find(&user.role).await?.unwrap_or_else(|| Self {
            handle: user.role.clone(),
            title: Label::Plain(user.role.clone()),
            permissions: Vec::new(),
            websites: Vec::new(),
        }))
    }

    pub fn is_admin(&self) -> bool {
        self.handle == ADMIN
    }

    /// Whether the role includes a permission. The entries of one collection are also covered by
    /// the permission for every collection's entries, and seeing something by working on it.
    pub fn allows(&self, permission: &str) -> bool {
        self.is_admin()
            || self.has(permission)
            || (permission.starts_with("entries:") && self.has(ENTRIES))
            || (permission.starts_with("entries.view:") && self.has(VIEW_ENTRIES))
            || changing(permission).is_some_and(|changing| self.allows(&changing))
    }

    fn has(&self, permission: &str) -> bool {
        self.permissions.iter().any(|allowed| allowed == permission)
    }

    /// Whether the role may change anything at all, rather than only look.
    pub fn changes_something(&self) -> bool {
        self.is_admin() || self.permissions.iter().any(|allowed| changing(allowed).is_none())
    }

    /// Whether the role may do everything another role may, so that signing in as one of the
    /// other role's users gives nothing the role doesn't have already.
    pub fn covers(&self, other: &Self) -> bool {
        self.allows(IMPERSONATE)
            && (self.is_admin()
                || (!other.is_admin()
                    && other.permissions.iter().all(|permission| self.allows(permission))
                    && self.works_on_all_of(other)))
    }

    /// Whether the role works on a website: every role does, unless it's limited to some.
    pub fn works_on(&self, website: &str) -> bool {
        self.is_admin() || self.websites.is_empty() || self.websites.iter().any(|allowed| allowed == website)
    }

    /// Whether the role works on every website another role works on.
    fn works_on_all_of(&self, other: &Self) -> bool {
        self.websites.is_empty()
            || (!other.websites.is_empty() && other.websites.iter().all(|website| self.works_on(website)))
    }

    /// Whether the role may work on the entries of a collection.
    pub fn edits_entries_of(&self, collection: &str) -> bool {
        self.allows(&format!("entries:{collection}"))
    }

    /// Whether the role may see the entries of a collection.
    pub fn views_entries_of(&self, collection: &str) -> bool {
        self.allows(&format!("entries.view:{collection}"))
    }

    /// Writes the role to its YAML file, creating the roles folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;

        content_files::write(&format!("{FOLDER}/{}.yaml", self.handle), &yaml).await?;

        Ok(())
    }

    pub async fn delete(self) -> laravel::Result<()> {
        content_files::remove(&format!("{FOLDER}/{}.yaml", self.handle)).await?;

        Ok(())
    }

    /// Reads a role from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut role: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        role.handle = handle.to_owned();
        role.check()?;

        Ok(role)
    }

    fn check(&self) -> Result<(), String> {
        if !Self::is_handle(&self.handle) {
            return Err(format!("`{}` can't be a role's handle", self.handle));
        }

        match self
            .permissions
            .iter()
            .find(|permission| !Self::is_permission(permission))
        {
            Some(unknown) => Err(format!("`{unknown}` is no permission")),
            None => Ok(()),
        }
    }
}

/// The permission to change what a permission lets a role see, which includes seeing it.
fn changing(view: &str) -> Option<String> {
    if view == "forms.view" {
        return Some("forms.submissions".to_owned());
    }

    if view == VIEW_ENTRIES {
        return Some(ENTRIES.to_owned());
    }

    if let Some(collection) = view.strip_prefix("entries.view:") {
        return Some(format!("entries:{collection}"));
    }

    view.strip_suffix(".view").map(|area| format!("{area}.edit"))
}

/// The folder of the content folder these files are kept in.
const FOLDER: &str = "roles";
