//! Who may read the site's content through the API under `/api/v1`: everyone, when the settings
//! open it, and otherwise whoever sends one of the tokens made in the admin.

use laravel::prelude::*;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::ApiToken;
use crate::settings::Settings;

/// How tokens start, so that one found in a file or a log can be told apart from other secrets.
const PREFIX: &str = "crust_";

/// Makes a token, and gives back its record with the token itself, which can't be read again.
pub async fn create_token(name: &str) -> laravel::Result<(ApiToken, String)> {
    let token = format!("{PREFIX}{}", laravel::str::random(40));
    let record = ApiToken::create().name(name).token_hash(hash(&token)).await?;

    Ok((record, token))
}

fn hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Whether a request may read through the API.
pub async fn allows(request: &Request) -> laravel::Result<bool> {
    if Settings::load().await?.api.public {
        return Ok(true);
    }

    let Some(token) = request.bearer_token() else {
        return Ok(false);
    };

    let Some(mut known) = ApiToken::query()
        .filter(ApiToken::token_hash.eq(hash(token)))
        .first()
        .await?
    else {
        return Ok(false);
    };

    let now: Timestamp = laravel::now().into();

    // Once a minute says well enough when a token was last used, without a write per request.
    if known.last_used_at.is_none_or(|used| used.plus(1.minutes()) < now) {
        known.update().last_used_at(Some(now)).await?;
    }

    Ok(true)
}
