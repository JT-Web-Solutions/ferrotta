//! The websites an installation serves from the same collections and templates, such as one per
//! language. They're kept in `content/websites.yaml`; the first one is the default website,
//! which every installation has and which answers whatever no other website does.

use std::path::PathBuf;

use laravel::auth::Auth;
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::config::services::Site;
use crate::content;
use crate::locale;
use crate::models::User;
use crate::roles::Role;

/// The handle of the website every installation has. Entries made before there were websites
/// belong to it.
pub const DEFAULT: &str = "default";

/// Where the admin remembers which website someone is working on.
pub const SESSION_KEY: &str = "website";

/// Paths the application answers itself, which no website can live under.
const RESERVED: [&str; 5] = ["admin", "img", "storage", "build", "locale"];

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Website {
    /// What entries store to say which website they belong to.
    pub handle: String,
    pub name: String,
    /// The language of the website's pages as a language tag, such as `de` or `en-GB`.
    pub lang: String,
    /// Where the website lives: a path such as `/en`, or a whole address such as
    /// `https://example.fr` for a domain of its own. The default website has `/`.
    #[serde(default = "root", skip_serializing_if = "is_root")]
    pub url: String,
}

fn root() -> String {
    "/".to_owned()
}

fn is_root(url: &String) -> bool {
    url == "/"
}

impl Website {
    /// The website of an installation that never set one up.
    fn standard() -> Self {
        let config = laravel::config();

        Self {
            handle: DEFAULT.to_owned(),
            name: config.app.name.clone(),
            lang: config.section::<Site>().locale.clone(),
            url: root(),
        }
    }

    /// Every website, the default one first.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let path = path();

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(vec![Self::standard()]);
        };

        Self::parse(&yaml)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't valid: {problem}", path.display())))
    }

    /// Reads the websites from the contents of their YAML file, or says what's wrong with it.
    pub fn parse(yaml: &str) -> Result<Vec<Self>, String> {
        let mut websites: Vec<Self> = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        match websites.iter().position(Self::is_default) {
            Some(position) => websites.swap(0, position),
            None => websites.insert(0, Self::standard()),
        }

        websites[0].url = root();

        for (position, website) in websites.iter().enumerate() {
            website.check()?;

            if websites[..position].iter().any(|other| other.handle == website.handle) {
                return Err(format!("`{}` is the handle of two websites", website.handle));
            }

            if websites[..position].iter().any(|other| other.url == website.url) {
                return Err(format!("`{}` is the address of two websites", website.url));
            }
        }

        Ok(websites)
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        Ok(Self::all().await?.into_iter().find(|website| website.handle == handle))
    }

    /// Writes the websites to their YAML file. The first one has to be the default website.
    pub async fn save_all(websites: &[Self]) -> laravel::Result<()> {
        let yaml = serde_norway::to_string(websites).map_err(|error| laravel::Error::msg(error.to_string()))?;

        Self::parse(&yaml).map_err(laravel::Error::msg)?;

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

    /// The website an address belongs to, and the path inside that website.
    ///
    /// A website with a domain of its own answers that domain only. Among the others the longest
    /// path wins, so `/en/about` belongs to `/en` rather than to the default website.
    pub fn answering<'a>(websites: &'a [Self], host: Option<&str>, path: &str) -> (&'a Self, String) {
        let host = host.map(|host| host.split(':').next().unwrap_or(host).to_ascii_lowercase());

        websites
            .iter()
            .filter(|website| !website.is_default())
            .filter(|website| website.host().is_none_or(|own| Some(own) == host.as_deref()))
            .filter_map(|website| Some((website, website.inside(path)?)))
            // A domain of its own counts for more than any path.
            .max_by_key(|(website, _)| (website.host().is_some(), website.prefix().len()))
            .unwrap_or_else(|| (&websites[0], path.to_owned()))
    }

    /// The websites that are reached under a host: those with that domain, and those without one.
    pub fn on_host<'a>(websites: &'a [Self], host: Option<&str>) -> Vec<&'a Self> {
        let host = host.map(|host| host.split(':').next().unwrap_or(host).to_ascii_lowercase());
        let own: Vec<&Self> = websites
            .iter()
            .filter(|website| website.host().is_some() && website.host() == host.as_deref())
            .collect();

        if own.is_empty() {
            websites.iter().filter(|website| website.host().is_none()).collect()
        } else {
            own
        }
    }

    pub fn is_default(&self) -> bool {
        self.handle == DEFAULT
    }

    /// The language that picks translated labels and texts, such as `en` for `en-GB`.
    pub fn locale(&self) -> &str {
        locale::supported(&self.lang).unwrap_or(locale::DEFAULT)
    }

    /// The website's domain, when it has one of its own.
    pub fn host(&self) -> Option<&str> {
        let address = self.url.split_once("://")?.1;

        Some(address.split(['/', ':']).next().unwrap_or(address))
    }

    /// The path all of the website's pages start with, without a slash at its end.
    pub fn prefix(&self) -> &str {
        let path = match self.url.split_once("://") {
            Some((_, address)) => address.find('/').map_or("", |start| &address[start..]),
            None => &self.url,
        };

        path.trim_end_matches('/')
    }

    /// The address of a path inside the website, as links on the site need it.
    pub fn address(&self, path: &str) -> String {
        let base = self.url.trim_end_matches('/');

        match path.trim_end_matches('/') {
            "" if base.is_empty() => "/".to_owned(),
            path => format!("{base}{path}"),
        }
    }

    /// The whole address of a path inside the website, for places that need the domain too.
    pub fn absolute(&self, path: &str) -> String {
        let address = self.address(path);

        if address.starts_with('/') {
            format!("{}{address}", laravel::config().app.url.trim_end_matches('/'))
        } else {
            address
        }
    }

    /// The path inside the website that a requested path stands for, when it's under the prefix.
    fn inside(&self, path: &str) -> Option<String> {
        let rest = path.strip_prefix(self.prefix())?;

        match rest {
            "" => Some("/".to_owned()),
            rest if rest.starts_with('/') => Some(rest.to_owned()),
            _ => None,
        }
    }

    /// Whether a name can be a website's handle. `default` is taken by the default website.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle.len() <= 32
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }

    /// Whether a text is a language tag such as `de`, `en-GB`, or `zh-Hant`.
    pub fn is_lang(lang: &str) -> bool {
        let mut parts = lang.split('-');
        let language = parts.next().unwrap_or_default();

        (2..=3).contains(&language.len())
            && language.chars().all(|c| c.is_ascii_alphabetic())
            && parts.all(|part| (1..=8).contains(&part.len()) && part.chars().all(|c| c.is_ascii_alphanumeric()))
    }

    /// Whether a text can be where a website other than the default one lives.
    pub fn is_url(url: &str) -> bool {
        let is_path = |path: &str| {
            path.split('/').skip(1).all(|segment| {
                !segment.is_empty()
                    && segment
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
            })
        };

        match url.split_once("://") {
            Some(("http" | "https", address)) => {
                let (host, path) = address.find('/').map_or((address, ""), |start| address.split_at(start));

                !host.is_empty()
                    && host
                        .chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | ':'))
                    && (path.is_empty() || is_path(path))
            }
            Some(_) => false,
            None => {
                url.starts_with('/')
                    && url.len() > 1
                    && is_path(url)
                    && !RESERVED.contains(&url.split('/').nth(1).unwrap_or_default())
            }
        }
    }

    fn check(&self) -> Result<(), String> {
        if !Self::is_handle(&self.handle) {
            return Err(format!("`{}` can't be a website's handle", self.handle));
        }

        if self.name.trim().is_empty() {
            return Err(format!("the website `{}` has no name", self.handle));
        }

        if !Self::is_lang(&self.lang) {
            return Err(format!("`{}` is no language tag", self.lang));
        }

        if !self.is_default() && !Self::is_url(&self.url) {
            return Err(format!("`{}` can't be a website's address", self.url));
        }

        Ok(())
    }
}

