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

/// Where the site's content structure lives.
#[derive(Debug, Clone, Section)]
pub struct Content {
    /// The folder with `collections/*.yaml`, relative to the application's root unless absolute.
    #[env("CONTENT_PATH", default = "content")]
    pub path: String,
}

/// How the site presents itself to visitors.
#[derive(Debug, Clone, Section)]
pub struct Site {
    /// The language of the site's pages, which picks the texts of translated labels.
    #[env("SITE_LOCALE", default = "en")]
    pub locale: String,
}
