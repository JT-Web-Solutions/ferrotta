use laravel::config::mail::MailerConfig;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::services::{Mailgun, Smtp};
use crate::models::User;

/// One line of the `.env` file as the settings page shows it.
#[derive(Serialize)]
struct Variable {
    name: &'static str,
    /// Nothing for a variable that isn't set.
    value: Option<String>,
    /// A secret only says whether it's set; its value never leaves the server.
    secret: bool,
}

impl Variable {
    fn shown(name: &'static str, value: impl Into<String>) -> Self {
        let value: String = value.into();

        Self {
            name,
            value: (!value.trim().is_empty()).then_some(value),
            secret: false,
        }
    }

    fn secret(name: &'static str, value: Option<&str>) -> Self {
        Self {
            name,
            // The page needs to know that there is a value, and nothing about it.
            value: value.filter(|value| !value.is_empty()).map(|_| String::new()),
            secret: true,
        }
    }
}

/// Shows how email is sent, as the `.env` file says, without any password or key.
pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    let config = laravel::config();
    let mail = &config.mail;

    let mut variables = vec![
        Variable::shown("MAIL_MAILER", &mail.default),
        Variable::shown("MAIL_FROM_ADDRESS", mail.from.email()),
        Variable::shown("MAIL_FROM_NAME", mail.from.name().unwrap_or_default()),
    ];

    match mail.default.as_str() {
        "smtp" => {
            let smtp = config.section::<Smtp>();

            variables.extend([
                Variable::shown("MAIL_HOST", &smtp.host),
                Variable::shown("MAIL_PORT", smtp.port.to_string()),
                Variable::shown("MAIL_USERNAME", smtp.username.clone().unwrap_or_default()),
                Variable::secret("MAIL_PASSWORD", smtp.password.as_deref()),
                Variable::shown("MAIL_ENCRYPTION", smtp.encryption.clone().unwrap_or_default()),
            ]);
        }
        "mailgun" => {
            let mailgun = config.section::<Mailgun>();

            variables.extend([
                Variable::shown("MAILGUN_DOMAIN", &mailgun.domain),
                Variable::secret("MAILGUN_SECRET", Some(&mailgun.secret)),
                Variable::shown("MAILGUN_ENDPOINT", &mailgun.endpoint),
            ]);
        }
        "resend" => {
            let key = match mail.mailers.get("resend") {
                Some(MailerConfig::Resend(resend)) => Some(resend.key.as_str()),
                _ => None,
            };

            variables.push(Variable::secret("RESEND_API_KEY", key));
        }
        _ => {}
    }

    inertia::render(
        "Admin/Settings/Email",
        props! {
            variables => variables,
            // The `log` mailer writes email to the log instead of sending it.
            sends => mail.default != "log",
            to => user.email,
        },
    )
}
