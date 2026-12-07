use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_documentation_is_available_in_the_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/docs/entries").await.assert_redirect_to("/admin/login");

    app.get("/admin/docs/entries")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("page", "entries")
        .assert_see("# Entries");

    app.get("/admin/docs/missing").acting_as(&user).await.assert_not_found();
    app.get("/admin/docs/..%2FREADME")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_documentation_follows_the_admins_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/docs/entries")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_ok()
        .assert_json_path("locale", "de")
        .assert_see("# Einträge");

    app.get("/admin/docs/entries")
        .acting_as(&user)
        .with_session(json!({ "locale": "fr" }))
        .await
        .assert_ok()
        .assert_json_path("locale", "en")
        .assert_see("# Entries");

    Ok(())
}

#[laravel::test]
async fn every_page_is_translated_into_german(_app: Application) -> laravel::Result<()> {
    let docs = laravel::config().app.base_path.join("docs");

    for page in std::fs::read_dir(docs.join("en"))? {
        let name = page?.file_name();

        assert!(docs.join("de").join(&name).is_file(), "docs/de/{name:?} is missing");
    }

    Ok(())
}

#[laravel::test]
async fn the_documentation_can_be_searched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/docs?search=focal")
        .await
        .assert_redirect_to("/admin/login");

    // A section has to contain every word, in any case, and a heading counts for more than text.
    app.get("/admin/docs?search=FOCAL%20point")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("0.page", "assets")
        .assert_json_path("0.title", "Assets")
        .assert_json_path("0.heading", "Set a picture's focal point")
        .assert_json_path("0.anchor", "set-a-pictures-focal-point");

    app.get("/admin/docs?search=Fokuspunkt")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_ok()
        .assert_json_path("0.page", "assets");

    app.get("/admin/docs?search=focal%20xyzzy")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(0);

    app.get("/admin/docs")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(0);

    Ok(())
}
