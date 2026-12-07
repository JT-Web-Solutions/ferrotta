use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use app::navigation::Navigation;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test and holds what a fresh installation
/// has: the `pages` collection the repository ships.
fn fresh_installation() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "setup-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::copy(
        concat!(env!("CARGO_MANIFEST_DIR"), "/content/collections/pages.yaml"),
        folder.join("collections/pages.yaml"),
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

fn first_user(example_website: bool) -> serde_json::Value {
    json!({
        "name": "Ada Lovelace",
        "email": "ada@example.com",
        "password": "correct horse battery",
        "password_confirmation": "correct horse battery",
        "example_website": example_website,
    })
}

#[laravel::test]
async fn an_installation_without_users_asks_for_its_first_one(app: Application) -> laravel::Result<()> {
    app.get("/admin/login").await.assert_redirect_to("/admin/setup");
    app.get("/admin/setup").await.assert_inertia().component("Admin/Setup");

    app.post("/admin/setup")
        .json(json!({
            "name": " Ada Lovelace ",
            "email": "Ada@Example.com",
            "password": "correct horse battery",
            "password_confirmation": "correct horse battery",
        }))
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated();

    let user = User::query().first().await?.expect("the first user");

    assert_eq!(user.name, "Ada Lovelace");
    assert_eq!(user.email, "ada@example.com");
    assert_eq!(user.role, app::roles::ADMIN);
    assert!(!Entry::query().exists().await?);

    Ok(())
}

#[laravel::test(app = fresh_installation)]
async fn the_first_user_can_start_with_an_example_website(app: Application) -> laravel::Result<()> {
    app.post("/admin/setup")
        .json(first_user(true))
        .await
        .assert_redirect_to("/admin");

    assert_eq!(Entry::query().filter(Entry::published.eq(true)).count().await?, 4);

    let menu = |handle: &'static str| async move {
        Navigation::find(handle)
            .await
            .map(|menu| menu.map(|menu| menu.items.len()))
    };

    assert_eq!(menu("main").await?, Some(2));
    assert_eq!(menu("footer").await?, Some(2));

    app.get("/")
        .await
        .assert_ok()
        .assert_see("It works.")
        .assert_see("href=\"/about\"")
        .assert_see("href=\"/imprint\"");
    app.get("/privacy").await.assert_ok().assert_see("Privacy");

    Ok(())
}

#[laravel::test(app = fresh_installation)]
async fn an_installation_with_entries_gets_no_example_website(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| entry.collection("pages").slug("mine").title("Mine"))
        .create()
        .await?;

    app.post("/admin/setup")
        .json(first_user(true))
        .await
        .assert_redirect_to("/admin");

    assert_eq!(Entry::query().count().await?, 1);
    assert!(Navigation::find("main").await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_first_user_needs_a_name_an_address_and_a_confirmed_password(app: Application) -> laravel::Result<()> {
    app.post("/admin/setup")
        .json(json!({ "email": "nobody", "password": "correct horse battery", "password_confirmation": "other" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["name", "email", "password"]);

    assert!(!User::query().exists().await?);

    Ok(())
}

#[laravel::test]
async fn an_installation_with_users_takes_no_first_user(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/admin/login").await.assert_inertia().component("Admin/Login");
    app.get("/admin/setup").await.assert_not_found();
    app.post("/admin/setup")
        .json(json!({
            "name": "Mallory",
            "email": "mallory@example.com",
            "password": "correct horse battery",
            "password_confirmation": "correct horse battery",
        }))
        .await
        .assert_not_found();

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
