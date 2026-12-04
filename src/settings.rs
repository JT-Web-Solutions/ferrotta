//! What the admin's settings page changes, kept in `content/settings.yaml`.

use std::path::PathBuf;

use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::content;

/// The sign-in page shows the logo to people who aren't signed in, so it has to be public.
pub const LOGO_DISK: &str = "public";

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub cache: PageCache,
    #[serde(skip_serializing_if = "is_default")]
    pub api: Api,
    /// Where the uploaded logo is kept on the public disk. Without one, the admin shows its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
}

/// Who may read the site's content through the API.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Api {
    /// Whether everyone may read what's published, without a token.
    pub public: bool,
    /// Where an entry's preview opens when the site is built elsewhere. `{collection}`, `{id}`,
    /// `{slug}`, `{site}`, and `{token}` stand for the entry and what lets it be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_url: Option<String>,
}

fn is_default(api: &Api) -> bool {
    *api == Api::default()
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

impl Settings {
    /// The address of the logo, for the sign-in page and the admin's sidebar.
    pub async fn logo_url(&self) -> laravel::Result<Option<String>> {
        match &self.logo {
            Some(path) => Ok(Some(storage::disk(LOGO_DISK)?.url(path).await?)),
            None => Ok(None),
        }
    }
}

fn path() -> PathBuf {
    content::folder("settings.yaml")
}
