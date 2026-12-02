use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(
        required.message("validation.required"),
        current_password.message("validation.current_password")
    )]
    current_password: Password,
    #[validate(
        required.message("validation.required"),
        password.message("validation.password"),
        confirmed.message("validation.confirmed")
    )]
    password: Password,
}

pub async fn edit() -> Page {
    inertia::render("Admin/Password", props! {})
}

pub async fn update(auth: Auth<User>, form: Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "passwords.updated"))
}
