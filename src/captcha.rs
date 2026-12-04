//! The CAPTCHA that a form can ask visitors to pass before it's sent. The check itself is done
//! by a service named in `.env`; without one, forms are sent as if they asked for none.

use laravel::http::client;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::services::Captcha;

/// A service that shows a challenge in the page and says afterward whether it was passed.
struct Provider {
    name: &'static str,
    /// The object the service's script adds to the page, which draws the challenge.
    api: &'static str,
    script: &'static str,
    verify: &'static str,
}

const PROVIDERS: [Provider; 3] = [
    Provider {
        name: "turnstile",
        api: "turnstile",
        script: "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit",
        verify: "https://challenges.cloudflare.com/turnstile/v0/siteverify",
    },
    Provider {
        name: "hcaptcha",
        api: "hcaptcha",
        script: "https://js.hcaptcha.com/1/api.js?render=explicit",
        verify: "https://api.hcaptcha.com/siteverify",
    },
    Provider {
        name: "recaptcha",
        api: "grecaptcha",
        script: "https://www.google.com/recaptcha/api.js?render=explicit",
        verify: "https://www.google.com/recaptcha/api/siteverify",
    },
];

/// The service that's set up, with its keys. A provider without both keys counts as none.
fn chosen() -> Option<(&'static Provider, Captcha)> {
    let settings = laravel::config().section::<Captcha>().clone();
    let provider = PROVIDERS
        .iter()
        .find(|provider| provider.name == settings.provider.trim().to_lowercase())?;

    (!settings.site_key.trim().is_empty() && !settings.secret.trim().is_empty()).then_some((provider, settings))
}

/// Whether a CAPTCHA is set up, so forms that ask for one are protected by it.
pub fn is_ready() -> bool {
    chosen().is_some()
}

/// What a page needs to show the challenge. The secret stays on the server.
pub fn widget() -> Option<Value> {
    let (provider, settings) = chosen()?;

    Some(json!({ "api": provider.api, "script": provider.script, "site_key": settings.site_key.trim() }))
}

/// Asks the service whether the visitor passed the challenge the token stands for.
pub async fn passes(token: Option<&str>) -> laravel::Result<bool> {
    let Some((provider, settings)) = chosen() else {
        return Ok(true);
    };

    let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) else {
        return Ok(false);
    };

    let answer: Value = client::post(provider.verify)
        .form([("secret", settings.secret.trim()), ("response", token)])
        .timeout(10.seconds())
        .await?
        .json()?;

    Ok(answer["success"] == true)
}
