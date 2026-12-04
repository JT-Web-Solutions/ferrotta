use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::admin_search;
use crate::locale;
use crate::models::User;
use crate::roles::Role;
use crate::search;
use crate::websites::Workspace;

#[laravel::query]
pub struct Wanted {
    /// What the search field in the header holds.
    q: Option<String>,
}

/// What the admin holds for a search, as far as the user's role reaches: the best matches for
/// the field in the header, which asks for JSON while typing, and a page with more of them.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(wanted): Query<Wanted>,
    request: Request,
) -> laravel::Result<Response> {
    let role = Role::of(&user).await?;
    let workspace = Workspace::of(&request).await?;
    let locale = locale::resolve(&request);
    let terms = wanted.q.unwrap_or_default();

    if request.wants_json() {
        return Ok(Json(admin_search::find(&role, &workspace, locale, &terms).await?).into_response());
    }

    Ok(inertia::render(
        "Admin/Search",
        props! {
            query => terms.trim(),
            words => search::words_of(&terms),
            results => admin_search::find_all(&role, &workspace, locale, &terms).await?,
        },
    )
    .into_response())
}
