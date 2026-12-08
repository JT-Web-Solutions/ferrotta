use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::jobs::WarmPages;
use app::mail::TestEmail;
use app::models::{Entry, User};
use app::settings::Settings;
use laravel::mail;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because these tests write settings.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "settings-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(folder.join("collections/pages.yaml"), "title: Pages\nroute: /{slug}\n").unwrap();
    std::fs::write(
        folder.join("collections/articles.yaml"),
        "title: Articles\nroute: /articles/{slug}\nlist: true\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn page(slug: &'static str, title: &'static str) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| entry.collection("pages").slug(slug).title(title).published(true))
        .create()
        .await
}

async fn turn_cache_on(app: &Application, user: &User) {
    app.put("/admin/settings/cache")
        .acting_as(user)
        .json(json!({ "enabled": true, "minutes": 30 }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.cache.updated");
}

#[laravel::test(app = app_with_own_content)]
async fn the_page_cache_is_set_up_in_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/cache")
        .await
        .assert_redirect_to("/admin/login");
    app.get("/admin/settings")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/settings/cache");

    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/Cache")
        .equals("cache.enabled", false)
        .equals("cache.minutes", 60)
        .equals("cache.pictures", false);

    for minutes in [json!(0), json!(-5), json!(999_999), json!(null)] {
        app.put("/admin/settings/cache")
            .acting_as(&user)
            .json(json!({ "enabled": true, "minutes": minutes }))
            .header("x-inertia", "true")
            .await
            .assert_invalid(&["minutes"]);
    }

    turn_cache_on(&app, &user).await;

    let cache = Settings::load().await?.cache;

    assert!(cache.enabled);
    assert_eq!(cache.minutes, 30);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_cached_page_is_kept_until_something_changes_in_the_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut about = page("about", "About us").await?;

    app.get("/about")
        .await
        .assert_ok()
        .assert_header_missing("x-page-cache");

    turn_cache_on(&app, &user).await;

    app.get("/about")
        .await
        .assert_ok()
        .assert_see("About us")
        .assert_header("x-page-cache", "miss");

    // A change that goes past the admin doesn't reach the page that was kept.
    about.update().title("Who we are").await?;

    app.get("/about")
        .await
        .assert_ok()
        .assert_see("About us")
        .assert_header("x-page-cache", "hit");
    app.get("/about/").await.assert_ok().assert_see("About us");

    app.put(format!("/admin/collections/pages/entries/{}", about.id))
        .acting_as(&user)
        .json(json!({ "title": "Our story", "slug": "about", "published": true }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "entries.updated");

    app.get("/about").await.assert_ok().assert_see("Our story");

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn the_page_cache_can_be_cleared_and_warmed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut about = page("about", "About us").await?;

    Entry::factory()
        .count(11)
        .state(|entry, _| entry.collection("articles").published(true))
        .create()
        .await?;

    // Without a cache there is nothing to warm.
    app.post("/admin/settings/cache/pages")
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.cache.disabled");

    turn_cache_on(&app, &user).await;

    // The pages are drawn by the queue, as a large site takes longer than a request may.
    let queue = queue::fake();
    let kept = storage::fake("local")?;

    kept.put("asset-variants/7/w-400.webp", "small").await?;
    kept.put("asset-variants/7/w-800.webp", "larger").await?;

    app.post("/admin/settings/cache/pages")
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.cache.warming");

    queue.assert_pushed_times::<WarmPages>(1);

    // Until a worker takes it, the warming waits; counting the pages comes after the page.
    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("warming.total", 0)
        .equals("warmed", serde_json::Value::Null)
        .equals("pictures", serde_json::Value::Null)
        .missing("stored")
        .deferred("default", &["stored", "variants"])
        .load_deferred_props()
        .await
        .equals("stored", json!({ "pages": 0, "of": 14 }))
        .equals("variants", json!({ "variants": 2, "pictures": 1 }));

    WarmPages.handle().await?;

    app.get("/admin/settings/cache")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("warming", serde_json::Value::Null)
        .equals("warmed.pages", 14)
        .load_deferred_props()
        .await
        .equals("stored", json!({ "pages": 14, "of": 14 }));

    // A change that goes past the admin doesn't reach the pages the job stored.
    about.update().title("Who we are").await?;

    app.get("/about")
        .await
        .assert_see("About us")
        .assert_header("x-page-cache", "hit");
    app.get("/articles?page=2").await.assert_ok();
    app.get("/articles?page=3").await.assert_not_found();

    // One page, eleven articles, and the two parts of their list.
    assert_eq!(app::pages::warm().await?, 14);

    app.delete("/admin/settings/cache/pages")
        .acting_as(&user)
        .await
        .assert_session_has("status", "settings.cache.cleared");

    app.get("/about").await.assert_ok().assert_see("Who we are");

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn pages_that_dont_exist_are_not_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    turn_cache_on(&app, &user).await;

    app.get("/later").await.assert_not_found();

    page("later", "Later").await?;

    app.get("/later").await.assert_ok().assert_see("Later");

    Ok(())
}

#[laravel::test]
async fn the_mail_settings_are_shown_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/email")
        .await
        .assert_redirect_to("/admin/login");

    app.get("/admin/settings/email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/Email")
        .equals("sends", false)
        .equals("to", user.email.as_str())
        .equals(
            "variables.0",
            json!({ "name": "MAIL_MAILER", "value": "log", "secret": false }),
        )
        .equals("variables.1.value", "hello@example.com");

    Ok(())
}

fn app_with_smtp() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "smtp"),
            ("MAIL_HOST", "mail.example.com"),
            ("MAIL_USERNAME", "mailer"),
            ("MAIL_PASSWORD", "hunter2"),
        ])
        .create()
}

