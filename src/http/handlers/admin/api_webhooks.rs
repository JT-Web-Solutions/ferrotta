use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::api_settings::{self, Fresh};
use crate::models::Webhook;
use crate::webhooks;

const URL_LENGTH: usize = 2000;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateWebhook {
    url: Option<String>,
}

pub async fn index() -> Redirect {
    redirect!(api_settings::edit)
}

/// Sets up an address and shows its secret once, on the page it was asked for.
pub async fn store(form: Valid<CreateWebhook>) -> laravel::Result<Response> {
    let url = form.url.as_deref().unwrap_or_default().trim();

    if !webhooks::is_address(url) || url.chars().count() > URL_LENGTH {
        invalid!(url => "validation.form_webhook");
    }

    if Webhook::query().filter(Webhook::url.eq(url)).exists().await? {
        invalid!(url => "validation.webhook_taken");
    }

    let (_, secret) = webhooks::create(url).await?;
    let fresh = Fresh {
        webhook_secret: Some(secret),
        ..Fresh::default()
    };

    Ok(api_settings::page(fresh).await?.into_response())
}

pub async fn destroy(Params(webhook): Params<i64>) -> laravel::Result<Redirect> {
    Webhook::find(webhook).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(api_settings::edit).with("status", "settings.api.webhooks.deleted"))
}
