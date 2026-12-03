use laravel::prelude::*;

use crate::docs::{self, Hit, Page};
use crate::locale;

#[laravel::query]
pub struct Wanted {
    /// Words that a section must all contain.
    search: Option<String>,
}

/// The sections of the user documentation that match a search, in the admin's language.
pub async fn index(Query(wanted): Query<Wanted>, request: Request) -> laravel::Result<Json<Vec<Hit>>> {
    let search = wanted.search.unwrap_or_default();

    Ok(Json(docs::search(locale::resolve(&request), &search).await?))
}

/// A page of the user documentation, as the admin's help panel shows it.
pub async fn show(Params(page): Params<String>, request: Request) -> laravel::Result<Json<Page>> {
    match docs::page(locale::resolve(&request), &page).await {
        Some(page) => Ok(Json(page)),
        None => laravel::abort!(404),
    }
}
