use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::http::handlers::admin::reset_password;
use crate::locale;
use crate::mail::ResetPassword;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required.message("validation.required"), email.message("validation.email"))]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("Admin/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, form: ValidRequest<ForgotPassword>) -> laravel::Result<Redirect> {
    let locale = locale::resolve(form.request());

    passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(reset_password::edit, token = &token, email = &form.email)?;

            mail::to(&user).queue(ResetPassword::new(locale, url)).await
        })
        .await?;

    // The same answer whether or not the account exists, so the form can't be used to find accounts.
    Ok(Redirect::back().with("status", "passwords.sent"))
}
