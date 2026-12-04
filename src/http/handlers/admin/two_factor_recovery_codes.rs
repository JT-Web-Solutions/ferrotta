use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::http::handlers::admin::two_factor;
use crate::models::User;

/// Gives the user new recovery codes, so the old ones stop working.
pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    laravel::abort_unless(user.has_two_factor(), 404)?;

    crate::two_factor::renew_recovery_codes(&mut user).await?;

    Ok(redirect!(two_factor::edit).with("status", "two_factor.recovery_codes.renewed"))
}
