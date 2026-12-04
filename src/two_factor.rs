//! Two-factor sign-in: besides their password, a user enters a code that an authenticator app on
//! their phone makes anew every 30 seconds (TOTP, RFC 6238).

use laravel::model::update;
use laravel::str;
use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

use crate::models::User;

const RECOVERY_CODES: usize = 8;

/// A new secret, in the letters and digits a user can type into their app.
pub fn new_secret() -> String {
    Secret::generate().to_base32()
}

fn totp(user: &User, secret: &str) -> laravel::Result<Totp> {
    // Apps show the issuer and the account, and split them at a colon.
    let issuer = laravel::config().app.name.replace(':', " ");

    Ok(Builder::new()
        .with_secret(Secret::try_from_base32(secret)?)
        .with_issuer(Some(issuer))
        .with_account_name(user.email.replace(':', " "))
        .build()?)
}

/// The address an authenticator app reads from the QR code to take over the secret.
pub fn setup_url(user: &User, secret: &str) -> laravel::Result<String> {
    Ok(totp(user, secret)?.to_url()?)
}

/// The QR code of an address, as an SVG picture.
pub fn qr_code(url: &str) -> laravel::Result<String> {
    Ok(QrCode::new(url.as_bytes())
        .map_err(|error| laravel::Error::msg(format!("The QR code can't be drawn: {error:?}")))?
        .render::<svg::Color>()
        .min_dimensions(220, 220)
        .build())
}

/// The code the user's app shows right now.
pub fn current_code(user: &User, secret: &str) -> laravel::Result<String> {
    Ok(totp(user, secret)?.generate_current().to_string())
}

/// The time step a code belongs to, when it's one the user's app shows now or showed a moment ago.
fn step_of(user: &User, secret: &str, code: &str) -> laravel::Result<Option<i64>> {
    let code: String = code.chars().filter(|c| !c.is_whitespace()).collect();

    Ok(totp(user, secret)?.check_current(&code).map(|step| step as i64))
}

/// Whether a code from the user's app is right. A code that's accepted never works again.
pub async fn accept_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let Some(secret) = user.two_factor_secret.as_deref().cloned() else {
        return Ok(false);
    };

    match step_of(user, &secret, code)? {
        Some(step) if user.two_factor_step.is_none_or(|used| step > used) => {
            update!(user {
                two_factor_step: Some(step)
            })
            .await?;

            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Whether a code is one of the user's recovery codes, which is then used up.
pub async fn accept_recovery_code(user: &mut User, code: &str) -> laravel::Result<bool> {
    let code = code.trim().to_lowercase();
    let mut codes = recovery_codes_of(user);
    let known = codes.len();

    codes.retain(|kept| !constant_time_eq::constant_time_eq(kept.as_bytes(), code.as_bytes()));

    if codes.len() == known {
        return Ok(false);
    }

    update!(user {
        two_factor_recovery_codes: Some(codes)
    })
    .await?;

    Ok(true)
}

pub fn recovery_codes_of(user: &User) -> Vec<String> {
    user.two_factor_recovery_codes.as_deref().cloned().unwrap_or_default()
}

/// Starts setting up: the user gets a secret, and nothing changes about signing in until they
/// prove with a code that their app has it.
pub async fn begin(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_factor_secret: Some(new_secret()),
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<laravel::time::Timestamp>,
        two_factor_step: None::<i64>,
    })
    .await?;

    Ok(())
}

/// Finishes setting up once the user's app shows the right code.
pub async fn confirm(user: &mut User, code: &str) -> laravel::Result<bool> {
    if !accept_code(user, code).await? {
        return Ok(false);
    }

    update!(user {
        two_factor_confirmed_at: laravel::now(),
        two_factor_recovery_codes: Some(new_recovery_codes()),
    })
    .await?;

    Ok(true)
}

/// Replaces the user's recovery codes, so the old ones stop working.
pub async fn renew_recovery_codes(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_factor_recovery_codes: Some(new_recovery_codes())
    })
    .await?;

    Ok(())
}

/// Turns two-factor sign-in off for a user, who then signs in with their password alone.
pub async fn turn_off(user: &mut User) -> laravel::Result<()> {
    update!(user {
        two_factor_secret: None::<String>,
        two_factor_recovery_codes: None::<Vec<String>>,
        two_factor_confirmed_at: None::<laravel::time::Timestamp>,
        two_factor_step: None::<i64>,
    })
    .await?;

    Ok(())
}

fn new_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODES)
        .map(|_| format!("{}-{}", str::random(5), str::random(5)).to_lowercase())
        .collect()
}
