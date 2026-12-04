use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{ApiToken, Webhook};
use crate::settings::Settings;
use crate::webhooks;

const URL_LENGTH: usize = 2000;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveApi {
    /// Whether everyone may read without a token. Left as it is when the form doesn't say.
    public: Option<bool>,
    /// Where previews open. Empty for the site's own pages; left as it is when the form doesn't say.
    preview_url: Option<String>,
}

/// A secret that was just made and is shown this once.
#[derive(Default)]
pub(super) struct Fresh {
    pub token: Option<String>,
    pub webhook_secret: Option<String>,
}

pub async fn edit() -> laravel::Result<Page> {
    page(Fresh::default()).await
}

pub(super) async fn page(fresh: Fresh) -> laravel::Result<Page> {
    let api = Settings::load().await?.api;

    Ok(inertia::render(
        "Admin/Settings/Api",
        props! {
            public => api.public,
            preview_url => api.preview_url,
            tokens => ApiToken::query().order_by(ApiToken::name.asc()).get().await?,
            token => fresh.token,
            webhooks => Webhook::query().order_by(Webhook::id.asc()).get().await?,
            webhook_secret => fresh.webhook_secret,
            url => format!("{}/api/v1", laravel::config().app.url.trim_end_matches('/')),
        },
    ))
}

pub async fn update(form: Valid<SaveApi>) -> laravel::Result<Redirect> {
    let mut settings = Settings::load().await?;

    if let Some(public) = form.public {
        settings.api.public = public;
    }

    if let Some(url) = form.preview_url.as_deref().map(str::trim) {
        if !url.is_empty() && (!webhooks::is_address(url) || url.chars().count() > URL_LENGTH) {
            invalid!(preview_url => "validation.form_webhook");
        }

        settings.api.preview_url = Some(url.to_owned()).filter(|url| !url.is_empty());
    }

    settings.save().await?;

    Ok(Redirect::back().with("status", "settings.api.updated"))
}
