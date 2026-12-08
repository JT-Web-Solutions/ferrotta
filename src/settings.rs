//! What the admin's settings page changes, kept in `content/settings.yaml`.

use laravel::storage;
use serde::{Deserialize, Serialize};

use crate::content_files;
use crate::locale;
use crate::websites::Website;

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
    /// The language the installation was set up in. The admin is shown in it until someone
    /// chooses their own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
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
    /// Whether warming the cache also makes the smaller copies of pictures the pages offer.
    pub pictures: bool,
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
            pictures: false,
        }
    }
}

impl Settings {
    /// The settings as they were last saved. A site that never saved any has the defaults.
    pub async fn load() -> laravel::Result<Self> {
        let Some(yaml) = content_files::read(FILE).await? else {
            return Ok(Self::default());
        };

        serde_norway::from_str(&yaml).map_err(|problem| laravel::Error::msg(format!("`{FILE}` isn't valid: {problem}")))
    }

    pub async fn save(&self) -> laravel::Result<()> {
        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        content_files::write(FILE, &yaml).await?;

        Ok(())
    }
}

impl Settings {
    /// The installation's language, for what can't wait for the settings to be read.
    pub fn language_now() -> Option<&'static str> {
        let yaml = content_files::read_now(FILE)?;
        let settings: Self = serde_norway::from_str(&yaml).ok()?;

        locale::supported(settings.language.as_deref()?)
    }

    /// Makes a language the installation's own: the admin's, and the default website's.
    pub async fn use_language(language: &str) -> laravel::Result<()> {
        let mut settings = Self::load().await?;
        // English needs no line of its own, so an installation in English keeps its file as it is.
        let chosen = locale::supported(language)
            .filter(|language| *language != locale::DEFAULT)
            .map(str::to_owned);

        if settings.language != chosen {
            settings.language = chosen;
            settings.save().await?;
        }

        let mut websites = Website::all().await?;

        if let Some(default) = websites.first_mut()
            && default.lang != language
        {
            default.lang = language.to_owned();
            Website::save_all(&websites).await?;
        }

        Ok(())
    }

    /// The address of the logo, for the sign-in page and the admin's sidebar.
    pub async fn logo_url(&self) -> laravel::Result<Option<String>> {
        match &self.logo {
            Some(path) => Ok(Some(storage::disk(LOGO_DISK)?.url(path).await?)),
            None => Ok(None),
        }
    }
}

/// The file of the content folder these are kept in.
const FILE: &str = "settings.yaml";
