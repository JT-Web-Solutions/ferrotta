use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_the_login_page(app: Application) {
    app.get("/admin").await.assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/admin/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Login");

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app
        .post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    response.assert_redirect_to("/admin").assert_authenticated_as(&user);

    app.get("/admin")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("auth.user.email", user.email.as_str())
        .equals("version", env!("CARGO_PKG_VERSION"));

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn repeated_failures_lock_the_login(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/admin/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid_messages(&[("email", "auth.throttle")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn signed_in_users_skip_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin");

    Ok(())
}

#[laravel::test]
async fn logging_out_keeps_the_chosen_locale(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/logout")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_guest()
        .assert_session_has("locale", "de");

    Ok(())
}

#[laravel::test]
async fn redirects_keep_https_behind_a_local_proxy(app: Application) {
    app.get("/admin")
        .with_ip([127, 0, 0, 1])
        .header("x-forwarded-proto", "https")
        .await
        .assert_redirect()
        .assert_header_contains("location", "https://");
}
