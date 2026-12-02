use laravel::mail::{Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

use crate::config::services::Smtp;

/// Sends email through an SMTP server, such as a hosting provider's mailbox.
pub struct SmtpTransport {
    mailer: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpTransport {
    pub fn new(settings: &Smtp) -> laravel::Result<Self> {
        let Smtp { host, port, .. } = settings;

        if host.is_empty() {
            return Err(laravel::Error::msg("the SMTP mailer needs a server; set `MAIL_HOST`"));
        }

        // `.env` files often list a setting with an empty value, which means "not set".
        let filled = |value: &Option<String>| value.clone().filter(|value| !value.is_empty());

        // Many setups write `tls` for either kind of encryption, so `tls` follows the port's convention.
        let implicit_tls_port = 465;
        let by_port = if *port == implicit_tls_port { "ssl" } else { "starttls" };
        let encryption = match filled(&settings.encryption).as_deref() {
            None | Some("tls") => by_port.to_owned(),
            Some(other) => other.to_owned(),
        };

        let mut builder = match encryption.as_str() {
            "ssl" => AsyncSmtpTransport::<Tokio1Executor>::relay(host).map_err(failure)?,
            "starttls" => AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host).map_err(failure)?,
            "none" => AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host),
            other => {
                return Err(laravel::Error::msg(format!(
                    "`MAIL_ENCRYPTION` must be `tls`, `ssl`, `starttls`, or `none`, not `{other}`"
                )));
            }
        }
        .port(*port);

        if let Some(username) = filled(&settings.username) {
            let password = settings.password.clone().unwrap_or_default();

            builder = builder.credentials(Credentials::new(username, password));
        }

        Ok(Self {
            mailer: builder.build(),
        })
    }
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let from = email.from().email().parse().map_err(failure)?;
        let recipients = super::recipients(email)
            .map(|recipient| recipient.parse().map_err(failure))
            .collect::<laravel::Result<Vec<_>>>()?;

        let envelope = Envelope::new(Some(from), recipients).map_err(failure)?;

        self.mailer
            .send_raw(&envelope, &email.to_mime().await?)
            .await
            .map_err(failure)?;

        // SMTP servers don't report a message ID.
        Ok(SentMessage::default())
    }
}

fn failure(error: impl std::fmt::Display) -> laravel::Error {
    laravel::Error::msg(format!("the SMTP mailer failed: {error}"))
}
