use laravel::testing::prelude::*;

#[laravel::test]
async fn pages_default_to_english(app: Application) {
    app.get("/admin/forgot-password")
        .header("accept-language", "fr-FR,fr;q=0.9")
        .await
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn pages_follow_the_browsers_language(app: Application) {
    app.get("/admin/forgot-password")
        .header("accept-language", "fr-FR,de-DE;q=0.9,en;q=0.8")
        .await
        .assert_inertia()
        .equals("locale", "de");
}

#[laravel::test]
async fn a_chosen_locale_wins_over_the_browsers_language(app: Application) {
    let response = app.put("/locale").form([("locale", "de")]).await;

    response.assert_redirect().assert_session_has("locale", "de");

    app.get("/admin/forgot-password")
        .with_cookies_from(&response)
        .header("accept-language", "en")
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
