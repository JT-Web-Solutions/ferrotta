mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::services::Assets;
use crate::models::User;
use crate::pages;
use crate::roles::Role;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Turns away an upload that's larger than `ASSETS_MAX_UPLOAD_MB` allows before any of it is read.
///
/// The framework's own upload limit is fixed when routes are registered, before the configuration
/// can be read, so the route lifts it and this middleware checks the size for each request.
#[middleware]
pub async fn limit_asset_uploads(request: Request, next: Next) -> laravel::Result<Response> {
    // One megabyte more than the largest file leaves room for the form around it.
    let allowed = (laravel::config().section::<Assets>().max_upload_mb + 1) * 1024 * 1024;
    let length = request
        .header("content-length")
        .and_then(|length| length.parse::<u64>().ok());

    if length.is_some_and(|length| length > allowed) {
        laravel::abort!(413);
    }

    Ok(next.run(request).await)
}

/// Empties the page cache after anything was changed in the admin, so the site never shows a page
/// that was drawn before the change.
#[middleware]
pub async fn forget_pages_after_changes(request: Request, next: Next) -> laravel::Result<Response> {
    let changes = !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS");
    let response = next.run(request).await;

    if changes && !response.status().is_client_error() && !response.status().is_server_error() {
        pages::clear().await?;
    }

    Ok(response)
}

/// Lets a user through whose role includes one of these permissions. Everyone else gets a
/// "forbidden" page.
#[middleware]
pub async fn permitted(
    auth: Auth<User>,
    request: Request,
    next: Next,
    permissions: &'static [&'static str],
) -> laravel::Result<Response> {
    let role = role_of(&auth).await?;

    laravel::abort_unless(permissions.iter().any(|permission| role.allows(permission)), 403)?;

    Ok(next.run(request).await)
}

/// Lets a user through to the entries of the collection in the address,
/// `/admin/collections/{collection}/entries`, when their role includes that collection.
#[middleware]
pub async fn permitted_to_edit_entries(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let role = role_of(&auth).await?;
    let collection = request.path().split('/').nth(3).unwrap_or_default();

    laravel::abort_unless(role.edits_entries_of(collection), 403)?;

    Ok(next.run(request).await)
}

async fn role_of(auth: &Auth<User>) -> laravel::Result<Role> {
    let user = auth.user().await?.or_abort(403)?;

    Role::of(&user).await
}
