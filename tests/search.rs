use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, SearchDocument, User};
use app::search;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const ARTICLES: &str = "
title: Articles
route: /articles/{slug}
list: true
feed: true
fields:
  - handle: body
    type: richtext
  - handle: parts
    type: blocks
    sets:
      - handle: quote
        fields:
          - handle: words
            type: text
  - handle: noindex
    type: toggle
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

/// An application whose content folder belongs to one test. Articles have pages, a list, and a
/// feed; pages have pages only, and notes have none.
fn app_with_search() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "search-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        ("collections/articles.yaml", ARTICLES),
        ("collections/pages.yaml", "title: Pages\nroute: /{slug}\n"),
        (
            "collections/notes.yaml",
            "title: Notes\nfields:\n  - handle: body\n    type: textarea\n",
        ),
        ("roles/writer.yaml", "title: Writer\npermissions:\n  - entries\n"),
        ("websites.yaml", WEBSITES),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn article(title: &'static str, day: &'static str, data: Value) -> laravel::Result<Entry> {
    let at: Timestamp = format!("{day}T09:00:00Z").parse().unwrap();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title(title)
                .slug(title.to_lowercase().replace(' ', "-"))
                .published(true)
                .publish_at(Some(at))
                .data(data.clone())
        })
        .create()
        .await
}

