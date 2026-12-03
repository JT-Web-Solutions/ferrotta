use laravel::prelude::*;

use crate::websites::{SESSION_KEY, Website};

#[laravel::input]
#[validate(authenticated)]
pub struct ChooseWebsite {
    #[validate(required)]
    website: String,
}

/// Switches the website someone works on in the admin.
pub async fn update(session: Session, form: Valid<ChooseWebsite>) -> laravel::Result<Redirect> {
    let website = Website::find(&form.website).await?.or_abort(404)?;

    session.put(SESSION_KEY, &website.handle);

    Ok(Redirect::back())
}
