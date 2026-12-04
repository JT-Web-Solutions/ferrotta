use laravel::prelude::*;

use crate::admin_search::{self, Found};
use crate::locale;
use crate::models::User;
use crate::roles::Role;
use crate::websites::Workspace;

#[laravel::query]
pub struct Wanted {
    /// What the search field in the header holds.
    q: Option<String>,
}

/// What the admin holds for a search, as far as the user's role reaches.
pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(wanted): Query<Wanted>,
    request: Request,
) -> laravel::Result<Json<Vec<Found>>> {
    let role = Role::of(&user).await?;
    let workspace = Workspace::of(&request).await?;
    let terms = wanted.q.unwrap_or_default();

    Ok(Json(
        admin_search::find(&role, &workspace, locale::resolve(&request), &terms).await?,
    ))
}
