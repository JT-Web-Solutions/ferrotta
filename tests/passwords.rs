use app::mail::ResetPassword;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

async fn request_reset_link(app: &Application, user: &User, language: &str) -> ResetPassword {
    let mail = mail::fake();

    app.post("/admin/forgot-password")
        .with_session(json!({ "locale": language }))
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect()
        .assert_session_has("status", "passwords.sent");

    let emails = mail.queued::<ResetPassword>();

    assert!(emails[0].has_to(&user.email));

    let link = emails[0].mailable();

    ResetPassword {
        subject: link.subject.clone(),
        locale: link.locale,
        url: link.url.clone(),
        minutes: link.minutes,
    }
}

/// The token is the last path segment of `/admin/reset-password/{token}?email=...`.
fn token(link: &ResetPassword) -> &str {
    let path = link.url.split('?').next().unwrap();

    path.rsplit('/').next().unwrap()
}

#[laravel::test]
async fn users_can_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = request_reset_link(&app, &user, "en").await;

    app.get(&link.url)
        .await
        .assert_inertia()
        .component("Admin/ResetPassword")
        .equals("expired", false)
        .equals("email", user.email.as_str());

    app.post("/admin/reset-password")
        .form([
            ("token", token(&link)),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to("/admin/login")
        .assert_session_has("status", "passwords.reset_done");

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_reset_email_is_written_in_the_requested_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let link = request_reset_link(&app, &user, "de").await;

    assert_eq!(link.locale, "de");
    assert_eq!(link.subject, "Passwort zurücksetzen");

    Ok(())
}

#[laravel::test]
async fn unknown_email_addresses_get_the_same_answer_and_no_email(app: Application) {
    let mail = mail::fake();

    app.post("/admin/forgot-password")
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect()
        .assert_session_has("status", "passwords.sent");

    assert!(mail.queued::<ResetPassword>().is_empty());
}

#[laravel::test]
async fn a_reset_link_works_only_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = request_reset_link(&app, &user, "en").await;
    let form = [
        ("token", token(&link)),
        ("email", user.email.as_str()),
        ("password", "new-password"),
        ("password_confirmation", "new-password"),
    ];

    app.post("/admin/reset-password")
        .form(form)
        .await
        .assert_redirect_to("/admin/login");
    app.post("/admin/reset-password")
        .form(form)
        .await
        .assert_invalid(&["email"]);

    app.get(&link.url).await.assert_inertia().equals("expired", true);

    Ok(())
}

#[laravel::test]
async fn a_reset_needs_a_matching_confirmation(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let link = request_reset_link(&app, &user, "en").await;

    app.post("/admin/reset-password")
        .form([
            ("token", token(&link)),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "something-else"),
        ])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn signed_in_users_can_change_their_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/password")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Password");

    app.put("/admin/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect()
        .assert_session_has("status", "passwords.updated");

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn changing_a_password_needs_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong"),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    Ok(())
}

#[laravel::test]
async fn new_passwords_need_at_least_eight_characters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "short"),
            ("password_confirmation", "short"),
        ])
        .await
        .assert_invalid(&["password"]);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_open_the_change_password_page(app: Application) {
    app.get("/admin/password").await.assert_redirect_to("/admin/login");
}
