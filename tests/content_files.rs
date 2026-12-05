use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::content_files;
use app::models::User;
use app::navigation::Navigation;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application that keeps its structure in the database, next to a content folder of its
/// own that holds one collection.
fn app_with_structure_in_database() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "content-files-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let pages = folder.join("collections/pages.yaml");

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(pages.parent().unwrap()).unwrap();
    std::fs::write(pages, "title: Pages\nroute: /{slug}\n").unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .with_env("CONTENT_STORE", "database")
        .create()
}

#[laravel::test(app = app_with_structure_in_database)]
async fn the_content_folder_is_brought_into_the_database_once(app: Application) -> laravel::Result<()> {
    assert!(Collection::find("pages").await?.is_none());

    app.command("content:import").await.assert_successful();

    assert!(Collection::find("pages").await?.is_some());
    assert_eq!(Collection::all().await?.len(), 1);

    // What was deleted in the admin stays deleted, although the folder still holds its file.
    content_files::remove("collections/pages.yaml").await?;
    app.command("content:import").await.assert_successful();

    assert!(Collection::find("pages").await?.is_none());

    Ok(())
}

#[laravel::test(app = app_with_structure_in_database)]
async fn what_the_admin_saves_is_kept_in_the_database(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main menu" } }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "navigation.created");

    assert!(Navigation::find("main").await?.is_some());
    assert!(!content_files::folder("navigation/main.yaml").exists());
    app.assert_database_has("content_files", json!({ "path": "navigation/main.yaml" }))
        .await;
    app.assert_database_has(
        "activities",
        json!({ "action": "created", "kind": "menu", "subject": "main" }),
    )
    .await;

    app.delete("/admin/navigation/main").acting_as(&user).await;

    assert!(Navigation::find("main").await?.is_none());
    assert!(Navigation::all().await?.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_structure_in_database)]
async fn the_content_folder_replaces_the_database_when_asked_to(app: Application) -> laravel::Result<()> {
    app.command("content:import").await.assert_successful();

    content_files::write("collections/pages.yaml", "title: Changed\nroute: /{slug}\n").await?;
    app.command("content:import").await.assert_successful();

    assert_eq!(
        content_files::read("collections/pages.yaml").await?.as_deref(),
        Some("title: Changed\nroute: /{slug}\n")
    );

    app.command("content:import --overwrite").await.assert_successful();

    assert_eq!(
        content_files::read("collections/pages.yaml").await?.as_deref(),
        Some("title: Pages\nroute: /{slug}\n")
    );

    content_files::remove("collections/pages.yaml").await?;
    app.command("content:import --overwrite").await.assert_successful();

    assert!(Collection::find("pages").await?.is_some());

    Ok(())
}
