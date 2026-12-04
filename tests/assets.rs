use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Asset, Entry, User};
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because some of these tests write
/// containers. Its only collection has an image field and pages on the site.
fn app_with_own_content() -> ApplicationBuilder {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "assets-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(
        folder.join("collections/stories.yaml"),
        "title: Stories\nroute: /stories/{slug}\nfields:\n  - handle: cover\n    type: image\n",
    )
    .unwrap();

    app::testing::configure().with_env("CONTENT_PATH", folder.to_str().unwrap())
}

fn app_with_pictures() -> Application {
    app_with_own_content().create()
}

fn app_with_small_uploads() -> Application {
    app_with_own_content().with_env("ASSETS_MAX_UPLOAD_MB", "1").create()
}

async fn upload(
    app: &Application,
    user: &User,
    file: Attachment,
    fields: &[(&str, &str)],
) -> laravel::testing::TestResponse {
    app.post("/admin/assets")
        .acting_as(user)
        .header("accept", "application/json")
        .attach("file", file)
        .form(fields)
        .await
}

#[laravel::test]
async fn files_can_be_uploaded_to_the_library(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    upload(&app, &user, Attachment::fake_image("Team photo.png", 64, 48), &[])
        .await
        .assert_ok()
        .assert_json_path("name", "Team photo.png")
        .assert_json_path("mime", "image/png")
        .assert_json_path("container", "main")
        .assert_json_path("folder", "")
        .assert_json_path("image", true);

    let asset = Asset::query().first().await?.unwrap();

    assert!(asset.path.starts_with("uploads/"), "{}", asset.path);
    disk.assert_exists(&asset.path).await;

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Assets/Index")
        .equals("container", "main")
        .equals("assets.data.0.name", "Team photo.png")
        .equals("assets.total", 1);

    Ok(())
}

#[laravel::test]
async fn only_known_types_from_signed_in_users_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/assets")
        .attach("file", Attachment::fake_image("photo.png", 64, 48))
        .await
        .assert_redirect_to("/admin/login");

    upload(
        &app,
        &user,
        Attachment::from_data("<script>alert(1)</script>", "page.html"),
        &[],
    )
    .await
    .assert_unprocessable()
    .assert_json_path("errors.file.0", "validation.asset_type");

    upload(
        &app,
        &user,
        Attachment::from_data("%PDF-1.4\n%%EOF\n", "Price list.pdf"),
        &[],
    )
    .await
    .assert_ok()
    .assert_json_path("mime", "application/pdf")
    .assert_json_path("image", false);

    let mut film = b"\0\0\0\x18ftypmp42\0\0\0\0mp42isom".to_vec();
    film.extend([0; 64]);

    upload(&app, &user, Attachment::from_data(film, "Tour.mp4"), &[])
        .await
        .assert_ok()
        .assert_json_path("mime", "video/mp4")
        .assert_json_path("video", true);

    assert_eq!(Asset::query().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn an_svg_is_cleaned_before_it_is_stored(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;
    let picture = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2"><script>alert(1)</script><circle r="1" onclick="alert(2)"/></svg>"#;

    upload(&app, &user, Attachment::from_data(picture, "Logo.svg"), &[])
        .await
        .assert_ok()
        .assert_json_path("mime", "image/svg+xml")
        .assert_json_path("image", true);

    let asset = Asset::query().first().await?.unwrap();
    let stored = String::from_utf8(disk.get(&asset.path).await?.to_vec()).unwrap();

    assert!(stored.contains("<circle"), "{stored}");
    assert!(!stored.contains("script") && !stored.contains("onclick"), "{stored}");

    upload(&app, &user, Attachment::from_data("not a picture", "Fake.svg"), &[])
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "validation.asset_type");

    Ok(())
}

#[laravel::test]
async fn an_image_field_takes_pictures_only(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    upload(
        &app,
        &user,
        Attachment::from_data("%PDF-1.4\n%%EOF\n", "Price list.pdf"),
        &[("only", "image")],
    )
    .await
    .assert_unprocessable()
    .assert_json_path("errors.file.0", "validation.image");

    upload(
        &app,
        &user,
        Attachment::fake_image("photo.png", 64, 48),
        &[("only", "image")],
    )
    .await
    .assert_ok();

    Ok(())
}

