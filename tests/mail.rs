use std::sync::{Arc, Mutex};

use app::config::services::{Mailgun, Smtp};
use app::mail::mailgun::MailgunTransport;
use app::mail::smtp::SmtpTransport;
use app::mail::{ResetPassword, TestEmail};
use laravel::http::client;
use laravel::mail::{self, Email, Transport};
use laravel::testing::prelude::*;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

/// An email to one recipient with one blind copy, as a transport receives it.
async fn email() -> laravel::Result<Email> {
    let mail = mail::fake();

    mail::to("ada@example.com")
        .bcc("audit@example.com")
        .send(ResetPassword::new("en", "https://example.com/reset".into()))
        .await?;

    Ok(Email::clone(&mail.sent::<ResetPassword>()[0]))
}

fn mailgun(domain: &str, secret: &str) -> MailgunTransport {
    MailgunTransport::new(Mailgun {
        domain: domain.into(),
        secret: secret.into(),
        endpoint: "api.eu.mailgun.net".into(),
    })
}

/// Accepts one SMTP connection without TLS and records every line the client sends.
async fn smtp_server() -> (u16, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let received = Arc::new(Mutex::new(Vec::new()));
    let lines = Arc::clone(&received);

    tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let (read, mut write) = stream.into_split();
        let mut read = BufReader::new(read).lines();
        let mut in_message = false;

        write.write_all(b"220 test ESMTP\r\n").await.unwrap();

        while let Some(line) = read.next_line().await.unwrap() {
            lines.lock().unwrap().push(line.clone());

            let reply = match line.as_str() {
                "." => {
                    in_message = false;
                    "250 OK\r\n"
                }
                _ if in_message => continue,
                "DATA" => {
                    in_message = true;
                    "354 Send the message\r\n"
                }
                _ => "250 OK\r\n",
            };

            write.write_all(reply.as_bytes()).await.unwrap();
        }
    });

    (port, received)
}

#[laravel::test]
async fn mailgun_receives_the_message_and_every_recipient(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("api.eu.mailgun.net/*", json!({ "id": "<1@mg.example.com>" }));

    let sent = mailgun("mg.example.com", "key-123").send(&email().await?).await?;

    assert_eq!(sent.id(), Some("<1@mg.example.com>"));

    http.assert_sent(|request| {
        request.url() == "https://api.eu.mailgun.net/v3/mg.example.com/messages.mime"
            && request.header("authorization").is_some()
            && request.has_file("message", "message.mime")
            && request.data()["to"] == "ada@example.com,audit@example.com"
    });

    Ok(())
}

#[laravel::test]
async fn mailgun_without_a_domain_or_key_fails_before_calling_the_api(_app: Application) -> laravel::Result<()> {
    let http = client::fake();

    let error = mailgun("", "").send(&email().await?).await.unwrap_err();

    assert!(error.to_string().contains("MAILGUN_DOMAIN"));
    http.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn smtp_delivers_to_every_recipient_without_revealing_blind_copies(_app: Application) -> laravel::Result<()> {
    let (port, received) = smtp_server().await;

    let transport = SmtpTransport::new(&Smtp {
        host: "127.0.0.1".into(),
        port,
        username: None,
        password: None,
        encryption: Some("none".into()),
    })?;

    transport.send(&email().await?).await?;

    let lines = received.lock().unwrap();
    let has = |start: &str| lines.iter().any(|line| line.starts_with(start));

    assert!(has("MAIL FROM:<hello@example.com>"));
    assert!(has("RCPT TO:<ada@example.com>"));
    assert!(has("RCPT TO:<audit@example.com>"));
    assert!(has("Subject: Reset your password"));
    assert!(!has("Bcc:"));

    Ok(())
}

#[laravel::test]
async fn smtp_rejects_an_unknown_encryption_setting(_app: Application) {
    let settings = Smtp {
        host: "smtp.example.com".into(),
        port: 587,
        username: None,
        password: None,
        encryption: Some("plain".into()),
    };

    let error = SmtpTransport::new(&settings).err().expect("the setting is rejected");

    assert!(error.to_string().contains("MAIL_ENCRYPTION"));
}

#[laravel::test]
async fn both_mailers_can_be_selected_by_name(_app: Application) {
    let message = || ResetPassword::new("en", "https://example.com/reset".into());

    let mailgun = mail::mailer("mailgun").to("ada@example.com").send(message()).await;
    let smtp = mail::mailer("smtp").to("ada@example.com").send(message()).await;

    // Neither is configured in tests, so each reports the setting it is missing.
    assert!(mailgun.unwrap_err().to_string().contains("MAILGUN_DOMAIN"));
    assert!(smtp.unwrap_err().to_string().contains("MAIL_HOST"));
}

#[laravel::test]
async fn smtp_treats_empty_settings_as_unset(_app: Application) -> laravel::Result<()> {
    let (port, received) = smtp_server().await;

    // An empty `MAIL_ENCRYPTION=` must not be an error; `none` is still needed for this plain test server.
    let empty = Smtp {
        host: "smtp.example.com".into(),
        port: 587,
        username: Some(String::new()),
        password: Some(String::new()),
        encryption: Some(String::new()),
    };
    assert!(SmtpTransport::new(&empty).is_ok());

    let transport = SmtpTransport::new(&Smtp {
        host: "127.0.0.1".into(),
        port,
        username: Some(String::new()),
        password: Some(String::new()),
        encryption: Some("none".into()),
    })?;

    transport.send(&email().await?).await?;

    // With an empty user name, the transport must not try to sign in.
    assert!(!received.lock().unwrap().iter().any(|line| line.starts_with("AUTH")));

    Ok(())
}

#[laravel::test]
async fn the_mail_test_command_sends_a_test_email(app: Application) {
    let mail = mail::fake();

    app.command("mail:test ada@example.com --locale de")
        .await
        .assert_successful();

    mail.assert_sent_where::<TestEmail>(|sent| sent.has_to("ada@example.com") && sent.mailable().locale == "de");
}

#[laravel::test]
async fn the_mail_test_command_rejects_an_unsupported_language(app: Application) {
    let mail = mail::fake();

    app.command("mail:test ada@example.com --locale fr")
        .await
        .assert_failed();

    mail.assert_nothing_sent();
}
