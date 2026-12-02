use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::http::handlers::admin::session;
use crate::models::User;

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required.message("validation.required"))]
    token: String,
    #[transform(lowercase)]
    #[validate(required.message("validation.required"), email.message("validation.email"))]
    email: String,
    #[validate(
        required.message("validation.required"),
        password.message("validation.password"),
        confirmed.message("validation.confirmed")
    )]
    password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    let expired = passwords.validate(&email, &token).await?.is_none();

    Ok(inertia::render(
        "Admin/ResetPassword",
        props! { token => token, email => email, expired => expired },
    ))
}

pub async fn update(passwords: Passwords<User>, form: Valid<ResetPassword>) -> laravel::Result<Redirect> {
    if passwords.validate(&form.email, &form.token).await?.is_none() {
        invalid!(email => "passwords.token");
    }

    passwords.reset(&form.email, &form.token, &form.password).await?;

    Ok(redirect!(session::create).with("status", "passwords.reset_done"))
}
