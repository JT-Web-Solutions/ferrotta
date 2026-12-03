use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::User;
use app::settings::Settings;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because these tests save settings.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "logo-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("roles")).unwrap();
    std::fs::write(
        folder.join("roles/editor.yaml"),
        "title: Editor\npermissions: [entries]\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

#[laravel::test(app = app_with_own_content)]
async fn a_logo_is_uploaded_replaced_and_removed(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let admin = User::factory().create().await?;
    let upload = |file: Attachment| app.post("/admin/settings/logo").acting_as(&admin).attach("file", file);

    app.get("/admin/login")
        .await
        .assert_inertia()
        .equals("logo", json!(null));

    upload(Attachment::fake_image("logo.png", 120, 40))
        .await
        .assert_session_has("status", "settings.logo.updated");

    let first = Settings::load().await?.logo.unwrap();

    assert!(first.starts_with("branding/"));
    disk.assert_exists(&first).await;

    // The sign-in page shows the logo to people who aren't signed in.
    app.get("/admin/login")
        .await
        .assert_inertia()
        .equals("logo", disk.url(&first).await?.as_str());

    let drawing =
        r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script><rect width="4" height="4"/></svg>"#;

    upload(Attachment::from_data(drawing, "logo.svg")).await;

    let second = Settings::load().await?.logo.unwrap();

    assert!(second.ends_with(".svg"));
    disk.assert_missing(&first).await;
    assert!(
        !String::from_utf8(disk.get(&second).await?.to_vec())
            .unwrap()
            .contains("script")
    );

    app.delete("/admin/settings/logo")
        .acting_as(&admin)
        .await
        .assert_session_has("status", "settings.logo.removed");

    assert_eq!(Settings::load().await?.logo, None);
    disk.assert_missing(&second).await;

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_logo_is_a_small_picture_and_only_the_settings_change_it(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;

    for (file, problem) in [
        (Attachment::from_data("%PDF-1.4", "logo.pdf"), "validation.image"),
        (
            Attachment::from_data(vec![0; 2 * 1024 * 1024 + 1], "logo.png"),
            "validation.logo_too_large",
        ),
    ] {
        app.post("/admin/settings/logo")
            .acting_as(&admin)
            .header("x-inertia", "true")
            .attach("file", file)
            .await
            .assert_invalid_messages(&[("file", problem)]);
    }

    app.post("/admin/settings/logo")
        .acting_as(&editor)
        .attach("file", Attachment::fake_image("logo.png", 120, 40))
        .await
        .assert_forbidden();

    assert_eq!(Settings::load().await?.logo, None);

    Ok(())
}
