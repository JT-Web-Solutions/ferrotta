use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use crate::http::handlers::admin::session;
use crate::models::User;
use crate::two_factor;

pub const SESSION_KEY: &str = "two_factor_login";

/// Who gave the right password and still owes a code.
#[derive(Serialize, Deserialize)]
pub struct Pending {
    pub user: i64,
    pub remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    /// A code from the authenticator app, or a recovery code.
    #[validate(required.message("validation.required"))]
    code: String,
}

pub async fn create(session: Session) -> laravel::Result<Response> {
    if !session.has(SESSION_KEY) {
        return Ok(redirect!(session::create).into_response());
    }

    Ok(inertia::render("Admin/TwoFactorChallenge", props! {}).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, form: Valid<Challenge>) -> laravel::Result<Redirect> {
    let Some(pending) = session.get::<Pending>(SESSION_KEY) else {
        return Ok(redirect!(session::create));
    };

    let limit = Limit::per_minute(5);
    let key = format!("two-factor:{}", pending.user);

    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(code => "auth.throttle");
    }

    let mut user = User::find(pending.user).await?.or_abort(404)?;

    // A recovery code has a dash, which no code from an app has.
    let accepted = match form.code.contains('-') {
        true => two_factor::accept_recovery_code(&mut user, &form.code).await?,
        false => two_factor::accept_code(&mut user, &form.code).await?,
    };

    if !accepted {
        rate_limit::hit(&key, limit).await?;

        invalid!(code => "two_factor.code.invalid");
    }

    rate_limit::clear(&key).await?;
    session.forget(SESSION_KEY);

    session::sign_in(&auth, &user, pending.remember).await
}
