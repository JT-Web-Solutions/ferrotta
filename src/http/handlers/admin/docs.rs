use laravel::prelude::*;
use serde::Serialize;

use crate::locale;

/// A page of the user documentation, as the admin's help panel shows it.
#[derive(Serialize)]
pub struct DocsPage {
    page: String,
    /// The language the page is written in, which is English while a translation is missing.
    locale: &'static str,
    markdown: String,
}

pub async fn show(Params(page): Params<String>, request: Request) -> laravel::Result<Json<DocsPage>> {
    // Page names come from URLs, so anything that could leave the docs folder is no page.
    let is_page = !page.is_empty()
        && page
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');

    if !is_page {
        laravel::abort!(404);
    }

    let docs = laravel::config().app.base_path.join("docs");

    for locale in [locale::resolve(&request), locale::DEFAULT] {
        let path = docs.join(locale).join(format!("{page}.md"));

        if let Ok(markdown) = tokio::fs::read_to_string(path).await {
            return Ok(Json(DocsPage { page, locale, markdown }));
        }
    }

    laravel::abort!(404)
}
