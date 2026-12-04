use laravel::prelude::*;
use laravel::validation::invalid;

use crate::api;
use crate::http::handlers::admin::api_settings::{self, Fresh};
use crate::models::ApiToken;

const NAME_LENGTH: usize = 100;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateToken {
    name: Option<String>,
}

pub async fn index() -> Redirect {
    redirect!(api_settings::edit)
}

/// Makes a token and shows it once, on the page it was asked for.
pub async fn store(form: Valid<CreateToken>) -> laravel::Result<Response> {
    let name = form.name.as_deref().unwrap_or_default().trim();

    if name.is_empty() {
        invalid!(name => "validation.required");
    }

    if name.chars().count() > NAME_LENGTH {
        invalid!(name => "validation.too_long");
    }

    let (_, token) = api::create_token(name).await?;

    let fresh = Fresh {
        token: Some(token),
        ..Fresh::default()
    };

    Ok(api_settings::page(fresh).await?.into_response())
}

pub async fn destroy(Params(token): Params<i64>) -> laravel::Result<Redirect> {
    ApiToken::find(token).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(api_settings::edit).with("status", "settings.api.tokens.deleted"))
}
