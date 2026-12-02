use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_documentation_is_available_in_the_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/docs/entries").await.assert_redirect_to("/admin/login");

    // German pages don't exist yet, so English answers.
    app.get("/admin/docs/entries")
        .acting_as(&user)
        .header("accept-language", "de")
        .await
        .assert_ok()
        .assert_json_path("page", "entries")
        .assert_json_path("locale", "en")
        .assert_see("# Entries");

    app.get("/admin/docs/missing").acting_as(&user).await.assert_not_found();
    app.get("/admin/docs/..%2FREADME")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
