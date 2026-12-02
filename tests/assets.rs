use std::path::PathBuf;

use app::models::{Asset, Entry, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose only collection has an image field and pages on the site.
fn app_with_pictures() -> Application {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("assets-{}", std::process::id()));

    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(
        folder.join("collections/stories.yaml"),
        "title: Stories\nroute: /stories/{slug}\nfields:\n  - handle: cover\n    type: image\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

#[laravel::test]
async fn files_can_be_uploaded_to_the_library(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/admin/assets")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("Team photo.png", 64, 48))
        .await;

    response
        .assert_ok()
        .assert_json_path("name", "Team photo.png")
        .assert_json_path("mime", "image/png")
        .assert_json_path("image", true);

    let asset = Asset::query().first().await?.unwrap();

    disk.assert_exists(&asset.path).await;

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Assets/Index")
        .equals("assets.data.0.name", "Team photo.png")
        .equals("assets.total", 1);

    Ok(())
}

#[laravel::test]
async fn only_pictures_and_pdfs_from_signed_in_users_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/assets")
        .attach("file", Attachment::fake_image("photo.png", 64, 48))
        .await
        .assert_redirect_to("/admin/login");

    app.post("/admin/assets")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data("<script>alert(1)</script>", "page.html"))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "validation.asset_type");

    app.post("/admin/assets")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::from_data("%PDF-1.4\n%%EOF\n", "Price list.pdf"))
        .await
        .assert_ok()
        .assert_json_path("mime", "application/pdf")
        .assert_json_path("image", false);

    assert_eq!(Asset::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn an_image_uploaded_in_an_entry_joins_the_library(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/admin/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("photo.png", 64, 48))
        .await;

    let asset = Asset::query().first().await?.unwrap();

    assert_eq!(response.json()["path"], json!(asset.path));
    assert_eq!(asset.name, "photo.png");

    Ok(())
}

#[laravel::test]
async fn the_library_can_be_searched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for name in ["Summer.png", "Winter.png"] {
        Asset::factory()
            .state(move |asset, _| asset.name(name))
            .create()
            .await?;
    }

    Asset::factory()
        .state(|asset, _| asset.name("Summer prices.pdf").mime("application/pdf"))
        .create()
        .await?;

    app.get("/admin/assets?search=summer")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("assets.total", 2)
        .equals("search", "summer");

    // An image field only chooses among pictures.
    app.get("/admin/asset-options?search=summer")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.name", "Summer.png");

    Ok(())
}

#[laravel::test]
async fn an_asset_can_be_renamed_and_described(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let asset = Asset::factory().create().await?;

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "", "alt": "x".repeat(300) }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("name", "validation.required"), ("alt", "validation.too_long")]);

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "Team", "alt": "Five people in front of the office" }))
        .await
        .assert_session_has("status", "assets.updated");

    let asset = Asset::find(asset.id).await?.unwrap();

    assert_eq!(asset.name, "Team");
    assert_eq!(asset.alt.as_deref(), Some("Five people in front of the office"));

    Ok(())
}

#[laravel::test]
async fn an_asset_knows_the_entries_that_show_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let asset = Asset::factory().create().await?;
    let path = asset.path.clone();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title("With picture")
                .data(json!({ "cover": path }))
        })
        .create()
        .await?;
    Entry::factory().create().await?;

    app.get(format!("/admin/assets/{}/edit", asset.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Assets/Edit")
        .equals("asset.name", asset.name.as_str())
        .equals("entries.0.title", "With picture")
        .missing("entries.1");

    Ok(())
}

#[laravel::test]
async fn deleting_an_asset_removes_its_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/assets")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("file", Attachment::fake_image("photo.png", 64, 48))
        .await;

    let asset = Asset::query().first().await?.unwrap();

    app.delete(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .await
        .assert_session_has("status", "assets.deleted");

    disk.assert_missing(&asset.path).await;
    assert_eq!(Asset::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn a_picture_brings_its_description_to_the_site(app: Application) -> laravel::Result<()> {
    let asset = Asset::factory()
        .state(|asset, _| asset.alt(Some("A red door".to_owned())))
        .create()
        .await?;
    let path = asset.path.clone();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("door")
                .published(true)
                .data(json!({ "cover": path }))
        })
        .create()
        .await?;

    app.get("/stories/door")
        .await
        .assert_ok()
        .assert_view_has("entry.cover.path", asset.path.as_str())
        .assert_view_has("entry.cover.alt", "A red door")
        .assert_see_html("alt=\"A red door\"");

    Ok(())
}
