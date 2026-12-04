use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::api;
use app::models::{ApiToken, Entry, Term, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const WEBSITES: &str = "
- handle: default
  name: English
  lang: en
- handle: de
  name: Deutsch
  lang: de
  url: /de
";

/// An application whose content folder belongs to one test, with articles on two websites.
fn content() -> laravel::foundation::ApplicationBuilder {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "api-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        (
            "collections/articles.yaml",
            "title: Articles\nroute: /articles/{slug}\nfields:\n  - handle: body\n    type: textarea\n",
        ),
        ("taxonomies/topics.yaml", "title: Topics\n"),
        ("roles/writer.yaml", "title: Writer\npermissions:\n  - entries\n"),
        ("websites.yaml", WEBSITES),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure().with_env("CONTENT_PATH", folder.to_str().unwrap())
}

fn app_with_content() -> Application {
    content().create()
}

fn app_with_a_low_limit() -> Application {
    content().with_env("API_RATE_LIMIT", "2").create()
}

fn app_without_a_limit() -> Application {
    content().with_env("API_RATE_LIMIT", "0").create()
}

async fn article(title: &'static str, day: &'static str, site: &'static str) -> laravel::Result<Entry> {
    let at: Timestamp = format!("{day}T09:00:00Z").parse().unwrap();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .site(site)
                .title(title)
                .slug(title.to_lowercase().replace(' ', "-"))
                .published(true)
                .publish_at(Some(at))
                .data(json!({ "body": format!("About {title}") }))
        })
        .create()
        .await
}

