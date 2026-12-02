use laravel::http::client::{self, Attachment};
use laravel::mail::{Email, SentMessage, Transport};
use serde::Deserialize;

use crate::config::services::Mailgun;

/// Sends email through Mailgun's `POST /v3/{domain}/messages.mime`.
pub struct MailgunTransport {
    settings: Mailgun,
}

#[derive(Deserialize)]
struct Accepted {
    id: String,
}

impl MailgunTransport {
    pub const fn new(settings: Mailgun) -> Self {
        Self { settings }
    }
}

impl Transport for MailgunTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let Mailgun {
            domain,
            secret,
            endpoint,
        } = &self.settings;

        if domain.is_empty() || secret.is_empty() {
            return Err(laravel::Error::msg(
                "the Mailgun mailer needs a domain and an API key; set `MAILGUN_DOMAIN` and `MAILGUN_SECRET`",
            ));
        }

        // The MIME message carries no `Bcc` header, so blind copies are only named here.
        let recipients = super::recipients(email).collect::<Vec<_>>().join(",");

        let accepted: Accepted = client::post(format!("https://{endpoint}/v3/{domain}/messages.mime"))
            .basic_auth("api", secret)
            .attach("message", Attachment::from_data(email.to_mime().await?, "message.mime"))
            .form([("to", recipients)])
            .ensure_successful()
            .await?
            .json()?;

        Ok(SentMessage::new(accepted.id))
    }
}
