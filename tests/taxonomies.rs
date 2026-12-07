use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::models::{Entry, Term, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

const POSTS: &str = "
title: Posts
route: /posts/{slug}
fields:
  - handle: topics
    type: terms
    taxonomy: topics
    max: 2
  - handle: rows
    type: group
    fields:
      - handle: tags
        type: terms
        taxonomy: tags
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

/// An application whose content folder belongs to one test. It has posts that are sorted by
/// topics, which have pages, and by tags, which have none. A writer edits posts and nothing else;
/// a librarian also edits terms.
fn app_with_taxonomies() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "taxonomies-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        ("collections/posts.yaml", POSTS),
        (
            "taxonomies/topics.yaml",
            "title:\n  en: Topics\n  de: Themen\nroute: /topics/{slug}\n",
        ),
        ("taxonomies/tags.yaml", "title: Tags\n"),
        ("roles/writer.yaml", "title: Writer\npermissions:\n  - entries\n"),
        (
            "roles/librarian.yaml",
            "title: Librarian\npermissions:\n  - entries\n  - taxonomies.edit\n",
        ),
        ("websites.yaml", WEBSITES),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .with_views(|views, _| {
            views.namespace("tests", "tests/fixtures/views");
        })
        .create()
}

async fn term(taxonomy: &'static str, title: &'static str) -> laravel::Result<Term> {
    Term::factory()
        .state(move |term, _| term.taxonomy(taxonomy).title(title).slug(title.to_lowercase()))
        .create()
        .await
}

async fn post(title: &'static str, day: &'static str, published: bool, data: Value) -> laravel::Result<Entry> {
    let at: Timestamp = format!("{day}T09:00:00Z").parse().unwrap();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("posts")
                .title(title)
                .slug(title.to_lowercase())
                .published(published)
                .publish_at(Some(at))
                .data(data.clone())
        })
        .create()
        .await
}

async fn with_role(role: &'static str) -> laravel::Result<User> {
    User::factory().state(move |user, _| user.role(role)).create().await
}

