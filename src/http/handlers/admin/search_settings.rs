use laravel::inertia::{self, Page, props};

use crate::models::SearchDocument;
use crate::search;

pub async fn show() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Settings/Search",
        props! {
            engine => search::engine(),
            documents => SearchDocument::query().count().await?,
        },
    ))
}
