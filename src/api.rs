//! Who may read the site's content through the API under `/api/v1`: everyone, when the settings
//! open it, and otherwise whoever sends one of the tokens made in the admin.

use constant_time_eq::constant_time_eq;
use hmac::{Hmac, KeyInit, Mac};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Map, Value};
use sha2::{Digest, Sha256};

use crate::models::ApiToken;
use crate::settings::Settings;

/// How tokens start, so that one found in a file or a log can be told apart from other secrets.
const PREFIX: &str = "ferrotta_";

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

/// How long the admin's preview lets an entry be read as it is saved.
const PREVIEW_MINUTES: i64 = 60;

/// How long a link to a preview works that was made to be passed on, in days.
pub const SHARED_PREVIEW_DAYS: i64 = 7;

/// What lets one entry be read as it is saved, published or not, for an hour.
pub fn preview_token(entry: i64) -> laravel::Result<String> {
    preview_token_for(entry, PREVIEW_MINUTES)
}

/// The address that shows an entry as it is saved to anyone, for [`SHARED_PREVIEW_DAYS`].
pub fn shared_preview_url(entry: i64) -> laravel::Result<String> {
    Ok(format!(
        "{}/preview/{entry}/{}",
        laravel::config().app.url.trim_end_matches('/'),
        preview_token_for(entry, SHARED_PREVIEW_DAYS * 24 * 60)?
    ))
}

fn preview_token_for(entry: i64, minutes: i64) -> laravel::Result<String> {
    let until = laravel::now().plus(minutes.minutes()).timestamp().as_second();

    Ok(format!("{until}.{}", preview_signature(entry, until)?))
}

/// Whether a preview token was made for an entry and is still good.
pub fn allows_preview(entry: i64, token: &str) -> bool {
    let Some((until, signature)) = token.split_once('.') else {
        return false;
    };
    let Ok(until) = until.parse::<i64>() else {
        return false;
    };

    until >= laravel::now().timestamp().as_second()
        && preview_signature(entry, until)
            .is_ok_and(|expected| constant_time_eq(expected.as_bytes(), signature.as_bytes()))
}

fn preview_signature(entry: i64, until: i64) -> laravel::Result<String> {
    let key = laravel::config()
        .app
        .key
        .clone()
        .filter(|key| !key.is_empty())
        .ok_or_else(|| laravel::Error::msg("previews need `APP_KEY` to be set"))?;
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key.as_bytes()).map_err(|error| laravel::Error::msg(error.to_string()))?;

    mac.update(format!("preview:{entry}:{until}").as_bytes());

    Ok(mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// One condition entries have to meet, as in `filter[topics]=rust` or `filter[price:gt]=10`.
pub struct Filter {
    field: String,
    test: Test,
    wanted: String,
}

enum Test {
    Is,
    Not,
    Contains,
    Greater,
    GreaterOrEqual,
    Less,
    LessOrEqual,
}

/// The conditions a request names in its address. One with an unknown test is left out.
pub fn filters(request: &Request) -> Vec<Filter> {
    let url = request.full_url();
    let query = url.split_once('?').map_or("", |(_, query)| query);

    form_urlencoded::parse(query.as_bytes())
        .filter_map(|(name, wanted)| {
            let name = name.strip_prefix("filter[")?.strip_suffix(']')?;
            let (field, test) = name.split_once(':').unwrap_or((name, "is"));
            let test = match test {
                "is" => Test::Is,
                "not" => Test::Not,
                "contains" => Test::Contains,
                "gt" => Test::Greater,
                "gte" => Test::GreaterOrEqual,
                "lt" => Test::Less,
                "lte" => Test::LessOrEqual,
                _ => return None,
            };

            Some(Filter {
                field: field.to_owned(),
                test,
                wanted: wanted.into_owned(),
            })
        })
        .collect()
}

impl Filter {
    /// Whether an entry, as the API shows it, meets the condition.
    pub fn allows(&self, entry: &Map<String, Value>) -> bool {
        let value = entry.get(&self.field).unwrap_or(&Value::Null);
        let wanted = self.wanted.as_str();

        match self.test {
            Test::Is => holds(value, &|text| text == wanted),
            Test::Not => !holds(value, &|text| text == wanted),
            Test::Contains => {
                let wanted = wanted.to_lowercase();

                holds(value, &|text| text.to_lowercase().contains(&wanted))
            }
            Test::Greater => holds(value, &|text| ordered(text, wanted).is_gt()),
            Test::GreaterOrEqual => holds(value, &|text| ordered(text, wanted).is_ge()),
            Test::Less => holds(value, &|text| ordered(text, wanted).is_lt()),
            Test::LessOrEqual => holds(value, &|text| ordered(text, wanted).is_le()),
        }
    }
}

/// Whether a value passes a test. A list passes when one of its items does, and what stands for
/// something else, such as a term or an option, passes by its slug, its value, or its id.
fn holds(value: &Value, test: &dyn Fn(&str) -> bool) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(flag) => test(&flag.to_string()),
        Value::Number(number) => test(&number.to_string()),
        Value::String(text) => test(text),
        Value::Array(items) => items.iter().any(|item| holds(item, test)),
        Value::Object(named) => ["slug", "value", "id"]
            .iter()
            .filter_map(|name| named.get(*name))
            .any(|value| holds(value, test)),
    }
}

/// Numbers are compared as numbers, everything else as text, which puts dates in order too.
fn ordered(value: &str, wanted: &str) -> std::cmp::Ordering {
    match (value.parse::<f64>(), wanted.parse::<f64>()) {
        (Ok(value), Ok(wanted)) => value.total_cmp(&wanted),
        _ => value.cmp(wanted),
    }
}