#[laravel::test(app = app_with_smtp)]
async fn a_mail_password_never_reaches_the_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/email")
        .acting_as(&user)
        .await
        .assert_dont_see("hunter2")
        .assert_inertia()
        .equals("sends", true)
        .equals(
            "variables.3",
            json!({ "name": "MAIL_HOST", "value": "mail.example.com", "secret": false }),
        )
        .equals(
            "variables.6",
            json!({ "name": "MAIL_PASSWORD", "value": "", "secret": true }),
        );

    Ok(())
}

#[laravel::test]
async fn a_test_email_is_sent_from_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mail = mail::fake();

    app.post("/admin/settings/email/tests")
        .acting_as(&user)
        .json(json!({ "to": "not an address" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["to"]);

    app.post("/admin/settings/email/tests")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .json(json!({ "to": "ada@example.com" }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.email.sent");

    mail.assert_sent_where::<TestEmail>(|sent| sent.has_to("ada@example.com") && sent.mailable().locale == "de");

    Ok(())
}

#[laravel::test]
async fn the_system_and_the_license_are_shown(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/system")
        .await
        .assert_redirect_to("/admin/login");

    app.get("/admin/settings/system")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/System")
        .equals("groups.0.title", "settings.system.application")
        .equals(
            "groups.0.facts.0",
            json!({ "label": "settings.system.version", "value": env!("CARGO_PKG_VERSION") }),
        );

    app.get("/admin/settings/license")
        .acting_as(&user)
        .await
        .assert_see("MIT License")
        .assert_see("JT Websolutions")
        .assert_see("Third-party licenses")
        .assert_inertia()
        .component("Admin/Settings/License");

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn trackers_are_set_up_in_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/tracking")
        .await
        .assert_redirect_to("/admin/login");
    app.get("/admin/settings/tracking")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/Tracking")
        .equals("websites.0.handle", "default");

    app.put("/admin/settings/tracking")
        .acting_as(&user)
        .json(json!({
            "matomo_url": "stats.example.com",
            "matomo_site_id": "three",
            "fathom_site_id": "AB CD",
            "google_analytics_id": "UA-123",
            "privacy": { "default": "privacy" },
        }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&[
            "matomo_url",
            "matomo_site_id",
            "fathom_site_id",
            "google_analytics_id",
            "privacy.default",
        ]);

    // An address without its ID is half a service.
    app.put("/admin/settings/tracking")
        .acting_as(&user)
        .json(json!({ "matomo_url": "https://stats.example.com" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["matomo_site_id"]);

    assert_eq!(Settings::load().await?.tracking, Default::default());

    app.put("/admin/settings/tracking")
        .acting_as(&user)
        .json(json!({
            "matomo_url": "https://stats.example.com",
            "matomo_site_id": "3",
            "google_analytics_id": "g-ab12cd34ef",
            "privacy": { "default": "/privacy", "unknown": "/elsewhere" },
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.tracking.updated");

    let tracking = Settings::load().await?.tracking;
    let matomo = tracking.matomo.expect("Matomo is set up");

    assert_eq!(matomo.url, "https://stats.example.com/");
    assert_eq!(matomo.site_id, "3");
    assert!(!matomo.without_consent);
    assert_eq!(tracking.fathom, None);
    assert_eq!(
        tracking.google_analytics.map(|google| google.id).as_deref(),
        Some("G-AB12CD34EF")
    );
    assert_eq!(tracking.privacy.len(), 1);
    assert_eq!(tracking.privacy["default"], "/privacy");

    // Emptying the fields takes the services away again.
    app.put("/admin/settings/tracking")
        .acting_as(&user)
        .json(json!({ "matomo_url": "", "matomo_site_id": "", "google_analytics_id": "" }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.tracking.updated");

    assert_eq!(Settings::load().await?.tracking, Default::default());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn pages_ask_for_consent_only_while_a_tracker_is_set_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    page("about", "About us").await?;
    turn_cache_on(&app, &user).await;

    app.get("/about").await.assert_ok().assert_dont_see("data-consent");

    app.put("/admin/settings/tracking")
        .acting_as(&user)
        .json(json!({
            "matomo_url": "https://stats.example.com/",
            "matomo_site_id": "3",
            "fathom_site_id": "ABCDEFGH",
            "fathom_without_consent": true,
            "privacy": { "default": "/privacy" },
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.tracking.updated");

    // Saving empties the page cache, so the page kept without the notice is drawn again. A service
    // is only described to the script, which loads it once the visitor has agreed.
    app.get("/about")
        .await
        .assert_ok()
        .assert_header("x-page-cache", "miss")
        .assert_see(r#"data-consent-service="matomo" data-id="3" data-url="https://stats.example.com/" data-ask>"#)
        .assert_see(r#"data-consent-service="fathom" data-id="ABCDEFGH">"#)
        .assert_see(r#"href="/privacy""#)
        .assert_see("data-consent-open")
        .assert_dont_see("matomo.js")
        .assert_dont_see("usefathom");

    Ok(())
}
