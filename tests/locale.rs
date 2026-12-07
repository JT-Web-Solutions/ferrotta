use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_are_in_english_until_a_language_is_chosen(app: Application) {
    app.get("/admin/forgot-password")
        .header("accept-language", "de-DE,de;q=0.9")
        .await
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn a_chosen_locale_is_kept(app: Application) {
    let response = app.put("/locale").form([("locale", "de")]).await;

    response.assert_redirect().assert_session_has("locale", "de");

    app.get("/admin/forgot-password")
        .with_cookies_from(&response)
        .await
        .assert_inertia()
        .equals("locale", "de");
}

#[laravel::test]
async fn unsupported_locales_are_rejected(app: Application) {
    app.put("/locale")
        .form([("locale", "fr")])
        .await
        .assert_invalid(&["locale"]);
}