#[laravel::test(app = app_with_search)]
async fn visitors_find_published_entries_by_their_words(app: Application) -> laravel::Result<()> {
    article(
        "Baking bread",
        "2026-01-01",
        json!({ "body": "<p>Flour, <strong>water</strong> and a long rest make the crust.</p>" }),
    )
    .await?;
    article(
        "A crust to remember",
        "2026-01-02",
        json!({ "parts": [{ "type": "quote", "words": "Bread is patience" }] }),
    )
    .await?;
    article("Hidden crust", "2026-01-03", json!({ "noindex": true })).await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("Crust in draft").slug("draft"))
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("notes")
                .title("Crust note")
                .slug("note")
                .published(true)
                .data(json!({ "body": "No page, no result" }))
        })
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .site("de")
                .title("Brot mit Kruste")
                .slug("brot")
                .published(true)
                .data(json!({ "body": "<p>Mehl und Wasser.</p>" }))
        })
        .create()
        .await?;

    // Words in the title count more than words in the text, and markup is no text.
    app.get("/search?q=CRUST")
        .await
        .assert_ok()
        .assert_see_in_order(&["A crust to remember", "Baking bread"])
        .assert_see("long rest make the crust")
        .assert_see("/articles/baking-bread")
        .assert_see("noindex")
        .assert_dont_see("Hidden crust")
        .assert_dont_see("Crust in draft")
        .assert_dont_see("Crust note")
        .assert_dont_see("strong");

    // Every word has to be there, in any order.
    app.get("/search?q=patience+bread")
        .await
        .assert_ok()
        .assert_see("A crust to remember")
        .assert_dont_see("Baking bread");

    app.get("/search?q=pizza").await.assert_ok().assert_see("Nothing found");
    app.get("/search").await.assert_ok().assert_dont_see("Nothing found");

    // Each website searches its own entries.
    app.get("/de/search?q=wasser")
        .await
        .assert_ok()
        .assert_see("Brot mit Kruste")
        .assert_see("/de/articles/brot");
    app.get("/search?q=wasser")
        .await
        .assert_ok()
        .assert_dont_see("Brot mit Kruste");

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn the_search_follows_what_happens_to_entries(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let mut entry = article("Baking bread", "2026-01-01", json!({ "body": "<p>Flour</p>" })).await?;

    app.get("/search?q=flour").await.assert_see("Baking bread");

    entry.update().data(json!({ "body": "<p>Rye</p>" })).await?;
    app.get("/search?q=flour").await.assert_dont_see("Baking bread");
    app.get("/search?q=rye").await.assert_see("Baking bread");

    entry.update().published(false).await?;
    app.get("/search?q=rye").await.assert_dont_see("Baking bread");

    entry.update().published(true).await?;
    app.delete(format!("/admin/collections/articles/entries/{}", entry.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(SearchDocument::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn the_search_is_rebuilt_from_the_admin_and_the_terminal(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let writer = User::factory().state(|user, _| user.role("writer")).create().await?;

    article("Baking bread", "2026-01-01", json!({})).await?;
    SearchDocument::query().delete().await?;

    app.post("/admin/settings/search/index")
        .acting_as(&writer)
        .await
        .assert_forbidden();
    app.post("/admin/settings/search/index")
        .acting_as(&admin)
        .await
        .assert_session_has("status", "settings.search.rebuilt");
    assert_eq!(SearchDocument::query().count().await?, 1);

    app.get("/admin/settings/search")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Settings/Search")
        .equals("engine", "database")
        .equals("documents", 1);

    SearchDocument::query().delete().await?;
    app.command("search:rebuild").await.assert_successful();
    assert_eq!(search::rebuild().await?, 1);

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn a_collection_offers_its_newest_entries_as_a_feed(app: Application) -> laravel::Result<()> {
    article("First", "2026-01-01", json!({ "body": "<p>Old &amp; gold</p>" })).await?;
    article("Second", "2026-01-02", json!({})).await?;
    article("Secret", "2026-01-03", json!({ "noindex": true })).await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("Draft").slug("draft"))
        .create()
        .await?;

    app.get("/articles/feed.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/atom+xml; charset=utf-8")
        .assert_see_in_order(&["<title>Second</title>", "<title>First</title>"])
        .assert_see_html("<summary>Old &amp; gold</summary>")
        .assert_see_html("<published>2026-01-01T09:00:00Z</published>")
        .assert_see_html("/articles/first\"/>")
        .assert_dont_see("Draft")
        .assert_dont_see("Secret");

    // Every page tells feed readers where the feed is.
    app.get("/articles")
        .await
        .assert_ok()
        .assert_see_html("type=\"application/atom+xml\" title=\"Articles\" href=\"/articles/feed.xml\"");
    app.get("/de/articles/feed.xml")
        .await
        .assert_ok()
        .assert_see_html("xml:lang=\"de\"");

    // A collection that offers no feed has none.
    app.get("/feed.xml").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn a_feed_needs_an_address_of_its_own(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let update = |handle: &str, form: Value| {
        app.put(format!("/admin/collections/{handle}"))
            .acting_as(&admin)
            .json(form)
            .header("x-inertia", "true")
    };

    update("notes", json!({ "title": { "en": "Notes" }, "feed": true }))
        .await
        .assert_invalid_messages(&[("feed", "validation.feed_route")]);

    update(
        "notes",
        json!({ "title": { "en": "Notes" }, "route": "/articles/{slug}", "feed": true }),
    )
    .await
    .assert_invalid(&["feed"]);

    update(
        "pages",
        json!({ "title": { "en": "Pages" }, "route": "/{slug}", "feed": true }),
    )
    .await
    .assert_session_has("status", "collections.updated");
    app.get("/feed.xml").await.assert_ok().assert_see("Pages");

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn the_search_field_offers_matches_while_a_visitor_types(app: Application) -> laravel::Result<()> {
    article("Baking bread", "2026-01-01", json!({ "body": "<p>Flour</p>" })).await?;
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .site("de")
                .title("Brot backen")
                .slug("brot")
                .published(true)
        })
        .create()
        .await?;

    app.get("/search/suggestions?q=bak")
        .await
        .assert_ok()
        .assert_json(json!([{ "title": "Baking bread", "url": "/articles/baking-bread", "collection": "Articles" }]));
    app.get("/de/search/suggestions?q=bro")
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.url", "/de/articles/brot");
    app.get("/search/suggestions?q=pizza")
        .await
        .assert_ok()
        .assert_json(json!([]));

    app.get("/articles/baking-bread")
        .await
        .assert_see("data-search-suggestions=\"/search/suggestions\"");

    Ok(())
}

#[laravel::test(app = app_with_search)]
async fn the_admin_finds_what_a_role_may_open(app: Application) -> laravel::Result<()> {
    let admin = User::factory()
        .state(|user, _| user.name("Rye Baker").email("rye@example.com"))
        .create()
        .await?;
    let writer = User::factory().state(|user, _| user.role("writer")).create().await?;
    let draft = Entry::factory()
        .state(|entry, _| {
            entry
                .collection("notes")
                .title("Rye starter")
                .slug("starter")
                .data(json!({ "body": "Feed it daily" }))
        })
        .create()
        .await?;

    // Drafts and entries without a page are found, by their text too.
    app.get("/admin/search?q=daily")
        .acting_as(&writer)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json(json!([{
            "kind": "entry",
            "title": "Rye starter",
            "context": "Notes · English",
            "url": format!("/admin/collections/notes/entries/{}/edit", draft.id),
        }]));

    // Asked for as a page, the search lists its results with the text around what was found.
    app.get("/admin/search?q=Daily")
        .acting_as(&writer)
        .header("accept", "text/html")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Search")
        .equals("query", "Daily")
        .equals("words", json!(["daily"]))
        .equals("results.0.title", "Rye starter")
        .equals("results.0.excerpt", "starter Feed it daily");

    // A user is only found by whoever manages users.
    app.get("/admin/search?q=rye")
        .acting_as(&writer)
        .header("accept", "application/json")
        .await
        .assert_json_count(1)
        .assert_json_path("0.kind", "entry");
    app.get("/admin/search?q=rye")
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_json_count(2)
        .assert_json_path("0.url", format!("/admin/users/{}/edit", admin.id));

    // The parts of the admin are found by their names.
    app.get("/admin/search?q=artic")
        .acting_as(&writer)
        .header("accept", "application/json")
        .await
        .assert_json(json!([{
            "kind": "collection",
            "title": "Articles",
            "context": "",
            "url": "/admin/collections/articles/entries",
        }]));

    draft.delete().await?;
    app.get("/admin/search?q=daily")
        .acting_as(&writer)
        .header("accept", "application/json")
        .await
        .assert_json(json!([]));

    app.get("/admin/search?q=rye").await.assert_redirect();

    Ok(())
}
