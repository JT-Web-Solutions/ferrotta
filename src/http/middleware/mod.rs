mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::activity::{self, Actor};
use crate::config::services::{Api, Assets};
use crate::content_files;
use crate::http::handlers::admin::{entry_previews, user_impersonations};
use crate::models::User;
use crate::pages;
use crate::roles::Role;
use crate::webhooks;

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
    // Drawing a preview of unsaved values is sent as a change, but leaves everything as it is.
    let changes =
        !matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS") && !request.route_is(entry_previews::store);
    let response = next.run(request).await;

    if changes && !response.status().is_client_error() && !response.status().is_server_error() {
        pages::clear().await?;
    }

    Ok(response)
}

/// Names the signed-in user for the activity log, and records what the request changed in the
/// content folder.
#[middleware]
pub async fn record_activity(
    auth: Auth<User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let Some(user) = auth.user().await? else {
        return Ok(next.run(request).await);
    };

    let impersonator = match session.get::<i64>(user_impersonations::SESSION_KEY) {
        Some(id) => User::find(id).await?.map(|impersonator| impersonator.name),
        None => None,
    };

    activity::act_as(Actor::new(&user, impersonator));

    if matches!(request.method().as_str(), "GET" | "HEAD" | "OPTIONS") {
        return Ok(next.run(request).await);
    }

    let before = content_files::stamps().await?;
    let response = next.run(request).await;

    let after = content_files::stamps().await?;

    activity::record_content_changes(&before, &after).await?;
    webhooks::announce_content_changes(&before, &after).await?;

    Ok(response)
}

/// Lets a request read through the API when the settings open it to everyone, or when it brings
/// one of the tokens made in the admin.
#[middleware]
pub async fn api_access(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::abort_unless(crate::api::allows(&request).await?, 401)?;

    Ok(next.run(request).await)
}

/// Keeps one address from asking more of the API in a minute than the installation allows.
#[middleware]
pub async fn api_rate(request: Request, next: Next) -> laravel::Result<Response> {
    match laravel::config().section::<Api>().rate_limit {
        0 => Ok(next.run(request).await),
        limit => Throttle::per_minute(limit).bucket("api").handle(request, next).await,
    }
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

    laravel::abort_unless(role.edits_entries_of(collection_in(&request)), 403)?;

    Ok(next.run(request).await)
}

/// Lets a user through whose role may at least see the entries of the collection in the address.
#[middleware]
pub async fn permitted_to_view_entries(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let role = role_of(&auth).await?;

    laravel::abort_unless(role.views_entries_of(collection_in(&request)), 403)?;

    Ok(next.run(request).await)
}

/// Lets a user through whose role may change something, which a role that only looks may not.
#[middleware]
pub async fn permitted_to_change(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    laravel::abort_unless(role_of(&auth).await?.changes_something(), 403)?;

    Ok(next.run(request).await)
}

fn collection_in(request: &Request) -> &str {
    request.path().split('/').nth(3).unwrap_or_default()
}

async fn role_of(auth: &Auth<User>) -> laravel::Result<Role> {
    let user = auth.user().await?.or_abort(403)?;

    Role::of(&user).await
}