async fn open_to_everyone(app: &Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/settings/api")
        .acting_as(&user)
        .json(json!({ "public": true }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.api.updated");

    Ok(())
}

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test(app = app_with_content)]
async fn content_is_read_with_a_token_only(app: Application) -> laravel::Result<()> {
    article("Baking bread", "2026-01-01", "default").await?;

    app.get("/api/v1/collections/articles/entries").await.assert_status(401);
    app.get("/api/v1/collections/articles/entries")
        .header("authorization", "Bearer crust_made-up")
        .await
        .assert_status(401);

    let (record, token) = api::create_token("App").await?;

    assert!(record.last_used_at.is_none());

    app.get("/api/v1/collections/articles/entries")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok()
        .assert_json_path("data.0.title", "Baking bread");

    assert!(record.fresh().await?.unwrap().last_used_at.is_some());

    record.delete().await?;

    app.get("/api/v1/collections/articles/entries")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn an_open_api_needs_no_token(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    app.get("/api/v1/websites")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.1.handle", "de");
    app.get("/api/v1/collections")
        .await
        .assert_ok()
        .assert_json_path("data.0.handle", "articles");

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn entries_are_listed_in_pages_and_only_when_published(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let bread = article("Baking bread", "2026-01-01", "default").await?;
    article("A crust to remember", "2026-01-02", "default").await?;
    article("Brot backen", "2026-01-03", "de").await?;

    let draft = Entry::factory()
        .state(|entry, _| entry.collection("articles").title("In the works").slug("draft"))
        .create()
        .await?;

    app.get("/api/v1/collections/articles/entries")
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.title", "A crust to remember")
        .assert_json_path("data.1.body", "About Baking bread")
        .assert_json_path("meta.total", 2)
        .assert_json_path("meta.pages", 1);

    app.get("/api/v1/collections/articles/entries?sort=title&per_page=1&page=2")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.title", "Baking bread")
        .assert_json_path("meta.page", 2)
        .assert_json_path("meta.pages", 2);

    app.get("/api/v1/collections/articles/entries?slug=baking-bread")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    app.get("/api/v1/collections/articles/entries?site=de")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.title", "Brot backen");

    app.get(format!("/api/v1/collections/articles/entries/{}", bread.id))
        .await
        .assert_ok()
        .assert_json_path("data.title", "Baking bread");

    app.get(format!("/api/v1/collections/articles/entries/{}", draft.id))
        .await
        .assert_not_found();
    app.get("/api/v1/collections/unknown/entries").await.assert_not_found();
    app.get("/api/v1/collections/articles/entries?site=unknown")
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn globals_menus_and_terms_are_read(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let user = User::factory().create().await?;
    let bread = article("Baking bread", "2026-01-01", "default").await?;

    app.post("/admin/globals")
        .acting_as(&user)
        .json(json!({ "handle": "company", "title": { "en": "Company" } }))
        .header("x-inertia", "true")
        .await;
    app.put("/admin/globals/company/blueprint")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Company" },
            "tabs": [{ "fields": [{ "handle": "phone", "type": "text" }] }],
        }))
        .header("x-inertia", "true")
        .await;
    app.put("/admin/globals/company")
        .acting_as(&user)
        .json(json!({ "data": { "phone": "0123" } }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "globals.updated");

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main menu" } }))
        .header("x-inertia", "true")
        .await;
    app.put("/admin/navigation/main")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Main menu" },
            "items": [{ "entry": bread.id }, { "title": "GitHub", "url": "https://github.com" }],
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "navigation.updated");

    Term::factory()
        .state(|term, _| term.taxonomy("topics").title("Rust").slug("rust"))
        .create()
        .await?;

    app.get("/api/v1/globals")
        .await
        .assert_ok()
        .assert_json_path("data.company.phone", "0123");
    app.get("/api/v1/globals/company")
        .await
        .assert_ok()
        .assert_json_path("data.phone", "0123");
    app.get("/api/v1/globals/unknown").await.assert_not_found();

    let menu: Value = app.get("/api/v1/navigation/main").await.assert_ok().json();

    assert_eq!(menu.pointer("/data/0/title"), Some(&json!("Baking bread")));
    assert_eq!(menu.pointer("/data/1/url"), Some(&json!("https://github.com")));

    app.get("/api/v1/navigation").await.assert_ok();
    app.get("/api/v1/navigation/unknown").await.assert_not_found();

    let terms: Value = app.get("/api/v1/taxonomies/topics/terms").await.assert_ok().json();

    assert!(terms.to_string().contains("Rust"), "{terms}");

    app.get("/api/v1/taxonomies/unknown/terms").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn tokens_are_made_and_deleted_in_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let writer = User::factory().state(|user, _| user.role("writer")).create().await?;

    app.get("/admin/settings/api")
        .acting_as(&writer)
        .await
        .assert_forbidden();

    app.get("/admin/settings/api")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Settings/Api")
        .equals("public", false)
        .equals("tokens", json!([]))
        .equals("token", Value::Null);

    app.post("/admin/settings/api/tokens")
        .acting_as(&user)
        .json(json!({ "name": " " }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["name"]);

    let made = app
        .post("/admin/settings/api/tokens")
        .acting_as(&user)
        .json(json!({ "name": "Mobile app" }))
        .header("x-inertia", "true")
        .await;
    let page: Value = made.assert_ok().json();
    let token = page.pointer("/props/token").and_then(Value::as_str).unwrap().to_owned();

    assert!(token.starts_with("crust_"));
    assert_eq!(page.pointer("/props/tokens/0/name"), Some(&json!("Mobile app")));
    assert!(!page.to_string().contains("token_hash"));

    app.get("/api/v1/websites")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_ok();

    // The token is shown once: the page doesn't know it when it's opened again.
    app.get("/admin/settings/api")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("token", Value::Null);

    app.get("/admin/settings/api/tokens")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/settings/api");

    let record = ApiToken::query().first().await?.unwrap();

    app.delete(format!("/admin/settings/api/tokens/{}", record.id))
        .acting_as(&user)
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.api.tokens.deleted");

    app.get("/api/v1/websites")
        .header("authorization", format!("Bearer {token}"))
        .await
        .assert_status(401);

    Ok(())
}

#[laravel::test(app = app_with_a_low_limit)]
async fn an_address_that_asks_too_often_has_to_wait(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    app.get("/api/v1/websites").await.assert_ok();
    app.get("/api/v1/websites").await.assert_ok();
    app.get("/api/v1/websites").await.assert_status(429);
    app.get("/api/v1/websites")
        .with_ip(std::net::Ipv4Addr::new(203, 0, 113, 9))
        .await
        .assert_ok();

    app.travel(2.minutes());

    app.get("/api/v1/websites").await.assert_ok();

    Ok(())
}

#[laravel::test(app = app_without_a_limit)]
async fn the_limit_can_be_lifted(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    for _ in 0..5 {
        app.get("/api/v1/websites")
            .await
            .assert_ok()
            .assert_header_missing("x-ratelimit-limit");
    }

    Ok(())
}
