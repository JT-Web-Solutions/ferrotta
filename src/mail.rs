pub mod mailgun;
pub mod smtp;

use laravel::mail::{Email, Mailable, Message};
use laravel::view::{data, view};

use crate::forms::Answer;
use crate::locale;

/// How long the framework keeps a password reset token valid.
const RESET_LINK_MINUTES: u32 = 60;

/// The password reset link, written in the language the person requested it in.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.reset-password")]
pub struct ResetPassword {
    pub subject: String,
    pub locale: &'static str,
    pub url: String,
    pub minutes: u32,
}

impl ResetPassword {
    pub fn new(locale: &'static str, url: String) -> Self {
        Self {
            subject: locale::translate(locale, "mail.reset.subject"),
            locale,
            url,
            minutes: RESET_LINK_MINUTES,
        }
    }
}

/// Asks someone who was given an account to choose their password.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.invitation")]
pub struct Invitation {
    pub subject: String,
    pub locale: &'static str,
    pub url: String,
    pub minutes: u32,
    /// Where a new link can be asked for once this one has expired.
    pub forgot_url: String,
}

impl Invitation {
    pub fn new(locale: &'static str, url: String, forgot_url: String) -> Self {
        let name = &laravel::config().app.name;

        Self {
            subject: locale::translate(locale, "mail.invitation.subject").replace(":name", name),
            locale,
            url,
            minutes: RESET_LINK_MINUTES,
            forgot_url,
        }
    }
}

/// A message that proves the mail settings work, sent by `mail:test`.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.test")]
pub struct TestEmail {
    pub subject: String,
    pub locale: &'static str,
}

impl TestEmail {
    pub fn new(locale: &'static str) -> Self {
        let name = &laravel::config().app.name;

        Self {
            subject: locale::translate(locale, "mail.test.subject").replace(":name", name),
            locale,
        }
    }
}

/// Everyone the email is delivered to, including blind copies.
fn recipients(email: &Email) -> impl Iterator<Item = &str> {
    email
        .to()
        .iter()
        .chain(email.cc())
        .chain(email.bcc())
        .map(|address| address.email())
}

/// Tells the people a form notifies what a visitor sent.
pub struct FormNotification {
    pub subject: String,
    pub locale: String,
    /// The form's name.
    pub form: String,
    pub answers: Vec<Answer>,
    /// The visitor's own address, when the form asks for one, so a reply reaches them.
    pub reply_to: Option<String>,
}

impl Mailable for FormNotification {
    fn build(&self) -> laravel::Result<Message> {
        let message = Message::new().subject(&self.subject).view(view(
            "mail.form-notification",
            data! { locale => self.locale, form => self.form, answers => self.answers },
        ));

        Ok(match &self.reply_to {
            Some(address) => message.reply_to(address.as_str()),
            None => message,
        })
    }
}

/// Confirms to a visitor that their answers arrived.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.form-confirmation")]
pub struct FormConfirmation {
    pub subject: String,
    pub locale: String,
    /// The email's text, one paragraph each.
    pub paragraphs: Vec<String>,
}

/// Tells someone that an entry waits for their approval.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.review-requested")]
pub struct ReviewRequested {
    pub subject: String,
    pub locale: &'static str,
    /// The entry's title.
    pub title: String,
    /// The name of the entry's collection.
    pub collection: String,
    /// The name of the step that waits.
    pub step: String,
    /// Who asked, or who approved the step before.
    pub by: String,
    /// Where the entry is read and approved.
    pub url: String,
}

/// Tells whoever asked for an approval that their entry was published or sent back.
#[derive(Mailable)]
#[mail(subject = "{subject}", view = "mail.review-decided")]
pub struct ReviewDecided {
    pub subject: String,
    pub locale: &'static str,
    pub title: String,
    pub approved: bool,
    pub by: String,
    pub note: Option<String>,
    pub url: String,
}
