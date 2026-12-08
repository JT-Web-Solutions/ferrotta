use std::collections::BTreeMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::pages;
use crate::settings::{Fathom, GoogleAnalytics, Matomo, Settings, Tracking};
use crate::webhooks;
use crate::websites::Website;

const URL_LENGTH: usize = 2000;
const ID_LENGTH: usize = 20;

/// A service whose fields are left empty isn't used.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveTracking {
    matomo_url: Option<String>,
    matomo_site_id: Option<String>,
    matomo_without_consent: Option<bool>,
    fathom_site_id: Option<String>,
    fathom_without_consent: Option<bool>,
    google_analytics_id: Option<String>,
    /// The address of each website's privacy policy, by the website's handle.
    privacy: Option<BTreeMap<String, String>>,
}

pub async fn edit() -> laravel::Result<Page> {
    let websites: Vec<_> = Website::all()
        .await?
        .into_iter()
        .map(|website| serde_json::json!({ "handle": website.handle, "name": website.name }))
        .collect();

    Ok(inertia::render(
        "Admin/Settings/Tracking",
        props! {
            tracking => Settings::load().await?.tracking,
            websites => websites,
        },
    ))
}

pub async fn update(form: Valid<SaveTracking>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let given = |text: &Option<String>| text.as_deref().map(str::trim).unwrap_or_default().to_owned();

    let matomo_url = given(&form.matomo_url);
    let matomo_site_id = given(&form.matomo_site_id);
    let fathom_site_id = given(&form.fathom_site_id);
    let google_analytics_id = given(&form.google_analytics_id).to_uppercase();

    let uses_matomo = !matomo_url.is_empty() || !matomo_site_id.is_empty();

    if uses_matomo && (!webhooks::is_address(&matomo_url) || matomo_url.chars().count() > URL_LENGTH) {
        errors.add("matomo_url", "validation.form_webhook");
    }

    if uses_matomo && !is_id(&matomo_site_id, |c| c.is_ascii_digit()) {
        errors.add("matomo_site_id", "validation.matomo_site_id");
    }

    if !fathom_site_id.is_empty() && !is_id(&fathom_site_id, |c| c.is_ascii_alphanumeric()) {
        errors.add("fathom_site_id", "validation.fathom_site_id");
    }

    let measurement = google_analytics_id.strip_prefix("G-");

    if !google_analytics_id.is_empty() && !measurement.is_some_and(|id| is_id(id, |c| c.is_ascii_alphanumeric())) {
        errors.add("google_analytics_id", "validation.google_analytics_id");
    }

    let mut privacy = BTreeMap::new();

    for website in Website::all().await? {
        let url = given(
            &form
                .privacy
                .as_ref()
                .and_then(|privacy| privacy.get(&website.handle).cloned()),
        );

        if url.is_empty() {
            continue;
        }

        if !is_link(&url) {
            errors.add(format!("privacy.{}", website.handle), "validation.privacy_url");
        }

        privacy.insert(website.handle, url);
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut settings = Settings::load().await?;

    settings.tracking = Tracking {
        matomo: uses_matomo.then(|| Matomo {
            url: format!("{}/", matomo_url.trim_end_matches('/')),
            site_id: matomo_site_id,
            without_consent: form.matomo_without_consent.unwrap_or(false),
        }),
        fathom: (!fathom_site_id.is_empty()).then(|| Fathom {
            site_id: fathom_site_id,
            without_consent: form.fathom_without_consent.unwrap_or(false),
        }),
        google_analytics: (!google_analytics_id.is_empty()).then_some(GoogleAnalytics {
            id: google_analytics_id,
        }),
        privacy,
    };
    settings.save().await?;

    // Pages in the cache would go on loading the services they were drawn with.
    pages::clear().await?;

    Ok(Redirect::back().with("status", "settings.tracking.updated"))
}

fn is_id(id: &str, allowed: impl Fn(char) -> bool) -> bool {
    !id.is_empty() && id.len() <= ID_LENGTH && id.chars().all(allowed)
}

/// A page of the site, or a whole address.
fn is_link(url: &str) -> bool {
    let is_path = url.starts_with('/') && !url.starts_with("//") && !url.contains(char::is_whitespace);

    (is_path || webhooks::is_address(url)) && url.chars().count() <= URL_LENGTH
}
