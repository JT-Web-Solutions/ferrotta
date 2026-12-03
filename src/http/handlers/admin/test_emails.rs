use laravel::mail;
use laravel::prelude::*;
use laravel::validation::{InvalidInput, ValidRequest};

use crate::locale;
use crate::mail::TestEmail;

#[laravel::input]
#[validate(authenticated)]
pub struct SendTestEmail {
    #[validate(required, email)]
    to: String,
}

/// Sends a test email right away rather than through the queue, so the provider's answer is known.
pub async fn store(form: ValidRequest<SendTestEmail>) -> laravel::Result<Redirect> {
    let locale = locale::resolve(form.request());
    let to = form.to.trim();

    if let Err(error) = mail::to(to).send(TestEmail::new(locale)).await {
        let mut errors = InvalidInput::new();

        errors.add("to", error.to_string());

        return Err(errors.into());
    }

    Ok(Redirect::back().with("status", "settings.email.sent"))
}
