//! What the admin's settings page changes, kept in `content/settings.yaml`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::content;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub cache: PageCache,
}

/// Whether and how long the site keeps the pages it has drawn.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct PageCache {
    pub enabled: bool,
    /// How many minutes a page is kept before it's drawn again.
    pub minutes: u32,
}

impl PageCache {
    /// A week, which is long enough that only clearing the cache matters in practice.
    pub const MAX_MINUTES: u32 = 7 * 24 * 60;
}

impl Default for PageCache {
    fn default() -> Self {
        Self {
            enabled: false,
            minutes: 60,
        }
    }
}

impl Settings {
    /// The settings as they were last saved. A site that never saved any has the defaults.
    pub async fn load() -> laravel::Result<Self> {
        let path = path();

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(Self::default());
        };

        serde_norway::from_str(&yaml)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't valid: {problem}", path.display())))
    }

    pub async fn save(&self) -> laravel::Result<()> {
        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let path = path();
        // Writing next to the file and renaming keeps a half-written file from ever being read.
        let draft = path.with_extension("yaml.tmp");

        if let Some(folder) = path.parent() {
            tokio::fs::create_dir_all(folder).await?;
        }

        tokio::fs::write(&draft, yaml).await?;
        tokio::fs::rename(&draft, &path).await?;

        Ok(())
    }
}

fn path() -> PathBuf {
    content::folder("settings.yaml")
}
