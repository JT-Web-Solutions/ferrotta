use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Asset, AssetFolder, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because that test writes containers.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "asset-containers-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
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
async fn files_are_sorted_into_folders(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let create = |parent: &'static str, name: &'static str| {
        app.post("/admin/asset-folders")
            .acting_as(&user)
            .header("x-inertia", "true")
            .json(json!({ "container": "main", "parent": parent, "name": name }))
    };

    create("", "Team")
        .await
        .assert_session_has("status", "assets.folders.created");
    create("Team", "2026")
        .await
        .assert_session_has("status", "assets.folders.created");
    create("", "Team")
        .await
        .assert_invalid_messages(&[("name", "validation.folder_taken")]);
    create("", "a/b")
        .await
        .assert_invalid_messages(&[("name", "validation.folder_name")]);

    upload(&app, &user, Attachment::fake_image("root.png", 8, 8), &[]).await;
    upload(
        &app,
        &user,
        Attachment::fake_image("party.png", 8, 8),
        &[("folder", "Team/2026")],
    )
    .await
    .assert_ok()
    .assert_json_path("folder", "Team/2026");
    upload(
        &app,
        &user,
        Attachment::fake_image("lost.png", 8, 8),
        &[("folder", "Nowhere")],
    )
    .await
    .assert_unprocessable()
    .assert_json_path("errors.folder.0", "validation.folder_missing");

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("folders.0.name", "Team")
        .missing("folders.1")
        .equals("assets.total", 1)
        .equals("assets.data.0.name", "root.png");

    app.get("/admin/assets?folder=Team/2026")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("folder.path", "Team/2026")
        .equals("assets.total", 1)
        .equals("assets.data.0.name", "party.png");

    app.get("/admin/assets?folder=Nowhere")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn a_folder_can_be_renamed_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    AssetFolder::ensure("main", "Team/2026").await?;

    let asset = Asset::factory()
        .state(|asset, _| asset.folder("Team/2026"))
        .create()
        .await?;
    let team = AssetFolder::query()
        .filter(AssetFolder::path.eq("Team"))
        .first()
        .await?
        .unwrap();

    app.delete(format!("/admin/asset-folders/{}", team.id))
        .acting_as(&user)
        .await
        .assert_session_has("status", "assets.folders.not_empty");

    app.put(format!("/admin/asset-folders/{}", team.id))
        .acting_as(&user)
        .json(json!({ "name": "People" }))
        .await
        .assert_session_has("status", "assets.folders.updated");

    // What's inside a folder comes along when it's renamed.
    assert_eq!(Asset::find(asset.id).await?.unwrap().folder, "People/2026");

    let year = AssetFolder::query()
        .filter(AssetFolder::path.eq("People/2026"))
        .first()
        .await?
        .unwrap();

    // Moving the file out leaves the folder empty.
    app.put(format!("/admin/assets/{}", asset.id))
        .acting_as(&user)
        .json(json!({ "name": "Party", "folder": "People" }))
        .await
        .assert_session_has("status", "assets.updated");

    app.delete(format!("/admin/asset-folders/{}", year.id))
        .acting_as(&user)
        .await
        .assert_session_has("status", "assets.folders.deleted");

    assert_eq!(AssetFolder::query().count().await?, 1);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn files_can_live_in_containers_of_their_own(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let save = |form: serde_json::Value| {
        app.post("/admin/asset-containers")
            .acting_as(&user)
            .header("x-inertia", "true")
            .json(form)
    };

    save(json!({ "handle": "Press Kit", "title": { "en": "" }, "disk": "nowhere", "path": "../etc" }))
        .await
        .assert_invalid_messages(&[
            ("handle", "validation.navigation_handle"),
            ("title.en", "validation.required"),
            ("disk", "validation.container_disk"),
            ("path", "validation.container_path"),
        ]);

    // The main container keeps its files in `uploads`, which no other container may share.
    save(json!({ "handle": "press", "title": { "en": "Press" }, "disk": "public", "path": "uploads/press" }))
        .await
        .assert_invalid_messages(&[("path", "validation.container_path_taken")]);

    save(json!({ "handle": "press", "title": { "en": "Press", "de": "Presse" }, "disk": "public", "path": "press" }))
        .await
        .assert_session_has("status", "assets.containers.created");

    save(json!({ "handle": "press", "title": { "en": "Again" }, "disk": "public", "path": "again" }))
        .await
        .assert_invalid_messages(&[("handle", "validation.container_taken")]);

    upload(
        &app,
        &user,
        Attachment::fake_image("logo.png", 8, 8),
        &[("container", "press")],
    )
    .await
    .assert_ok()
    .assert_json_path("container", "press");

    let asset = Asset::query().first().await?.unwrap();

    assert!(asset.path.starts_with("press/"), "{}", asset.path);
    disk.assert_exists(&asset.path).await;

    app.get("/admin/assets?container=press")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("containers.1.title", "Press")
        .equals("assets.total", 1);

    app.get("/admin/assets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("assets.total", 0);

    // The files stay where they are, so a container that holds some can't move or go.
    app.put("/admin/asset-containers/press")
        .acting_as(&user)
        .header("x-inertia", "true")
        .json(json!({ "title": { "en": "Press" }, "disk": "public", "path": "elsewhere" }))
        .await
        .assert_invalid_messages(&[("disk", "validation.container_in_use")]);

    app.delete("/admin/asset-containers/press")
        .acting_as(&user)
        .await
        .assert_session_has("status", "assets.containers.not_empty");

    app.delete(format!("/admin/assets/{}", asset.id)).acting_as(&user).await;

    app.put("/admin/asset-containers/press")
        .acting_as(&user)
        .json(json!({ "title": { "en": "Press kit" }, "disk": "public", "path": "kit" }))
        .await
        .assert_session_has("status", "assets.containers.updated");

    app.get("/admin/asset-containers/press/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/AssetContainers/Edit")
        .equals("container.path", "kit")
        .equals("container.main", false);

    app.delete("/admin/asset-containers/press")
        .acting_as(&user)
        .await
        .assert_session_has("status", "assets.containers.deleted");

    // The main container always exists.
    app.delete("/admin/asset-containers/main")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_private_container_keeps_its_files_from_visitors(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let kept = storage::fake("local")?;
    let user = User::factory().create().await?;

    app.post("/admin/asset-containers")
        .acting_as(&user)
        .json(json!({ "handle": "contracts", "title": { "en": "Contracts" }, "path": "form-uploads", "private": true }))
        .await
        .assert_invalid(&["path"]);

    app.post("/admin/asset-containers")
        .acting_as(&user)
        .json(json!({ "handle": "contracts", "title": { "en": "Contracts" }, "path": "contracts", "private": true }))
        .await
        .assert_session_has("status", "assets.containers.created");

    upload(
        &app,
        &user,
        Attachment::fake_image("signed.png", 8, 8),
        &[("container", "contracts")],
    )
    .await
    .assert_ok()
    .assert_json_path("private", true);

    let asset = Asset::query().first().await?.unwrap();
    let file = format!("/admin/assets/{}/file", asset.id);

    kept.assert_exists(&asset.path).await;

    // The file opens for someone who is signed in, and for nobody else.
    app.get(&file).acting_as(&user).await.assert_ok();
    app.get(&file).await.assert_redirect();

    let shared = app::assets::shared_url(asset.id)?;
    let path = &shared[shared.find("/files/").unwrap()..];

    app.get(path).await.assert_ok();
    app.get(format!("{path}0")).await.assert_not_found();

    app.travel(8.days());
    app.get(path).await.assert_not_found();

    Ok(())
}
