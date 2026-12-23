use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::admin::session;
use crate::models::User;
use crate::settings::Settings;
use crate::{locale, roles, starter};

#[laravel::input]
#[validate(anyone)]
pub struct FirstUser {
    #[validate(required.message("validation.required"))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("validation.required"), email.message("validation.email"))]
    email: String,
    #[validate(
        required.message("validation.required"),
        password.message("validation.password"),
        confirmed.message("validation.confirmed")
    )]
    password: Password,
    /// The language of the admin and of the website, which is English when none is chosen.
    #[validate(one_of(["en", "de"]))]
    language: Option<String>,
    /// Whether the installation starts with the small example website.
    #[serde(default)]
    example_website: bool,
}

/// Whether the installation has nobody yet who could sign in, and so offers to create the
/// first administrator in the browser.
pub async fn is_needed() -> laravel::Result<bool> {
    Ok(!User::query().exists().await?)
}

pub async fn create() -> laravel::Result<Page> {
    laravel::abort_unless(is_needed().await?, 404)?;

    Ok(inertia::render("Admin/Setup", props! {}))
}

pub async fn store(auth: Auth<User>, form: Valid<FirstUser>) -> laravel::Result<Redirect> {
    laravel::abort_unless(is_needed().await?, 404)?;

    let user = create!(User {
        name: form.name.trim(),
        email: form.email.trim(),
        email_verified_at: laravel::now(),
        role: roles::ADMIN,
        password: &form.password,
    })
    .await?;

    Settings::use_language(form.language.as_deref().unwrap_or(locale::DEFAULT)).await?;

    if form.example_website {
        starter::create().await?;
    }

    session::sign_in(&auth, &user, false).await
}
