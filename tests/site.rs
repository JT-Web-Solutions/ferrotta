use app::content::Collection;
use app::models::Entry;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

#[laravel::test]
async fn a_published_entry_has_a_page_at_its_collections_route(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .title("Hello world")
                .slug("hello-world")
                .published(true)
                .template(Some("entry".to_owned()))
                .data(json!({ "subtitle": "A first post", "body": "Some **bold** text.", "category": "news" }))
        })
        .create()
        .await?;

    app.get("/articles/hello-world")
        .await
        .assert_ok()
        .assert_see("A first post")
        .assert_see("<strong>bold</strong>");

    let drawn = app::pages::draw("/articles/hello-world", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.entry");
    assert_eq!(drawn.data.pointer("/entry/title"), Some(&json!("Hello world")));
    assert_eq!(drawn.data.pointer("/entry/url"), Some(&json!("/articles/hello-world")));
    assert_eq!(drawn.data.pointer("/entry/category/label"), Some(&json!("News")));
    assert_eq!(drawn.data.pointer("/collection/handle"), Some(&json!("articles")));

    Ok(())
}

#[laravel::test]
async fn html_written_into_markdown_is_shown_as_text(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .slug("script")
                .published(true)
                .data(json!({ "body": "<script>alert(1)</script>" }))
        })
        .create()
        .await?;

    app.get("/articles/script")
        .await
        .assert_ok()
        .assert_see_html("&lt;script&gt;alert(1)&lt;/script&gt;")
        .assert_dont_see_html("<script>alert(1)</script>");

    Ok(())
}

#[laravel::test]
async fn drafts_and_scheduled_entries_have_no_page(app: Application) -> laravel::Result<()> {
    let far_ahead: Timestamp = "2999-01-01T09:00:00Z".parse().unwrap();

    Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("draft"))
        .create()
        .await?;
    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .slug("scheduled")
                .publish_at(Some(far_ahead))
        })
        .create()
        .await?;

    app.get("/articles/draft").await.assert_not_found();
    app.get("/articles/scheduled").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn an_entry_only_answers_at_its_own_collections_route(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("hello").published(true))
        .create()
        .await?;

    app.get("/hello").await.assert_not_found();
    app.get("/articles/hello/more").await.assert_not_found();
    app.get("/articles/missing").await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn the_entry_named_home_answers_at_the_top_of_the_site(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_ok().assert_inertia().component("Welcome");

    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("pages")
                .title("Welcome home")
                .slug("home")
                .published(true)
        })
        .create()
        .await?;

    app.get("/").await.assert_ok().assert_see("Welcome home");

    let drawn = app::pages::draw("/", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.pages");
    assert_eq!(drawn.data.pointer("/entry/url"), Some(&json!("/")));

    Ok(())
}

#[laravel::test]
async fn the_admin_is_not_an_entrys_page(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| entry.collection("pages").slug("admin").published(true))
        .create()
        .await?;

    app.get("/admin").await.assert_redirect();

    Ok(())
}

#[test]
fn a_route_ends_in_the_slug_and_stays_clear_of_the_admin() {
    for route in ["/{slug}", "/blog/{slug}", "/news/2026/{slug}"] {
        assert!(Collection::is_route(route), "{route}");
    }

    for route in [
        "",
        "/",
        "blog/{slug}",
        "/blog",
        "/{slug}/more",
        "/Blog/{slug}",
        "/blog//{slug}",
        "/a b/{slug}",
    ] {
        assert!(!Collection::is_route(route), "{route}");
    }

    assert!(Collection::is_reserved_route("/admin/{slug}"));
    assert!(!Collection::is_reserved_route("/administration/{slug}"));
}

#[test]
fn a_collection_without_a_route_has_no_pages() {
    let collection = Collection::parse("notes", "title: Notes").unwrap();

    assert_eq!(collection.url_for("hello"), None);
    assert_eq!(collection.slug_for("/hello"), None);

    assert!(Collection::parse("notes", "title: Notes\nroute: /admin/{slug}").is_err());
}

