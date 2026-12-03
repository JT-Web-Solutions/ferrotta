use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

use crate::models::Entry;
use crate::websites::Website;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveWebsite {
    /// Only read while creating; a website keeps its handle afterward.
    handle: Option<String>,
    name: Option<String>,
    lang: Option<String>,
    /// Not read for the default website, which answers whatever no other website does.
    url: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let mut websites = Vec::new();

    for website in Website::all().await? {
        websites.push(json!({
            "entries": Entry::query().filter(Entry::site.eq(&website.handle)).count().await?,
            "is_default": website.is_default(),
            "handle": website.handle,
            "name": website.name,
            "lang": website.lang,
            "url": website.url,
        }));
    }

    Ok(inertia::render("Admin/Websites/Index", props! { websites => websites }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Websites/Create", props! {})
}

pub async fn store(form: Valid<SaveWebsite>) -> laravel::Result<Redirect> {
    let mut websites = Website::all().await?;
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if !Website::is_handle(&handle) {
        errors.add("handle", "validation.website_handle");
    } else if websites.iter().any(|website| website.handle == handle) {
        errors.add("handle", "validation.website_taken");
    }

    websites.push(build(handle, &form, &websites, errors)?);
    Website::save_all(&websites).await?;

    Ok(redirect!(index).with("status", "websites.created"))
}

pub async fn edit(Params(website): Params<String>) -> laravel::Result<Page> {
    let website = Website::find(&website).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Websites/Edit",
        props! {
            website => json!({
                "entries": Entry::query().filter(Entry::site.eq(&website.handle)).count().await?,
                "is_default": website.is_default(),
                "handle": website.handle,
                "name": website.name,
                "lang": website.lang,
                "url": website.url,
            }),
        },
    ))
}

pub async fn update(Params(website): Params<String>, form: Valid<SaveWebsite>) -> laravel::Result<Redirect> {
    let mut websites = Website::all().await?;
    let position = websites
        .iter()
        .position(|known| known.handle == website)
        .or_abort(404)?;

    let others: Vec<Website> = websites
        .iter()
        .filter(|known| known.handle != website)
        .cloned()
        .collect();

    websites[position] = build(website, &form, &others, InvalidInput::new())?;
    Website::save_all(&websites).await?;

    Ok(redirect!(index).with("status", "websites.updated"))
}

/// Deletes a website together with its entries. The default website stays.
pub async fn destroy(Params(website): Params<String>) -> laravel::Result<Redirect> {
    let mut websites = Website::all().await?;
    let position = websites
        .iter()
        .position(|known| known.handle == website && !known.is_default())
        .or_abort(404)?;

    let website = websites.remove(position);

    Website::save_all(&websites).await?;
    Entry::query().filter(Entry::site.eq(&website.handle)).delete().await?;

    Ok(redirect!(index).with("status", "websites.deleted"))
}

/// The website a form describes, checked against the other websites.
fn build(handle: String, form: &SaveWebsite, others: &[Website], mut errors: InvalidInput) -> laravel::Result<Website> {
    let is_default = handle == crate::websites::DEFAULT;
    let name = form.name.as_deref().unwrap_or_default().trim();
    let lang = form.lang.as_deref().unwrap_or_default().trim();
    let url = match form.url.as_deref().map(str::trim) {
        Some(url) if !is_default => url.trim_end_matches('/').to_owned(),
        _ => "/".to_owned(),
    };

    if name.is_empty() {
        errors.add("name", "validation.required");
    } else if name.chars().count() > 64 {
        errors.add("name", "validation.too_long");
    }

    if lang.is_empty() {
        errors.add("lang", "validation.required");
    } else if !Website::is_lang(lang) {
        errors.add("lang", "validation.lang");
    }

    if !is_default {
        if url.is_empty() {
            errors.add("url", "validation.required");
        } else if !Website::is_url(&url) {
            errors.add("url", "validation.website_url");
        } else if others.iter().any(|other| other.url == url) {
            errors.add("url", "validation.website_url_taken");
        }
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    Ok(Website {
        handle,
        name: name.to_owned(),
        lang: lang.to_owned(),
        url,
    })
}
