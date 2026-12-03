use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;
use crate::websites::{SESSION_KEY, Workspace};

#[laravel::input]
#[validate(authenticated)]
pub struct ChooseWebsite {
    #[validate(required)]
    website: String,
}

/// Switches the website someone works on in the admin.
pub async fn update(auth: Auth<User>, session: Session, form: Valid<ChooseWebsite>) -> laravel::Result<Redirect> {
    Workspace::with(&auth, &session).await?.check(&form.website)?;

    session.put(SESSION_KEY, &form.website);

    Ok(Redirect::back())
}
