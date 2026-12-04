use laravel::prelude::*;

use crate::http::handlers::admin::users;
use crate::models::User;
use crate::two_factor;

/// Turns two-factor sign-in off for a user who lost their phone and their recovery codes.
pub async fn destroy(Params(user): Params<i64>) -> laravel::Result<Redirect> {
    let mut user = User::find(user).await?.or_abort(404)?;

    two_factor::turn_off(&mut user).await?;

    Ok(redirect!(users::edit, user.id).with("status", "users.two_factor.disabled"))
}
