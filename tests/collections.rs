use app::content::Collection;
use app::models::{Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn guests_cannot_see_collections(app: Application) {
    app.get("/admin/collections").await.assert_redirect_to("/admin/login");
    app.get("/admin/collections/articles/entries")
        .await
        .assert_redirect_to("/admin/login");
}

#[laravel::test]
async fn collections_are_listed_with_their_entry_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    Entry::factory()
        .count(2)
        .state(|entry, _| entry.collection("articles"))
        .create()
        .await?;

    app.get("/admin/collections")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .component("Admin/Collections/Index")
        .equals("collections.0.handle", "articles")
        .equals("collections.0.title", "Artikel")
        .equals("collections.0.entries", 2)
        .equals("collections.1.handle", "pages")
        .equals("collections.1.entries", 0);

    Ok(())
}

#[laravel::test]
async fn fields_are_described_in_the_admins_language(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/collections/articles/entries/create")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .component("Admin/Entries/Create")
        .equals("collection.title", "Artikel")
        .equals("collection.tabs.0.fields.0.label", "Subtitle")
        .equals("collection.tabs.0.fields.1.label", "Text")
        .equals("collection.tabs.0.fields.1.required", true)
        .equals("collection.tabs.0.fields.4.type", "select")
        .equals("collection.tabs.0.fields.4.options.0.label", "Neuigkeiten")
        .equals("collection.tabs.0.fields.4.options.1.label", "Guide");

    Ok(())
}

#[laravel::test]
async fn unknown_collections_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/collections/missing/entries")
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get("/admin/collections/..%2Fsecrets/entries")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[test]
fn a_collection_may_not_redefine_built_in_fields() {
    let problem = Collection::parse("pages", "title: Pages\nfields:\n  - handle: slug\n    type: text\n").unwrap_err();

    assert!(problem.contains("every entry already has a `slug`"), "{problem}");
}

#[test]
fn a_select_field_needs_options() {
    let problem =
        Collection::parse("pages", "title: Pages\nfields:\n  - handle: kind\n    type: select\n").unwrap_err();

    assert!(problem.contains("needs `options`"), "{problem}");
}

#[test]
fn entry_values_are_checked_against_the_fields() {
    let yaml = include_str!("fixtures/content/collections/articles.yaml");
    let collection = Collection::parse("articles", yaml).unwrap();

    let data = json!({
        "subtitle": "  Hello  ",
        "body": "# Text",
        "featured": true,
        "published_on": "2026-10-05",
        "category": "guide",
        "unknown": "dropped",
    });
    let stored = collection.validate(data.as_object().unwrap()).unwrap();

    assert_eq!(
        json!(stored),
        json!({
            "subtitle": "Hello",
            "body": "# Text",
            "featured": true,
            "published_on": "2026-10-05",
            "category": "guide",
            // The fields for search engines come with every collection that has pages.
            "meta_title": "",
            "meta_description": "",
            "og_image": null,
            "noindex": false,
        })
    );

    let data = json!({ "body": "Text", "published_on": "2026-02-30" });

    assert!(collection.validate(data.as_object().unwrap()).is_err());
}

#[test]
fn rich_text_is_cleaned_and_numbers_are_stored_as_numbers() {
    let yaml = "title: Products\nfields:\n  - handle: text\n    type: richtext\n    required: true\n  - handle: price\n    type: number\n";
    let collection = Collection::parse("products", yaml).unwrap();

    let data = json!({ "text": "<p onclick=\"x()\">Hello <strong>you</strong></p><script>alert(1)</script>", "price": "19,90" });
    let stored = collection.validate(data.as_object().unwrap()).unwrap();

    assert_eq!(
        json!(stored),
        json!({ "text": "<p>Hello <strong>you</strong></p>", "price": 19.9 })
    );

    // The empty paragraph an editor leaves behind is no content.
    let data = json!({ "text": "<p></p>", "price": "cheap" });

    assert!(collection.validate(data.as_object().unwrap()).is_err());

    let data = json!({ "text": "<p>Text</p>", "price": "" });
    let stored = collection.validate(data.as_object().unwrap()).unwrap();

    assert_eq!(stored["price"], json!(null));
}

#[test]
fn groups_and_links_are_checked_row_by_row() {
    let yaml = r"
title: Products
tabs:
  - title: Main
    fields:
      - handle: related
        type: entries
        collection: products
        max: 2
      - handle: photo
        type: image
  - title: Details
    fields:
      - handle: divider
        type: section
      - handle: specs
        type: group
        required: true
        fields:
          - handle: name
            type: text
            required: true
          - handle: value
            type: number
";
    let collection = Collection::parse("products", yaml).unwrap();

    let data = json!({
        "related": [3, "7", 3],
        "photo": "uploads/abc.png",
        "divider": "ignored",
        "specs": [{ "name": " Weight ", "value": "1,5", "unknown": true }, { "name": "Color" }],
    });
    let stored = collection.validate(data.as_object().unwrap()).unwrap();

    assert_eq!(
        json!(stored),
        json!({
            "related": [3, 7],
            "photo": "uploads/abc.png",
            "specs": [{ "name": "Weight", "value": 1.5 }, { "name": "Color", "value": null }],
        })
    );

    let too_many = json!({ "related": [1, 2, 3], "specs": [{ "name": "x" }] });
    let outside = json!({ "photo": "uploads/../.env", "specs": [{ "name": "x" }] });
    let no_rows = json!({ "specs": [] });
    let bad_row = json!({ "specs": [{ "name": "ok" }, { "name": "" }] });

    for invalid in [too_many, outside, no_rows, bad_row] {
        assert!(collection.validate(invalid.as_object().unwrap()).is_err(), "{invalid}");
    }
}
