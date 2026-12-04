//! The places assets are kept in, each defined in `content/assets/{handle}.yaml`.

use std::path::PathBuf;

use laravel::config::filesystems::DiskConfig;
use serde::{Deserialize, Serialize};

use crate::content::{self, Label};

/// The container every installation has, whether or not a file describes it.
pub const MAIN: &str = "main";

/// The disk private containers live on: the server's own, which no address leads to.
pub const PRIVATE_DISK: &str = "local";

/// The folders on [`PRIVATE_DISK`] that are taken by something else.
const TAKEN: [&str; 2] = ["asset-variants", "form-uploads"];

/// How long a link to a private file works that was made to be passed on, in days.
pub const SHARED_FOR_DAYS: i64 = 7;

/// A place assets are kept in: a folder on one of the application's disks.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Container {
    /// The file's name without `.yaml`, which also names the container in the database.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The name of the disk the files live on, such as `public` or `s3`.
    pub disk: String,
    /// The folder on the disk that holds the container's files.
    pub path: String,
    /// Whether the files are kept away from visitors: they have no address on the site, and
    /// only people who are signed in, or who were given a link that runs out, can load them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
}

impl Container {
    /// Every container, the main one first and the others by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        if let Ok(mut files) = tokio::fs::read_dir(directory()).await {
            while let Some(file) = files.next_entry().await? {
                let path = file.path();

                if path.extension().is_some_and(|extension| extension == "yaml")
                    && let Some(handle) = path.file_stem().and_then(|stem| stem.to_str())
                    && handle != MAIN
                {
                    handles.push(handle.to_owned());
                }
            }
        }

        handles.sort();
        handles.insert(0, MAIN.to_owned());

        let mut containers = Vec::with_capacity(handles.len());

        for handle in handles {
            containers.extend(Self::find(&handle).await?);
        }

        Ok(containers)
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the assets folder is no container.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok((handle == MAIN).then(Self::main));
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid container: {problem}", path.display())))
    }

    /// The container an installation starts with: the uploads folder of the public disk.
    fn main() -> Self {
        Self {
            handle: MAIN.to_owned(),
            title: Label::Plain("Assets".to_owned()),
            disk: "public".to_owned(),
            path: content::UPLOADS.to_owned(),
            private: false,
        }
    }

    /// Whether a folder of the private disk is free for a container.
    pub fn is_free_privately(path: &str) -> bool {
        !TAKEN
            .iter()
            .any(|taken| path == *taken || path.starts_with(&format!("{taken}/")))
    }

    /// Whether a name can be a container's handle.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    /// Whether a folder on a disk can hold a container: plain names, none of which climbs out.
    pub fn is_path(path: &str) -> bool {
        path.split('/').all(is_name)
    }

    /// The disks a container can live on: those whose files visitors can load.
    pub fn disks() -> Vec<String> {
        laravel::config()
            .filesystems
            .disks
            .iter()
            .filter(|(_, disk)| match disk {
                DiskConfig::Local(disk) => disk.public && disk.mount.is_some(),
                DiskConfig::S3(disk) => !disk.bucket.is_empty(),
                DiskConfig::LaravelCloud(_) | DiskConfig::ReadThrough(_) => true,
            })
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Writes the container to its YAML file, creating the assets folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let directory = directory();
        let path = directory.join(format!("{}.yaml", self.handle));
        // Writing next to the file and renaming keeps a half-written file from ever being read.
        let draft = directory.join(format!(".{}.yaml.tmp", self.handle));

        tokio::fs::create_dir_all(&directory).await?;
        tokio::fs::write(&draft, yaml).await?;
        tokio::fs::rename(&draft, &path).await?;

        Ok(())
    }

    /// Removes the container's file. The main container goes back to how it started.
    pub async fn delete(self) -> laravel::Result<()> {
        tokio::fs::remove_file(directory().join(format!("{}.yaml", self.handle))).await?;

        Ok(())
    }

    /// Reads a container from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut container: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        container.handle = handle.to_owned();
        container.check()?;

        Ok(container)
    }

    fn check(&self) -> Result<(), String> {
        if self.disk.is_empty() {
            return Err("a container needs a `disk`".to_owned());
        }

        if !Self::is_path(&self.path) {
            return Err(format!("`{}` is no folder a container can live in", self.path));
        }

        Ok(())
    }
}

/// Whether text can name a folder or a part of a path: no separators, and nothing that climbs up.
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.chars().count() <= 100
        && !name.chars().any(|c| c == '/' || c == '\\' || c.is_control())
        && name.trim() == name
}

fn directory() -> PathBuf {
    content::folder("assets")
}

/// The address anyone can load a private file at until the link runs out.
pub fn shared_url(asset: i64) -> laravel::Result<String> {
    let expires = laravel::now().timestamp().as_second() + SHARED_FOR_DAYS * 24 * 60 * 60;
    let signature = crate::images::sign(&format!("shared/{asset}/{expires}"))?;
    let address = laravel::config().app.url.trim_end_matches('/').to_owned();

    Ok(format!("{address}/files/{asset}/{expires}/{signature}"))
}

/// Whether a link to a private file was made by [`shared_url`] and still works.
pub fn is_shared(asset: i64, expires: i64, signature: &str) -> bool {
    expires > laravel::now().timestamp().as_second()
        && crate::images::carries(&format!("shared/{asset}/{expires}"), signature)
}
