use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::ApiToken;
use crate::settings::Settings;

#[laravel::input]
#[validate(authenticated)]
pub struct SaveApi {
    public: Option<bool>,
}

pub async fn edit() -> laravel::Result<Page> {
    page(None).await
}

/// The page of the API's settings. `token` is one that was just made, shown this once.
pub(super) async fn page(token: Option<String>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Settings/Api",
        props! {
            public => Settings::load().await?.api.public,
            tokens => ApiToken::query().order_by(ApiToken::name.asc()).get().await?,
            token => token,
            url => format!("{}/api/v1", laravel::config().app.url.trim_end_matches('/')),
        },
    ))
}

pub async fn update(form: Valid<SaveApi>) -> laravel::Result<Redirect> {
    let mut settings = Settings::load().await?;

    settings.api.public = form.public.unwrap_or(false);
    settings.save().await?;

    Ok(Redirect::back().with("status", "settings.api.updated"))
}
