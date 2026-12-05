use app::content::Collection;
use app::models::Entry;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

/// An application that also knows the templates in `tests/fixtures/views`, as `tests::{name}`.
fn app_with_test_templates() -> Application {
    app::testing::configure()
        .with_views(|views, _| {
            views.namespace("tests", "tests/fixtures/views");
        })
        .create()
}

async fn article(title: &'static str, day: &'static str, data: Value) -> laravel::Result<Entry> {
    let published: Timestamp = format!("{day}T09:00:00Z").parse().unwrap();

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title(title)
                .slug(title.to_lowercase())
                .published(true)
                .publish_at(Some(published))
                .data(data.clone())
        })
        .create()
        .await
}

async fn drawn(template: &str, data: Value) -> laravel::Result<String> {
    let collections = Collection::all().await?;

    let websites = app::websites::Website::all().await?;

    Ok(app::lists::draw(&collections, template, data, &websites[0]).await?.html)
}

#[laravel::test(app = app_with_test_templates)]
async fn a_template_lists_the_entries_of_any_collection(_app: Application) -> laravel::Result<()> {
    article(
        "Beta",
        "2026-01-02",
        json!({ "published_on": "2026-03-01", "category": "news" }),
    )
    .await?;
    article(
        "alpha",
        "2026-01-03",
        json!({ "published_on": "2026-01-01", "featured": true }),
    )
    .await?;
    article("Gamma", "2026-01-01", json!({ "published_on": "2026-02-01" })).await?;

    Entry::factory()
        .state(|entry, _| entry.collection("articles").title("Draft"))
        .create()
        .await?;

    for title in ["Imprint", "About"] {
        Entry::factory()
            .state(move |entry, _| entry.collection("pages").title(title).published(true))
            .create()
            .await?;
    }

    let html = drawn("tests::lists", json!({})).await?;

    assert!(
        html.contains("newest:[alpha|/articles/alpha|][Beta|/articles/beta|News]."),
        "{html}"
    );
    assert!(html.contains("by-title:[alpha][Beta][Gamma]."), "{html}");
    assert!(html.contains("by-date:[Gamma][alpha]."), "{html}");
    assert!(html.contains("featured:[alpha]."), "{html}");
    // A list asked for inside another list is there once the outer one is.
    assert!(html.contains("nested:[About][Imprint]."), "{html}");

    Ok(())
}

#[laravel::test(app = app_with_test_templates)]
async fn a_list_that_cant_be_put_together_says_why(_app: Application) -> laravel::Result<()> {
    for (data, problem) in [
        (json!({ "collection": "nothing", "sort": "title" }), "no collection"),
        (
            json!({ "collection": "articles", "sort": "price" }),
            "`price`, which is no field",
        ),
    ] {
        let error = drawn("tests::broken-list", data).await.unwrap_err().to_string();

        assert!(error.contains(problem), "{error}");
    }

    Ok(())
}

#[laravel::test]
async fn pages_without_lists_are_answered_as_before(app: Application) -> laravel::Result<()> {
    article("Hello", "2026-01-01", json!({ "body": "Text" })).await?;

    app.get("/articles/hello").await.assert_ok();

    let drawn = app::pages::draw("/articles/hello", 1).await?.unwrap();

    assert_eq!(drawn.template, "site.articles");
    assert_eq!(drawn.data.pointer("/entry/title"), Some(&json!("Hello")));

    Ok(())
}
