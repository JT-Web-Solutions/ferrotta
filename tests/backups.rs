use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::backups;
use app::models::{Entry, User};
use laravel::testing::prelude::*;

/// An application whose content folder and backups belong to one test.
fn app_with_backups() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "backups-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let pages = folder.join("content/collections/pages.yaml");

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(pages.parent().unwrap()).unwrap();
    std::fs::write(pages, "title: Pages\nroute: /{slug}\n").unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.join("content").to_str().unwrap())
        .with_env("BACKUP_PATH", folder.join("backups").to_str().unwrap())
        .create()
}

#[laravel::test(app = app_with_backups)]
async fn a_backup_holds_the_database_and_the_content(app: Application) -> laravel::Result<()> {
    // Only SQLite's single file can be backed up; the suite also runs against other databases.
    if !backups::are_possible() {
        return Ok(());
    }

    User::factory().create().await?;

    app.command("backup:list").await.assert_successful();
    assert!(backups::all()?.is_empty());

    app.command("backup:create --without-files").await.assert_successful();

    let made = backups::all()?;
    let pages = backups::folder()
        .with_file_name("content")
        .join("collections/pages.yaml");

    assert_eq!(made.len(), 1);

    let unpacked = backups::folder().join("unpacked");

    tar::Archive::new(flate2::read::GzDecoder::new(std::fs::File::open(&made[0])?)).unpack(&unpacked)?;
    assert!(std::fs::metadata(unpacked.join("database.sqlite"))?.len() > 0);
    assert_eq!(
        std::fs::read_to_string(unpacked.join("content/collections/pages.yaml"))?,
        std::fs::read_to_string(&pages)?
    );

    // Restoring brings back what was changed since.
    std::fs::write(&pages, "title: Changed\n")?;
    app.command("backup:restore --force").await.assert_successful();
    assert!(std::fs::read_to_string(&pages)?.contains("title: Pages"));

    Ok(())
}

#[laravel::test(app = app_with_backups)]
async fn old_backups_make_room_for_new_ones(app: Application) -> laravel::Result<()> {
    // Only SQLite's single file can be backed up; the suite also runs against other databases.
    if !backups::are_possible() {
        return Ok(());
    }

    for name in ["ferrotta-2026-01-01-030000.tar.gz", "ferrotta-2026-01-02-030000.tar.gz"] {
        std::fs::create_dir_all(backups::folder())?;
        std::fs::write(backups::folder().join(name), "old")?;
    }

    app.command("backup:create --without-files --keep 2")
        .await
        .assert_successful();

    let kept = backups::all()?;

    assert_eq!(kept.len(), 2);
    assert!(kept[1].ends_with("ferrotta-2026-01-02-030000.tar.gz"));

    app.command("backup:restore missing.tar.gz --force")
        .await
        .assert_failed();

    Ok(())
}

/// An application with a database file of its own that tests write to for real, since a backup
/// holds what the file holds, and a restore replaces it.
fn app_with_own_database() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "backups-own-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let pages = folder.join("content/collections/pages.yaml");

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(pages.parent().unwrap()).unwrap();
    std::fs::write(pages, "title: Pages\nroute: /{slug}\n").unwrap();

    app::testing::committing()
        .with_env(
            "DATABASE_URL",
            format!("sqlite://{}?mode=rwc", folder.join("database.sqlite").display()),
        )
        .with_env("CONTENT_PATH", folder.join("content").to_str().unwrap())
        .with_env("BACKUP_PATH", folder.join("backups").to_str().unwrap())
        .create()
}

#[laravel::test(app = app_with_own_database)]
async fn backups_are_made_downloaded_restored_and_deleted_in_the_admin(app: Application) -> laravel::Result<()> {
    app.command("migrate").await.assert_successful();

    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.title("As it was"))
        .create()
        .await?;
    let pages = backups::folder()
        .with_file_name("content")
        .join("collections/pages.yaml");

    app.post("/admin/settings/backups")
        .acting_as(&user)
        .json(serde_json::json!({ "files": false }))
        .await
        .assert_session_has("status", "settings.backups.created");

    let made = backups::all()?;
    let name = made[0].file_name().unwrap().to_str().unwrap().to_owned();

    app.get("/admin/settings/backups")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/Backups")
        .equals("backups.0.name", name.as_str())
        .missing("backups.1");

    app.get(format!("/admin/settings/backups/{name}"))
        .acting_as(&user)
        .await
        .assert_ok();
    app.get("/admin/settings/backups/..%2F..%2F.env")
        .acting_as(&user)
        .await
        .assert_not_found();

    // What was changed and added since the backup goes back to how it was.
    Entry::find(entry.id)
        .await?
        .unwrap()
        .update()
        .title("Changed since")
        .await?;
    let added = Entry::factory().create().await?;
    std::fs::write(&pages, "title: Changed\n")?;

    app.post(format!("/admin/settings/backups/{name}/restoration"))
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.backups.restored");

    assert_eq!(Entry::find(entry.id).await?.unwrap().title, "As it was");
    assert!(Entry::find(added.id).await?.is_none());
    assert!(std::fs::read_to_string(&pages)?.contains("title: Pages"));

    // The database is the same file as before, so restoring works a second time too.
    app.post(format!("/admin/settings/backups/{name}/restoration"))
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.backups.restored");

    app.delete(format!("/admin/settings/backups/{name}"))
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.backups.deleted");

    assert!(backups::all()?.is_empty());

    Ok(())
}
