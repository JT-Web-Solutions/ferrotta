use laravel::console::{Console, command};
use laravel::mail;

use crate::locale;
use crate::mail::TestEmail;

/// Send a test email to check the mail settings.
#[command("mail:test")]
async fn send_test_email(
    /// The address to send the test email to.
    to: String,
    /// The language of the email: `en` or `de`.
    #[arg(long, default_value = locale::DEFAULT)]
    locale: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(locale) = locale::supported(&locale) else {
        console.error(format!("`{locale}` isn't a supported language. Use `en` or `de`."));

        return Ok(1);
    };

    let mailer = &laravel::config().mail.default;

    // Sent directly rather than queued, so the provider's answer is shown right here.
    if let Err(error) = mail::to(to.as_str()).send(TestEmail::new(locale)).await {
        console.error(format!("The `{mailer}` mailer couldn't send the email: {error}"));

        return Ok(1);
    }

    console.success(format!("Test email sent to `{to}` through the `{mailer}` mailer."));

    Ok(0)
}
