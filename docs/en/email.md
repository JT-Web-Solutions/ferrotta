# Email

This page is for the person who runs the site. It explains how to let ferrotta send email, which it needs for [password reset links](passwords.md#reset-a-forgotten-password).

A fresh installation doesn't send email. Instead, ferrotta writes each email, including its reset link, to the server's log output. That's enough to try things out on your own machine, but not for real users.

Sending real email takes three steps: choose how to send, set the sender, and keep the queue worker running.

## Choose how to send

ferrotta can send in three ways. You choose one with `MAIL_MAILER` in your `.env` file, and restart ferrotta after changing it.

| Way | Choose it when | `MAIL_MAILER` |
| --- | --- | --- |
| [SMTP](#smtp) | You have a mailbox at your hosting or email provider. Nearly every provider offers SMTP. | `smtp` |
| [Mailgun](#mailgun) | You have a Mailgun account. | `mailgun` |
| [Resend](#resend) | You have a Resend account. | `resend` |

### SMTP

Your email provider lists these values in its help pages, usually under "SMTP settings" or "email client setup":

```ini
MAIL_MAILER=smtp
MAIL_HOST=smtp.example.com
MAIL_PORT=587
MAIL_USERNAME=hello@example.com
MAIL_PASSWORD=your-mailbox-password
```

| Setting | What to enter |
| --- | --- |
| `MAIL_HOST` | The provider's SMTP server |
| `MAIL_PORT` | The port the provider names. `587` if you leave it out |
| `MAIL_USERNAME` | The mailbox's user name, often the full email address. Leave empty for a server that needs no sign-in |
| `MAIL_PASSWORD` | The mailbox's password. Some providers require a separate "app password" here |
| `MAIL_ENCRYPTION` | Leave empty unless sending fails. See below |

ferrotta always encrypts the connection unless you tell it not to. It picks the method from the port: port `465` is encrypted from the start, and every other port starts unencrypted and upgrades with STARTTLS. If your provider uses an unusual combination, set `MAIL_ENCRYPTION` yourself:

| Value | Meaning |
| --- | --- |
| empty or `tls` | Encrypted, with the method chosen from the port as described above |
| `ssl` | Encrypted from the start, on any port |
| `starttls` | Starts unencrypted, then upgrades, on any port. Fails if the server can't upgrade |
| `none` | No encryption. Only for a test tool on your own machine; your password and emails travel readable |

### Mailgun

In Mailgun, add and verify a sending domain, then create an API key.

```ini
MAIL_MAILER=mailgun
MAILGUN_DOMAIN=mg.example.com
MAILGUN_SECRET=your-api-key
MAILGUN_ENDPOINT=api.mailgun.net
```

| Setting | What to enter |
| --- | --- |
| `MAILGUN_DOMAIN` | The sending domain you verified in Mailgun |
| `MAILGUN_SECRET` | Your Mailgun API key |
| `MAILGUN_ENDPOINT` | `api.mailgun.net` for a domain in the US region, `api.eu.mailgun.net` for one in the EU region |

A domain in the EU region only works with the EU endpoint. With the wrong one, Mailgun rejects every email.

### Resend

In Resend, verify a sending domain, then create an API key.

```ini
MAIL_MAILER=resend
RESEND_API_KEY=your-api-key
```

## Set the sender

Every email ferrotta sends comes from one address:

```ini
MAIL_FROM_ADDRESS=hello@example.com
```

Use an address your provider lets you send from: with SMTP, usually the mailbox's own address, and with Mailgun or Resend, any address on the domain you verified. Providers reject or spam-folder email from other addresses.

The sender's name is your site's name, from `APP_NAME`.

## Keep the queue worker running

ferrotta hands emails to a background worker, so pages don't wait for the email provider. Run this alongside the server and keep it running:

```sh
cargo run -- queue:work
```

Without it, emails wait in the queue and are sent as soon as the worker starts.

## Check that it works

In the admin, select **Settings**, then **Email**, and use **Send test email**; see [Settings](settings.md#send-a-test-email). The page also shows which values ferrotta read from `.env`.

Or send yourself a test email from the terminal:

```sh
cargo run -- mail:test you@example.com
```

The command sends right away, without the queue worker, and waits for your provider's answer. It prints ``Test email sent to `you@example.com` through the `smtp` mailer.`` when the provider accepted the email, or the provider's error when it didn't. Add `--locale de` to receive the German version.

If the command reports success but the reset emails from the sign-in page don't arrive, the [queue worker](#keep-the-queue-worker-running) isn't running.

## When no email arrives

**Run `mail:test` first.** It shows the provider's answer directly. For emails sent by the admin, a failed send appears in the queue worker's output with the reason. The worker retries a failed email on its own, so after fixing a setting you may still receive it.

| What you see | What to check |
| --- | --- |
| Nothing happens, and the worker shows nothing | The queue worker isn't running, or `MAIL_MAILER` is still `log`. ferrotta only reads `.env` when it starts, so restart both the server and the worker after a change. |
| "the SMTP mailer needs a server" | `MAIL_HOST` is empty. |
| "the Mailgun mailer needs a domain and an API key" | `MAILGUN_DOMAIN` or `MAILGUN_SECRET` is empty. |
| "`MAIL_ENCRYPTION` must be `tls`, `ssl`, `starttls`, or `none`" | `MAIL_ENCRYPTION` has another value. Empty it, or use one of the four. |
| An SMTP error mentioning authentication or credentials | The user name or password is wrong, or the provider requires an app password. |
| An SMTP error about the connection or TLS | Host and port don't match, or the port needs a different `MAIL_ENCRYPTION`. |
| Mailgun answers "401" or "Forbidden" | The API key is wrong, or `MAILGUN_ENDPOINT` doesn't match the domain's region. |
| The worker reports success, but the inbox is empty | Check the spam folder, and that `MAIL_FROM_ADDRESS` is an address your provider lets you send from. |

Until email works, you can always [set a password from the terminal](passwords.md#set-a-password-from-the-terminal).