fn path() -> PathBuf {
    content::folder("websites.yaml")
}

/// The websites someone works on in the admin, and the one they are on right now.
pub struct Workspace {
    /// The websites the person's role works on, in the order the installation has them.
    pub websites: Vec<Website>,
    chosen: Option<String>,
}

impl Workspace {
    /// The workspace of whoever sent a request. Someone who isn't signed in has none.
    pub async fn of(request: &Request) -> laravel::Result<Self> {
        let user: Option<User> = request.user().await?;
        let chosen = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>(SESSION_KEY));

        Self::open(user.as_ref(), chosen).await
    }

    /// The workspace of the signed-in user, for handlers that can't take the whole request.
    pub async fn with(auth: &Auth<User>, session: &Session) -> laravel::Result<Self> {
        let user = auth.user().await?;

        Self::open(user.as_ref(), session.get::<String>(SESSION_KEY)).await
    }

    async fn open(user: Option<&User>, chosen: Option<String>) -> laravel::Result<Self> {
        let websites = match user {
            Some(user) => {
                let role = Role::of(user).await?;
                let mut websites = Website::all().await?;

                websites.retain(|website| role.works_on(&website.handle));
                websites
            }
            None => Vec::new(),
        };

        Ok(Self { websites, chosen })
    }

    /// The website being worked on: the one that was chosen, or the first one the role works on.
    /// A role whose websites are all gone works on nothing.
    pub fn current(&self) -> laravel::Result<&Website> {
        self.websites
            .iter()
            .find(|website| Some(&website.handle) == self.chosen.as_ref())
            .or(self.websites.first())
            .or_abort(403)
    }

    pub fn includes(&self, website: &str) -> bool {
        self.websites.iter().any(|known| known.handle == website)
    }

    /// Turns away whoever doesn't work on a website.
    pub fn check(&self, website: &str) -> laravel::Result<()> {
        laravel::abort_unless(self.includes(website), 403)
    }
}
