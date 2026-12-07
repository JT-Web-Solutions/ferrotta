use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use app::navigation::Navigation;
use app::settings::Settings;
use app::websites::Website;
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
    std::fs::create_dir_all(folder.join("forms")).unwrap();

    for file in ["collections/pages.yaml", "forms/contact.yaml"] {
        std::fs::copy(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content").join(file),
            folder.join(file),
        )
        .unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

fn first_user(example_website: bool) -> serde_json::Value {
    first_user_in("en", example_website)
}

fn first_user_in(language: &str, example_website: bool) -> serde_json::Value {
    json!({
        "language": language,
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

    assert_eq!(Entry::query().filter(Entry::published.eq(true)).count().await?, 5);

    let menu = |handle: &'static str| async move {
        Navigation::find(handle)
            .await
            .map(|menu| menu.map(|menu| menu.items.len()))
    };

    assert_eq!(menu("main").await?, Some(3));
    assert_eq!(menu("footer").await?, Some(2));

    app.get("/")
        .await
        .assert_ok()
        .assert_see("It works.")
        .assert_see("href=\"/about\"")
        .assert_see("href=\"/imprint\"");
    app.get("/privacy").await.assert_ok().assert_see("Privacy");
    app.get("/contact")
        .await
        .assert_ok()
        .assert_see("name=\"data[message]\"");

    Ok(())
}

#[laravel::test(app = fresh_installation)]
async fn the_chosen_language_is_the_admins_and_the_websites(app: Application) -> laravel::Result<()> {
    app.get("/admin/setup").await.assert_inertia().equals("locale", "en");

    app.post("/admin/setup")
        .json(first_user_in("de", true))
        .await
        .assert_redirect_to("/admin");

    assert_eq!(Settings::load().await?.language.as_deref(), Some("de"));
    assert_eq!(Website::all().await?[0].lang, "de");

    // Someone who never chose a language gets the installation's, whatever their browser says.
    app.get("/admin/login")
        .header("accept-language", "en")
        .await
        .assert_inertia()
        .equals("locale", "de");

    app.get("/").await.assert_ok().assert_see("Es läuft.");
    app.get("/impressum").await.assert_ok();

    Ok(())
}

#[laravel::test(app = fresh_installation)]
async fn an_unknown_language_is_refused(app: Application) -> laravel::Result<()> {
    app.post("/admin/setup")
        .json(first_user_in("fr", false))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["language"]);

    assert!(!User::query().exists().await?);

    Ok(())
}

#[laravel::test(app = fresh_installation)]
async fn menus_left_from_an_earlier_database_make_way(app: Application) -> laravel::Result<()> {
    let save = |handle: &'static str, items: &'static str| async move {
        Navigation::parse(handle, &format!("title: Old\nitems:\n{items}"))
            .map_err(laravel::Error::msg)?
            .save()
            .await
    };

    save("main", "- entry: 149\n- entry: 139\n").await?;
    save("footer", "- url: /contact\n  title: Contact\n").await?;

    app.post("/admin/setup")
        .json(first_user(true))
        .await
        .assert_redirect_to("/admin");

    app.get("/").await.assert_ok().assert_see("href=\"/about\"");

    // A menu that leads somewhere of its own is somebody's work.
    let footer = Navigation::find("footer").await?.expect("the footer");

    assert_eq!(footer.items[0].url.as_deref(), Some("/contact"));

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
