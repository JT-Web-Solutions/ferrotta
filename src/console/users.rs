use laravel::console::{Console, command};
use laravel::model::{create, update};

use crate::models::User;

/// Create an administrator who can sign in to the admin. Other users are invited from there.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<u8> {
    let name = console.ask("What is the user's name?").required(true).await?;
    let email = console.ask("What is their email address?").required(true).await?;
    let email = email.trim().to_lowercase();

    if User::query().filter(User::email.eq(&email)).exists().await? {
        console.error(format!("A user with the email address `{email}` already exists."));

        return Ok(1);
    }

    let password = console.password("Choose a password").required(true).await?;

    create!(User {
        name: &name,
        email: &email,
        email_verified_at: laravel::now(),
        role: crate::roles::ADMIN,
        password: &password,
    })
    .await?;

    console.success(format!("User `{name}` created."));

    Ok(0)
}

/// Set a new password for a user, such as when they can't receive a reset email.
#[command("user:password")]
async fn set_password(console: &mut Console) -> laravel::Result<u8> {
    let email = console.ask("What is the user's email address?").required(true).await?;
    let email = email.trim().to_lowercase();

    let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? else {
        console.error(format!("No user has the email address `{email}`."));

        return Ok(1);
    };

    let password = console.password("Choose a new password").required(true).await?;

    update!(user { password: &password }).await?;

    console.success(format!("Password for `{email}` changed."));

    Ok(0)
}

/// Turn two-factor sign-in off for a user who lost their phone and their recovery codes.
#[command("user:two-factor-off")]
async fn turn_two_factor_off(console: &mut Console) -> laravel::Result<u8> {
    let email = console.ask("What is the user's email address?").required(true).await?;
    let email = email.trim().to_lowercase();

    let Some(mut user) = User::query().filter(User::email.eq(&email)).first().await? else {
        console.error(format!("No user has the email address `{email}`."));

        return Ok(1);
    };

    crate::two_factor::turn_off(&mut user).await?;

    console.success(format!("`{email}` now signs in with their password alone."));

    Ok(0)
}
