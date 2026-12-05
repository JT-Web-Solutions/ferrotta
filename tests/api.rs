use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::api;
use app::models::{ApiToken, Entry, Redirection, Term, User, Webhook};
use app::webhooks;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const ARTICLES: &str = "
title: Articles
route: /articles/{slug}
fields:
  - handle: body
    type: textarea
  - handle: topics
    type: terms
    taxonomy: topics
  - handle: featured
    type: toggle
  - handle: rating
    type: number
";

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
        ("collections/articles.yaml", ARTICLES),
        ("taxonomies/topics.yaml", "title: Topics\nroute: /topics/{slug}\n"),
        ("collections/notes.yaml", "title: Notes\n"),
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
        .header("authorization", "Bearer ferrotta_made-up")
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

    assert!(token.starts_with("ferrotta_"));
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

#[laravel::test(app = app_with_content)]
async fn what_an_address_holds_is_found(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let bread = article("Baking bread", "2026-01-01", "default").await?;
    article("Brot backen", "2026-01-02", "de").await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("In the works").slug("draft"))
        .create()
        .await?;
    Term::factory()
        .state(|term, _| term.taxonomy("topics").title("Rust").slug("rust"))
        .create()
        .await?;
    Redirection::create()
        .site("default")
        .source("/old")
        .target("/articles/baking-bread")
        .status(301)
        .await?;

    app.get("/api/v1/addresses?url=/articles/baking-bread")
        .await
        .assert_ok()
        .assert_json_path("data.type", "entry")
        .assert_json_path("data.site", "default")
        .assert_json_path("data.collection", "articles")
        .assert_json_path("data.entry.id", bread.id)
        .assert_json_path("data.entry.body", "About Baking bread");

    // The address picks the website, and may be a whole one.
    app.get("/api/v1/addresses?url=https://example.com/de/articles/brot-backen/")
        .await
        .assert_ok()
        .assert_json_path("data.site", "de")
        .assert_json_path("data.entry.title", "Brot backen");

    app.get("/api/v1/addresses?url=/topics/rust")
        .await
        .assert_ok()
        .assert_json_path("data.type", "term")
        .assert_json_path("data.taxonomy", "topics")
        .assert_json_path("data.term.title", "Rust");

    app.get("/api/v1/addresses?url=/old")
        .await
        .assert_ok()
        .assert_json_path("data.type", "redirect")
        .assert_json_path("data.to", "/articles/baking-bread")
        .assert_json_path("data.status", 301);

    app.get("/api/v1/addresses?url=/articles/draft")
        .await
        .assert_not_found();
    app.get("/api/v1/addresses?url=/nowhere").await.assert_not_found();
    app.get("/api/v1/addresses").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn entries_are_filtered_by_their_fields(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let rust = Term::factory()
        .state(|term, _| term.taxonomy("topics").title("Rust").slug("rust"))
        .create()
        .await?;
    let mut bread = article("Baking bread", "2026-01-01", "default").await?;
    let mut crust = article("A crust to remember", "2026-01-02", "default").await?;
    article("Plain rolls", "2026-01-03", "default").await?;

    bread
        .update()
        .data(json!({ "body": "Flour and water", "topics": [rust.id], "rating": 4 }))
        .await?;
    crust
        .update()
        .data(json!({ "body": "Salt", "featured": true, "rating": 12 }))
        .await?;

    let titles = async |query: &str| -> Vec<String> {
        let found: Value = app
            .get(format!("/api/v1/collections/articles/entries?sort=title&{query}"))
            .await
            .assert_ok()
            .json();

        found["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry["title"].as_str().unwrap().to_owned())
            .collect()
    };

    assert_eq!(titles("filter[topics]=rust").await, ["Baking bread"]);
    assert_eq!(titles("filter[featured]=true").await, ["A crust to remember"]);
    assert_eq!(titles("filter[rating:gt]=5").await, ["A crust to remember"]);
    assert_eq!(titles("filter[rating:lte]=4").await, ["Baking bread"]);
    assert_eq!(titles("filter[body:contains]=FLOUR").await, ["Baking bread"]);
    assert_eq!(
        titles("filter[title:not]=Plain%20rolls").await,
        ["A crust to remember", "Baking bread"]
    );
    assert_eq!(
        titles("filter[published_at:gte]=2026-01-02").await,
        ["A crust to remember", "Plain rolls"]
    );
    assert_eq!(
        titles("filter[rating:gt]=1&filter[featured]=true").await,
        ["A crust to remember"]
    );
    assert!(titles("filter[unknown]=1").await.is_empty());

    app.get("/api/v1/collections/articles/entries?filter[rating:gt]=1&per_page=1&page=2&sort=title")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1)
        .assert_json_path("data.0.title", "Baking bread")
        .assert_json_path("meta.total", 2)
        .assert_json_path("meta.pages", 2);

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn only_the_fields_asked_for_are_given(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let bread = article("Baking bread", "2026-01-01", "default").await?;

    app.get("/api/v1/collections/articles/entries?fields=title,%20url")
        .await
        .assert_ok()
        .assert_json_path(
            "data.0",
            json!({ "id": bread.id, "title": "Baking bread", "url": "/articles/baking-bread" }),
        );

    app.get(format!("/api/v1/collections/articles/entries/{}?fields=body", bread.id))
        .await
        .assert_ok()
        .assert_json_path("data", json!({ "id": bread.id, "body": "About Baking bread" }));

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn webhooks_are_told_what_visitors_see_changing(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let user = User::factory().create().await?;

    // Without a webhook, nobody is told.
    article("Nobody listens", "2026-01-01", "default").await?;
    http.assert_sent_count(0);

    let (webhook, secret) = webhooks::create("https://hooks.example.com/crust").await?;

    assert!(secret.starts_with("whsec_"));

    let mut bread = article("Baking bread", "2026-01-02", "default").await?;

    http.assert_sent(|request| {
        let body = String::from_utf8_lossy(request.body()).into_owned();
        let signature = webhooks::signature(&secret, &body).unwrap();

        request.url() == "https://hooks.example.com/crust"
            && request.has_header("x-ferrotta-event", "entry.published")
            && request.has_header("x-ferrotta-signature", &signature)
            && request.data()["event"] == "entry.published"
            && request.data()["data"]["id"] == bread.id
            && request.data()["data"]["url"] == "/articles/baking-bread"
    });

    let told = webhook.fresh().await?.unwrap();

    assert_eq!(told.last_status, Some(200));
    assert!(told.last_sent_at.is_some());

    bread.update().title("Baking good bread").await?;
    http.assert_sent(|request| {
        request.data()["event"] == "entry.updated" && request.data()["data"]["title"] == "Baking good bread"
    });

    bread.update().published(false).await?;
    http.assert_sent(|request| request.data()["event"] == "entry.unpublished");

    // What visitors never saw changes without a word.
    let sent = 3;

    http.assert_sent_count(sent);
    bread.update().title("Still baking").await?;
    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("In the works").slug("draft"))
        .create()
        .await?
        .delete()
        .await?;
    http.assert_sent_count(sent);

    app.post("/admin/globals")
        .acting_as(&user)
        .json(json!({ "handle": "company", "title": { "en": "Company" } }))
        .header("x-inertia", "true")
        .await;
    http.assert_sent(|request| {
        request.data()["event"] == "global.updated" && request.data()["data"]["handle"] == "company"
    });

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn webhooks_are_set_up_in_the_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for url in [
        "",
        "hooks.example.com",
        "ftp://hooks.example.com",
        "https://hooks.example.com/a b",
    ] {
        app.post("/admin/settings/api/webhooks")
            .acting_as(&user)
            .json(json!({ "url": url }))
            .header("x-inertia", "true")
            .await
            .assert_invalid(&["url"]);
    }

    let made = app
        .post("/admin/settings/api/webhooks")
        .acting_as(&user)
        .json(json!({ "url": "https://hooks.example.com/crust" }))
        .header("x-inertia", "true")
        .await;
    let page: Value = made.assert_ok().json();

    assert!(
        page.pointer("/props/webhook_secret")
            .and_then(Value::as_str)
            .is_some_and(|secret| secret.starts_with("whsec_"))
    );
    assert_eq!(
        page.pointer("/props/webhooks/0/url"),
        Some(&json!("https://hooks.example.com/crust"))
    );
    assert!(page.pointer("/props/webhooks/0/secret").is_none());

    app.post("/admin/settings/api/webhooks")
        .acting_as(&user)
        .json(json!({ "url": "https://hooks.example.com/crust" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["url"]);

    app.get("/admin/settings/api")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("webhook_secret", Value::Null);

    let webhook = Webhook::query().first().await?.unwrap();

    app.delete(format!("/admin/settings/api/webhooks/{}", webhook.id))
        .acting_as(&user)
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.api.webhooks.deleted");

    assert_eq!(Webhook::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_content)]
async fn a_site_built_elsewhere_previews_drafts(app: Application) -> laravel::Result<()> {
    open_to_everyone(&app).await?;

    let user = User::factory().create().await?;
    let draft = Entry::factory()
        .state(|entry, _| entry.collection("notes").title("In the works").slug("draft"))
        .create()
        .await?;
    let other = Entry::factory()
        .state(|entry, _| entry.collection("notes").title("Also hidden").slug("hidden"))
        .create()
        .await?;
    let preview = format!("/admin/collections/notes/entries/{}/preview", draft.id);

    // Notes have no pages, so this installation has nothing to preview them with.
    app.get(&preview).acting_as(&user).await.assert_not_found();

    app.put("/admin/settings/api")
        .acting_as(&user)
        .json(json!({ "preview_url": "not an address" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["preview_url"]);
    app.put("/admin/settings/api")
        .acting_as(&user)
        .json(json!({ "preview_url": "https://site.example.com/preview?c={collection}&id={id}&s={slug}&t={token}" }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "settings.api.updated");

    // Saving one of the page's forms leaves what the other one set.
    app.get("/api/v1/websites").await.assert_ok();

    let sent = app.get(&preview).acting_as(&user).await;

    sent.assert_redirect_contains(&format!(
        "https://site.example.com/preview?c=notes&id={}&s=draft&t=",
        draft.id
    ));

    let token = sent
        .header("location")
        .unwrap()
        .rsplit_once("&t=")
        .unwrap()
        .1
        .to_owned();
    let entry = format!("/api/v1/collections/notes/entries/{}", draft.id);

    app.get(&entry).await.assert_not_found();
    app.get(format!("{entry}?preview=made-up")).await.assert_not_found();
    app.get(format!(
        "/api/v1/collections/notes/entries/{}?preview={token}",
        other.id
    ))
    .await
    .assert_not_found();

    app.get(format!("{entry}?preview={token}"))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_path("data.title", "In the works");

    app.travel(2.hours());

    app.get(format!("{entry}?preview={token}")).await.assert_not_found();

    Ok(())
}
