use laravel::auth::Authenticated;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::User;
use crate::two_factor;

/// What a user needs to bring the secret to their authenticator app.
#[derive(Serialize)]
struct Setup {
    /// The secret, to type in where a QR code can't be scanned.
    secret: String,
    /// The QR code as an SVG picture.
    qr_code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required.message("validation.required"))]
    code: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TurnOffTwoFactor {
    #[validate(
        required.message("validation.required"),
        current_password.message("validation.current_password")
    )]
    current_password: Password,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let setup = match user.two_factor_secret.as_deref() {
        Some(secret) if !user.has_two_factor() => Some(Setup {
            secret: secret.clone(),
            qr_code: two_factor::qr_code(&two_factor::setup_url(&user, secret)?)?,
        }),
        _ => None,
    };

    Ok(inertia::render(
        "Admin/TwoFactor",
        props! {
            enabled => user.has_two_factor(),
            setup => setup,
            recovery_codes => two_factor::recovery_codes_of(&user),
        },
    ))
}

/// Starts setting up, which changes nothing about signing in until a code confirms it.
pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_two_factor() {
        two_factor::begin(&mut user).await?;
    }

    Ok(redirect!(edit))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    form: Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    if user.has_two_factor() {
        return Ok(redirect!(edit));
    }

    if !two_factor::confirm(&mut user, &form.code).await? {
        invalid!(code => "two_factor.code.invalid");
    }

    Ok(redirect!(edit).with("status", "two_factor.enabled"))
}

pub async fn destroy(
    Authenticated(mut user): Authenticated<User>,
    _form: Valid<TurnOffTwoFactor>,
) -> laravel::Result<Redirect> {
    two_factor::turn_off(&mut user).await?;

    Ok(redirect!(edit).with("status", "two_factor.disabled"))
}