#[laravel::test(app = app_with_taxonomies)]
async fn taxonomies_are_listed_for_those_who_work_on_them(app: Application) -> laravel::Result<()> {
    term("topics", "Rust").await?;

    app.get("/admin/taxonomies").await.assert_redirect_to("/admin/login");
    app.get("/admin/taxonomies")
        .acting_as(&with_role("writer").await?)
        .await
        .assert_forbidden();

    app.get("/admin/taxonomies")
        .acting_as(&with_role("librarian").await?)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .component("Admin/Taxonomies/Index")
        .equals("taxonomies.0.handle", "tags")
        .equals("taxonomies.1.title", "Themen")
        .equals("taxonomies.1.terms", 1);

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn an_administrator_creates_changes_and_deletes_a_taxonomy(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let librarian = with_role("librarian").await?;
    let create = |user: &User, form: Value| {
        app.post("/admin/taxonomies")
            .acting_as(user)
            .json(form)
            .header("x-inertia", "true")
    };

    create(&librarian, json!({ "handle": "authors", "title": { "en": "Authors" } }))
        .await
        .assert_forbidden();

    create(
        &admin,
        json!({ "handle": "My Authors", "title": { "en": "" }, "route": "/{slug}" }),
    )
    .await
    .assert_invalid_messages(&[
        ("handle", "validation.taxonomy_handle"),
        ("title.en", "validation.required"),
        ("route", "validation.taxonomy_route"),
    ]);

    create(
        &admin,
        json!({ "handle": "topics", "title": { "en": "Topics" }, "route": "/posts/{slug}" }),
    )
    .await
    .assert_invalid_messages(&[
        ("handle", "validation.taxonomy_taken"),
        ("route", "validation.route_taken"),
    ]);

    create(
        &admin,
        json!({ "handle": "authors", "title": { "en": "Authors", "de": "Autoren" } }),
    )
    .await
    .assert_redirect_to("/admin/taxonomies/authors/terms")
    .assert_session_has("status", "taxonomies.created");

    // A collection can't take the address a taxonomy has, and the other way around.
    app.put("/admin/taxonomies/authors")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Authors" }, "route": "/topics/{slug}" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("route", "validation.route_taken")]);
    app.put("/admin/collections/posts")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Posts" }, "route": "/topics/{slug}", "tabs": [] }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("route", "validation.route_taken")]);

    app.put("/admin/taxonomies/authors")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Writers" }, "route": "/writers/{slug}" }))
        .await
        .assert_session_has("status", "taxonomies.updated");

    app.get("/admin/taxonomies/authors/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Taxonomies/Edit")
        .equals("taxonomy.title.en", "Writers")
        .equals("taxonomy.route", "/writers/{slug}");

    term("authors", "Ada").await?;

    app.delete("/admin/taxonomies/authors")
        .acting_as(&admin)
        .await
        .assert_session_has("status", "taxonomies.deleted");

    assert!(app::taxonomies::Taxonomy::find("authors").await?.is_none());
    assert_eq!(Term::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn an_editor_adds_renames_and_deletes_terms(app: Application) -> laravel::Result<()> {
    let librarian = with_role("librarian").await?;
    let add = |title: &'static str| {
        app.post("/admin/taxonomies/topics/terms")
            .acting_as(&librarian)
            .json(json!({ "title": title }))
            .header("x-inertia", "true")
    };

    app.post("/admin/taxonomies/topics/terms")
        .acting_as(&with_role("writer").await?)
        .json(json!({ "title": "Rust" }))
        .await
        .assert_forbidden();

    add("Web Design").await.assert_session_has("status", "terms.created");
    add("")
        .await
        .assert_invalid_messages(&[("title", "validation.required")]);
    add("web design")
        .await
        .assert_invalid_messages(&[("slug", "validation.term_taken")]);
    add("???")
        .await
        .assert_invalid_messages(&[("slug", "validation.required")]);

    let term = Term::query().first().await?.unwrap();

    assert_eq!(term.slug, "web-design");

    app.get("/admin/taxonomies/topics/terms?search=design")
        .acting_as(&librarian)
        .await
        .assert_inertia()
        .component("Admin/Terms/Index")
        .equals("terms.total", 1)
        .equals("terms.data.0.title", "Web Design");

    app.get(format!("/admin/taxonomies/topics/terms/{}/edit", term.id))
        .acting_as(&librarian)
        .await
        .assert_inertia()
        .component("Admin/Terms/Edit")
        .equals("websites.0.handle", "de");

    // A term of another taxonomy isn't found under this one.
    app.get(format!("/admin/taxonomies/tags/terms/{}/edit", term.id))
        .acting_as(&librarian)
        .await
        .assert_not_found();

    app.put(format!("/admin/taxonomies/topics/terms/{}", term.id))
        .acting_as(&librarian)
        .json(json!({ "title": "Design", "slug": "Design!", "titles": {} }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("slug", "validation.slug")]);

    app.put(format!("/admin/taxonomies/topics/terms/{}", term.id))
        .acting_as(&librarian)
        .json(
            json!({ "title": "Design", "slug": "design", "titles": { "de": "Gestaltung", "default": "x", "fr": "y" } }),
        )
        .await
        .assert_session_has("status", "terms.updated");

    let term = term.fresh().await?.unwrap();

    assert_eq!(term.slug, "design");
    assert_eq!(term.titles, json!({ "de": "Gestaltung" }));

    app.delete(format!("/admin/taxonomies/topics/terms/{}", term.id))
        .acting_as(&librarian)
        .await
        .assert_redirect_to("/admin/taxonomies/topics/terms")
        .assert_session_has("status", "terms.deleted");

    assert_eq!(Term::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn an_entrys_field_offers_terms_and_takes_new_ones(app: Application) -> laravel::Result<()> {
    let writer = with_role("writer").await?;
    let librarian = with_role("librarian").await?;
    let rust = term("topics", "Rust").await?;
    let css = term("topics", "CSS").await?;

    term("tags", "Rusty").await?;

    app.get("/admin/collections/posts/entries/create")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.type", "terms")
        .equals("collection.tabs.0.fields.0.taxonomy", "topics");

    app.get("/admin/taxonomies/topics/term-options?search=ru")
        .acting_as(&writer)
        .await
        .assert_ok()
        .assert_json(json!([{ "id": rust.id, "title": "Rust" }]));

    app.get(format!(
        "/admin/taxonomies/topics/term-options?ids={},{}",
        css.id, rust.id
    ))
    .acting_as(&writer)
    .await
    .assert_json(json!([{ "id": css.id, "title": "CSS" }, { "id": rust.id, "title": "Rust" }]));

    // Only someone who edits terms adds one from the field.
    app.post("/admin/taxonomies/topics/term-options")
        .acting_as(&writer)
        .json(json!({ "title": "Go" }))
        .await
        .assert_forbidden();

    app.post("/admin/taxonomies/topics/term-options")
        .acting_as(&librarian)
        .json(json!({ "title": "Go" }))
        .await
        .assert_ok()
        .assert_json_path("title", "Go");

    assert!(Term::query().filter(Term::slug.eq("go")).exists().await?);

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn a_page_shows_the_terms_an_entry_holds(app: Application) -> laravel::Result<()> {
    let writer = with_role("writer").await?;
    let rust = term("topics", "Rust").await?;
    let css = term("topics", "CSS").await?;
    let go = term("topics", "Go").await?;
    let tag = term("tags", "Beginner").await?;
    let save = |topics: Value| {
        app.post("/admin/collections/posts/entries")
            .acting_as(&writer)
            .json(json!({
                "title": "Hello",
                "slug": "hello",
                "published": true,
                "data": { "topics": topics, "rows": [{ "tags": [tag.id, rust.id, 999] }] },
            }))
            .header("x-inertia", "true")
    };

    save(json!([rust.id, css.id, go.id]))
        .await
        .assert_invalid_messages(&[("data.topics", "validation.too_many")]);
    save(json!(["rust"]))
        .await
        .assert_invalid_messages(&[("data.topics", "validation.invalid")]);

    save(json!([css.id, rust.id, css.id]))
        .await
        .assert_session_has("status", "entries.created");

    app.get("/posts/hello").await.assert_ok().assert_see_html(
        "<a class=\"rounded-full border border-line px-3 py-1 text-sm no-underline\" href=\"/topics/css\">CSS</a>",
    );

    let drawn = app::pages::draw("/posts/hello", 1).await?.unwrap();

    // In the order the editor chose, each term once.
    assert_eq!(drawn.data.pointer("/entry/topics/0/slug"), Some(&json!("css")));
    assert_eq!(drawn.data.pointer("/entry/topics/1/url"), Some(&json!("/topics/rust")));
    assert_eq!(drawn.data.pointer("/entry/topics/2"), None);
    // A term of another taxonomy and one that's gone are left out; a taxonomy without an address has no pages.
    assert_eq!(
        drawn.data.pointer("/entry/rows/0/tags"),
        Some(&json!([{ "id": tag.id, "title": "Beginner", "slug": "beginner", "taxonomy": "tags", "url": null }]))
    );
    assert_eq!(drawn.data.pointer("/taxonomies/topics/0/title"), Some(&json!("CSS")));
    assert_eq!(drawn.data.pointer("/taxonomies/tags/0/slug"), Some(&json!("beginner")));

    rust.delete().await?;

    let drawn = app::pages::draw("/posts/hello", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/topics/1"), None);

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn a_term_has_a_page_that_lists_its_published_entries(app: Application) -> laravel::Result<()> {
    let rust = term("topics", "Rust").await?;
    let css = term("topics", "CSS").await?;

    term("tags", "Beginner").await?;
    rust.clone().update().titles(json!({ "de": "Rost" })).await?;

    post("Older", "2026-01-01", true, json!({ "topics": [rust.id] })).await?;
    post("Newer", "2026-02-01", true, json!({ "topics": [css.id, rust.id] })).await?;
    post("Draft", "2026-03-01", false, json!({ "topics": [rust.id] })).await?;
    post("Other", "2026-03-01", true, json!({ "topics": [css.id] })).await?;

    app.get("/topics/rust")
        .await
        .assert_ok()
        .assert_see_in_order(&["Rust", "Newer", "Older"])
        .assert_dont_see("Draft")
        .assert_dont_see("Other");

    let drawn = app::pages::draw("/topics/rust", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.term");
    assert_eq!(drawn.data.pointer("/term/title"), Some(&json!("Rust")));
    assert_eq!(drawn.data.pointer("/taxonomy/url"), Some(&json!("/topics")));
    assert_eq!(drawn.data.pointer("/entries/0/url"), Some(&json!("/posts/newer")));
    assert_eq!(drawn.data.pointer("/entries/0/topics/0/title"), Some(&json!("CSS")));
    assert_eq!(drawn.data.pointer("/pagination/total"), Some(&json!(2)));
    assert_eq!(drawn.data.pointer("/seo/page_title"), Some(&json!("Rust")));

    // Another website calls the term by its own name and lists its own entries.
    app.get("/de/topics/rust")
        .await
        .assert_ok()
        .assert_see("Rost")
        .assert_dont_see("Newer");

    app.get("/topics")
        .await
        .assert_ok()
        .assert_see_in_order(&["Topics", "CSS", "Rust"])
        .assert_see_html("href=\"/topics/css\"");

    app.get("/topics/unknown").await.assert_not_found();
    app.get("/topics/rust?page=2").await.assert_not_found();
    // Tags have no address, so they have no pages.
    app.get("/tags/beginner").await.assert_not_found();

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("/topics</loc>")
        .assert_see("/topics/rust</loc><lastmod>");

    Ok(())
}

#[laravel::test(app = app_with_taxonomies)]
async fn a_template_lists_the_entries_that_hold_a_term(_app: Application) -> laravel::Result<()> {
    let rust = term("topics", "Rust").await?;
    let css = term("topics", "CSS").await?;

    post("One", "2026-01-01", true, json!({ "topics": [rust.id] })).await?;
    post("Two", "2026-02-01", true, json!({ "topics": [css.id] })).await?;

    let collections = Collection::all().await?;
    let websites = app::websites::Website::all().await?;
    let data = json!({
        "term": { "slug": "css" },
        "taxonomies": { "topics": [{ "title": "CSS", "url": "/topics/css" }] },
    });
    let html = app::lists::draw(&collections, "tests::terms", data, &websites[0])
        .await?
        .html;

    assert!(html.contains("[One]") && !html.contains("[Two]"), "{html}");
    assert!(html.contains("<Two>") && !html.contains("<One>"), "{html}");
    assert!(!html.contains('!'), "{html}");
    assert!(html.contains("(CSS:/topics/css)"), "{html}");

    Ok(())
}

#[test]
fn a_terms_field_needs_a_taxonomy() {
    let problem =
        Collection::parse("posts", "title: Posts\nfields:\n  - handle: topics\n    type: terms\n").unwrap_err();

    assert!(problem.contains("needs a `taxonomy`"), "{problem}");
}