#[laravel::test(app = app_with_small_uploads)]
async fn the_largest_upload_is_configurable(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    upload(&app, &user, Attachment::fake("big.pdf", 1500), &[])
        .await
        .assert_unprocessable()
        .assert_json_path("errors.file.0", "validation.asset_too_large");

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("max_upload_mb", 1);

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

    let pdf = Asset::factory()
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

    // A field that already holds an asset looks it up by its id.
    app.get(format!("/admin/asset-options?ids={}", pdf.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.name", "Summer prices.pdf");

    Ok(())
}

#[laravel::test]
async fn an_asset_can_be_renamed_described_and_tagged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let asset = Asset::factory().create().await?;
    let other = Asset::factory().create().await?;
    let many: Vec<String> = (0..21).map(|number| format!("tag {number}")).collect();

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "", "alt": "x".repeat(300), "folder": "Nowhere", "tags": many }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[
            ("name", "validation.required"),
            ("alt", "validation.too_long"),
            ("folder", "validation.folder_missing"),
            ("tags", "validation.tags"),
        ]);

    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({
            "name": "Team",
            "alt": "Five people in front of the office",
            "tags": ["People", " people ", "Office"],
        }))
        .await
        .assert_session_has("status", "assets.updated");

    let asset = Asset::find(asset.id).await?.unwrap();

    assert_eq!(asset.name, "Team");
    assert_eq!(asset.alt.as_deref(), Some("Five people in front of the office"));
    assert_eq!(asset.tags.0, ["People", "Office"]);

    app.get("/admin/assets?tag=Office")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tags", json!(["Office", "People"]))
        .equals("tag", "Office")
        .equals("assets.total", 1)
        .equals("assets.data.0.id", asset.id);

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("assets.total", 2);

    let _ = other;

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn an_asset_knows_the_entries_that_show_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let asset = Asset::factory().create().await?;
    let id = asset.id;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .title("With picture")
                .data(json!({ "cover": id }))
        })
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| entry.collection("stories").title("Without"))
        .create()
        .await?;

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

    upload(&app, &user, Attachment::fake_image("photo.png", 64, 48), &[]).await;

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
    let id = asset.id;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("stories")
                .slug("door")
                .published(true)
                .data(json!({ "cover": id }))
        })
        .create()
        .await?;
    // An entry saved before the asset library existed holds the file's path.
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("stories")
                .slug("window")
                .published(true)
                .data(json!({ "cover": "uploads/window.png" }))
        })
        .create()
        .await?;

    app.get("/stories/door")
        .await
        .assert_ok()
        .assert_see_html("alt=\"A red door\"")
        // The stock template shows a smaller copy of the picture.
        .assert_see(&format!("/img/{}/", asset.id));

    let drawn = app::pages::draw("/stories/door", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/cover/id"), Some(&json!(asset.id)));
    assert_eq!(drawn.data.pointer("/entry/cover/alt"), Some(&json!("A red door")));

    app.get("/stories/window")
        .await
        .assert_ok()
        .assert_see("uploads/window.png");

    Ok(())
}

#[laravel::test(app = app_with_pictures)]
async fn a_file_is_replaced_by_another_of_its_type(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let _kept = storage::fake("local")?;
    let user = User::factory().create().await?;

    upload(&app, &user, Attachment::fake_image("photo.png", 64, 48), &[]).await;

    let asset = Asset::query().first().await?.unwrap();
    let before = asset.variant().unwrap();
    let replace = |file: Attachment| {
        app.post(format!("/admin/assets/{}/file", asset.id))
            .acting_as(&user)
            .attach("file", file)
    };

    replace(Attachment::from_data("%PDF-1.4\n%%EOF\n", "other.pdf"))
        .await
        .assert_invalid(&["file"]);

    replace(Attachment::fake_image("larger.png", 100, 80))
        .await
        .assert_session_has("status", "assets.replaced");

    let replaced = Asset::find(asset.id).await?.unwrap();

    // The file lives where it did, and the copies made of it get new addresses.
    assert_eq!(replaced.path, asset.path);
    assert_eq!((replaced.width, replaced.height), (Some(100), Some(80)));
    assert_ne!(replaced.variant().unwrap().name(), before.name());
    disk.assert_exists(&asset.path).await;

    Ok(())
}
