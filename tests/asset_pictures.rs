use app::models::{Asset, User};
use laravel::http::client::{self, Attachment};
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application that's told about an AI service.
fn app_with_ai() -> Application {
    app::testing::configure()
        .with_env("AI_API_URL", "https://ai.example/v1/")
        .with_env("AI_API_KEY", "a-key")
        .with_env("AI_MODEL", "a-model")
        .with_env("SITE_LOCALE", "de")
        .create()
}

async fn picture(app: &Application, user: &User, name: &str) -> laravel::Result<Asset> {
    app.post("/admin/assets")
        .acting_as(user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image(name, 64, 48))
        .await
        .assert_ok();

    Ok(Asset::query().first().await?.unwrap())
}

#[laravel::test(app = app_with_ai)]
async fn a_description_is_suggested_but_not_saved(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let http = client::fake()
        .with(
            "https://ai.example/*",
            json!({ "choices": [{ "message": { "content": "\"Ein roter Ballon\n am Himmel.\"" } }] }),
        )
        .prevent_stray_requests();
    let user = User::factory().create().await?;
    let asset = picture(&app, &user, "photo.png").await?;

    app.get(format!("/admin/assets/{}/edit", asset.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("suggestions", true);

    app.post(format!("/admin/assets/{}/alt-text", asset.id))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("alt", "Ein roter Ballon am Himmel.");

    http.assert_sent(|request| {
        let content = &request.data()["messages"][0]["content"];

        request.url() == "https://ai.example/v1/chat/completions"
            && request.has_header("authorization", "Bearer a-key")
            && request.data()["model"] == "a-model"
            && content[0]["text"].as_str().is_some_and(|task| task.contains("German"))
            && content[1]["image_url"]["url"]
                .as_str()
                .is_some_and(|url| url.starts_with("data:image/jpeg;base64,"))
    });

    // The editor decides whether the suggestion is kept.
    assert_eq!(Asset::find(asset.id).await?.unwrap().alt, None);

    Ok(())
}

#[laravel::test(app = app_with_ai)]
async fn a_service_that_fails_is_reported(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let _http = client::fake()
        .with(
            "https://ai.example/*",
            client::response().status(500).json(json!({ "error": "down" })),
        )
        .prevent_stray_requests();
    let user = User::factory().create().await?;
    let asset = picture(&app, &user, "photo.png").await?;

    app.post(format!("/admin/assets/{}/alt-text", asset.id))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_json_path("errors.alt.0", "assets.alt.suggest.rejected");

    Ok(())
}

#[laravel::test(app = app_with_ai)]
async fn only_pictures_with_copies_are_described(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;
    let drawing = Asset::factory()
        .state(|asset, _| asset.mime("image/svg+xml").path("uploads/drawing.svg"))
        .create()
        .await?;

    app.get(format!("/admin/assets/{}/edit", drawing.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("suggestions", false);

    app.post(format!("/admin/assets/{}/alt-text", drawing.id))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_not_found();

    app.post(format!("/admin/assets/{}/alt-text", drawing.id))
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn nothing_is_suggested_without_a_service(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;
    let asset = picture(&app, &user, "photo.png").await?;

    app.get(format!("/admin/assets/{}/edit", asset.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("suggestions", false);

    app.post(format!("/admin/assets/{}/alt-text", asset.id))
        .acting_as(&user)
        .header("accept", "application/json")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_older_picture_is_measured_when_its_opened(app: Application) -> laravel::Result<()> {
    let _files = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let user = User::factory().create().await?;
    let mut asset = picture(&app, &user, "photo.png").await?;

    // Pictures uploaded before dimensions were kept have none.
    asset.update().width(None::<i32>).height(None::<i32>).await?;

    app.get(format!("/admin/assets/{}/edit", asset.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("asset.width", 64)
        .equals("asset.height", 48)
        .equals("asset.croppable", true);

    Ok(())
}
