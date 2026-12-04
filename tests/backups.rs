use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::backups;
use app::models::User;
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
    for name in ["crust-2026-01-01-030000.tar.gz", "crust-2026-01-02-030000.tar.gz"] {
        std::fs::create_dir_all(backups::folder())?;
        std::fs::write(backups::folder().join(name), "old")?;
    }

    app.command("backup:create --without-files --keep 2")
        .await
        .assert_successful();

    let kept = backups::all()?;

    assert_eq!(kept.len(), 2);
    assert!(kept[1].ends_with("crust-2026-01-02-030000.tar.gz"));

    app.command("backup:restore missing.tar.gz --force")
        .await
        .assert_failed();

    Ok(())
}
