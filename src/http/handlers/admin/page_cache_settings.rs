use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::images;
use crate::pages;
use crate::settings::{PageCache, Settings};

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SavePageCache {
    enabled: Option<bool>,
    minutes: Option<i64>,
    pictures: Option<bool>,
}

pub async fn edit() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Settings/Cache",
        props! {
            cache => Settings::load().await?.cache,
            max_minutes => PageCache::MAX_MINUTES,
            warming => pages::warming().await?,
            warmed => pages::warmed().await?,
            // Counting looks at every page of the site, so it mustn't hold up the page.
            stored => inertia::defer(async move || pages::stored().await),
            pictures => images::warming().await?,
            variants => inertia::defer(async move || images::kept().await),
        },
    ))
}

pub async fn update(form: Valid<SavePageCache>) -> laravel::Result<Redirect> {
    let minutes = form
        .minutes
        .and_then(|minutes| u32::try_from(minutes).ok())
        .filter(|minutes| (1..=PageCache::MAX_MINUTES).contains(minutes));

    let Some(minutes) = minutes else {
        let mut errors = InvalidInput::new();

        errors.add("minutes", "validation.cache_minutes");

        return Err(errors.into());
    };

    let mut settings = Settings::load().await?;

    settings.cache = PageCache {
        enabled: form.enabled.unwrap_or(false),
        minutes,
        pictures: form.pictures.unwrap_or(false),
    };
    settings.save().await?;

    // Pages kept under the old settings would outlive them.
    pages::clear().await?;

    Ok(Redirect::back().with("status", "settings.cache.updated"))
}