#[laravel::test]
async fn the_admin_knows_where_an_entrys_page_is(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let draft = Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("draft"))
        .create()
        .await?;
    let published = Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("live").published(true))
        .create()
        .await?;

    app.get(format!("/admin/collections/articles/entries/{}/edit", published.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.route", "/articles/{slug}")
        .equals("entry.published", true);

    app.get(format!("/admin/collections/articles/entries/{}/edit", draft.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entry.published", false);

    Ok(())
}

#[laravel::test]
async fn an_entry_can_choose_the_template_of_its_page(app: Application) -> laravel::Result<()> {
    let user = app::models::User::factory().create().await?;
    let save = |template: serde_json::Value| {
        app.post("/admin/collections/articles/entries")
            .acting_as(&user)
            .json(json!({ "title": "Hello", "published": true, "template": template, "data": { "body": "Text" } }))
            .header("x-inertia", "true")
    };

    app.get("/admin/collections/articles/entries/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(
            "templates",
            json!(["articles", "comparisons", "entry", "features", "pages"]),
        );

    // The layout frames pages and is no page itself; other names must be files in the folder.
    for template in ["layout", "missing", "../app"] {
        save(json!(template))
            .await
            .assert_invalid_messages(&[("template", "validation.template")]);
    }

    save(json!("entry"))
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert_eq!(entry.template.as_deref(), Some("entry"));

    app.get("/articles/hello").await.assert_ok();

    let drawn = app::pages::draw("/articles/hello", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.entry");

    Ok(())
}

#[laravel::test]
async fn a_page_falls_back_when_its_template_is_gone(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("articles")
                .slug("hello")
                .published(true)
                .template(Some("removed".to_owned()))
        })
        .create()
        .await?;

    app.get("/articles/hello").await.assert_ok();

    let drawn = app::pages::draw("/articles/hello", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.articles");

    Ok(())
}

async fn article(number: u32, published: bool) -> laravel::Result<Entry> {
    let at: Timestamp = format!("2026-01-{number:02}T09:00:00Z").parse().unwrap();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title(format!("Article {number}"))
                .slug(format!("article-{number}"))
                .published(published)
                .publish_at(Some(at))
                .data(json!({ "category": "news" }))
        })
        .create()
        .await
}

#[laravel::test]
async fn a_collection_lists_its_published_entries_newest_first(app: Application) -> laravel::Result<()> {
    for number in 1..=12 {
        article(number, true).await?;
    }

    article(13, false).await?;

    app.get("/articles")
        .await
        .assert_ok()
        .assert_see("Article 12")
        .assert_dont_see("Article 13");

    let drawn = app::pages::draw("/articles", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.articles-list");
    assert_eq!(drawn.data.pointer("/collection/url"), Some(&json!("/articles")));
    assert_eq!(drawn.data.pointer("/entries/0/title"), Some(&json!("Article 12")));
    assert_eq!(
        drawn.data.pointer("/entries/0/url"),
        Some(&json!("/articles/article-12"))
    );
    assert_eq!(drawn.data.pointer("/entries/0/category/label"), Some(&json!("News")));
    assert_eq!(drawn.data.pointer("/entries/9/title"), Some(&json!("Article 3")));
    assert_eq!(drawn.data.pointer("/entries/10"), None);
    assert_eq!(drawn.data.pointer("/pagination/page"), Some(&json!(1)));
    assert_eq!(drawn.data.pointer("/pagination/pages"), Some(&json!(2)));
    assert_eq!(drawn.data.pointer("/pagination/total"), Some(&json!(12)));

    app.get("/articles/?page=2").await.assert_ok();

    let drawn = app::pages::draw("/articles/", 2).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entries/0/title"), Some(&json!("Article 2")));
    assert_eq!(drawn.data.pointer("/entries/1/title"), Some(&json!("Article 1")));
    assert_eq!(drawn.data.pointer("/entries/2"), None);

    app.get("/articles?page=3").await.assert_not_found();

    // An entry's page knows the way back to the list.
    app.get("/articles/article-1")
        .await
        .assert_ok()
        .assert_see_html("href=\"/articles\"");

    let drawn = app::pages::draw("/articles/article-1", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/collection/url"), Some(&json!("/articles")));

    Ok(())
}

#[laravel::test]
async fn a_list_without_entries_is_still_a_page(app: Application) -> laravel::Result<()> {
    app.get("/articles").await.assert_ok();

    let drawn = app::pages::draw("/articles", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.articles-list");
    assert_eq!(drawn.data.pointer("/pagination/total"), Some(&json!(0)));

    Ok(())
}

#[laravel::test]
async fn the_list_templates_are_no_choice_for_an_entry(_app: Application) -> laravel::Result<()> {
    assert!(!app::site::templates().await?.iter().any(|name| name == "list"));

    Ok(())
}
