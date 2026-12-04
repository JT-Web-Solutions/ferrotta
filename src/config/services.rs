use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Settings for sending email through Mailgun's API (`MAIL_MAILER=mailgun`).
#[derive(Debug, Clone, Section)]
pub struct Mailgun {
    #[env("MAILGUN_DOMAIN", default = "")]
    pub domain: String,
    #[env("MAILGUN_SECRET", default = "")]
    pub secret: String,
    /// `api.eu.mailgun.net` for domains in Mailgun's EU region.
    #[env("MAILGUN_ENDPOINT", default = "api.mailgun.net")]
    pub endpoint: String,
}

/// Settings for sending email through an SMTP server (`MAIL_MAILER=smtp`).
#[derive(Debug, Clone, Section)]
pub struct Smtp {
    #[env("MAIL_HOST", default = "")]
    pub host: String,
    #[env("MAIL_PORT", default = 587)]
    pub port: u16,
    #[env("MAIL_USERNAME")]
    pub username: Option<String>,
    #[env("MAIL_PASSWORD")]
    pub password: Option<String>,
    /// `tls` (the default) encrypts the way the port expects; `ssl`, `starttls`, and `none` force one way.
    #[env("MAIL_ENCRYPTION")]
    pub encryption: Option<String>,
}

/// Who stands between visitors and the server.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// The addresses or networks of the reverse proxies whose word about the visitor is taken,
    /// separated by commas, or `*` for whichever one calls. Without it, a proxy on this machine
    /// is trusted, which doesn't cover one in another container.
    #[env("TRUSTED_PROXIES")]
    pub trusted: Option<String>,
    #[env("LARAVEL_CLOUD", default = false)]
    pub on_laravel_cloud: bool,
}

impl Proxies {
    /// The proxies to trust, or `None` to leave it to the framework, which knows Laravel
    /// Cloud's own proxy as long as no list is given.
    pub fn trusted(&self) -> Option<Vec<&str>> {
        match &self.trusted {
            Some(listed) => Some(
                listed
                    .split(',')
                    .map(str::trim)
                    .filter(|proxy| !proxy.is_empty())
                    .collect(),
            ),
            None if self.on_laravel_cloud => None,
            None => Some(vec!["127.0.0.1", "::1"]),
        }
    }
}

/// Where the site's content structure lives.
#[derive(Debug, Clone, Section)]
pub struct Content {
    /// The folder with `collections/*.yaml`, relative to the application's root unless absolute.
    #[env("CONTENT_PATH", default = "content")]
    pub path: String,
    /// `files` keeps the structure in that folder. `database` keeps it in the database, for
    /// servers whose disk doesn't last from one deployment to the next.
    /// On Laravel Cloud, whose disk never lasts, `database` is the default.
    #[env("CONTENT_STORE")]
    pub store: Option<String>,
    #[env("LARAVEL_CLOUD", default = false)]
    pub on_laravel_cloud: bool,
}

/// Where backups are kept.
#[derive(Debug, Clone, Section)]
pub struct Backups {
    /// The folder the backups are written to, relative to the application's root unless absolute.
    #[env("BACKUP_PATH", default = "storage/backups")]
    pub path: String,
    /// The disk every new backup is copied to as well, such as `s3`. Without one, backups stay
    /// on the server.
    #[env("BACKUP_DISK")]
    pub disk: Option<String>,
    /// The folder on that disk the copies are kept in.
    #[env("BACKUP_DISK_PATH", default = "backups")]
    pub disk_path: String,
}

/// What editors may upload.
#[derive(Debug, Clone, Section)]
pub struct Assets {
    /// The largest file the asset library takes, in megabytes.
    #[env("ASSETS_MAX_UPLOAD_MB", default = 20)]
    pub max_upload_mb: u64,
}

/// What visitors may send through forms.
#[derive(Debug, Clone, Section)]
pub struct Forms {
    /// The largest file a form takes, in megabytes.
    #[env("FORMS_MAX_UPLOAD_MB", default = 10)]
    pub max_upload_mb: u64,
}

/// How much one address may ask of the API.
#[derive(Debug, Clone, Section)]
pub struct Api {
    /// Requests a minute from one address. `0` lifts the limit.
    #[env("API_RATE_LIMIT", default = 1000)]
    pub rate_limit: u32,
}

/// The service that tells people from programs before a form is sent.
#[derive(Debug, Clone, Section)]
pub struct Captcha {
    /// `turnstile`, `hcaptcha`, or `recaptcha`. Empty for none.
    #[env("CAPTCHA_PROVIDER", default = "")]
    pub provider: String,
    #[env("CAPTCHA_SITE_KEY", default = "")]
    pub site_key: String,
    #[env("CAPTCHA_SECRET", default = "")]
    pub secret: String,
}

/// How the site presents itself to visitors.
#[derive(Debug, Clone, Section)]
pub struct Site {
    /// The language of the site's pages, which picks the texts of translated labels.
    #[env("SITE_LOCALE", default = "en")]
    pub locale: String,
}

/// The AI service that suggests descriptions of pictures: any service that speaks OpenAI's chat
/// API, such as OpenAI, Mistral, mittwald, or a model running on your own machine.
#[derive(Debug, Clone, Section)]
pub struct Ai {
    /// Where the API lives, up to its version, such as `https://api.openai.com/v1`.
    #[env("AI_API_URL", default = "")]
    pub url: String,
    /// The key the service gave you. A model on your own machine may need none.
    #[env("AI_API_KEY")]
    pub key: Option<String>,
    /// A model that can look at pictures, such as `gpt-4o-mini`.
    #[env("AI_MODEL", default = "")]
    pub model: String,
    /// How many seconds the service gets to answer.
    #[env("AI_TIMEOUT", default = 120)]
    pub timeout: i64,
}

impl Ai {
    /// Whether a service is named, so that descriptions can be suggested.
    pub fn is_set_up(&self) -> bool {
        !self.url.trim().is_empty() && !self.model.trim().is_empty()
    }
}
