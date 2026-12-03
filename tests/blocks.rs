use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::models::{Asset, Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

const LANDING_PAGES: &str = "
title: Landing pages
route: /landing/{slug}
fields:
  - handle: content
    type: blocks
    max: 3
    sets:
      - handle: text
        label:
          en: Text
          de: Text
        fields:
          - handle: heading
            type: text
            required: true
          - handle: body
            type: markdown
      - handle: gallery
        fields:
          - handle: pictures
            type: images
      - handle: divider
";

/// An application whose content folder belongs to one test. Its landing pages are built from
/// at most three blocks: text, a gallery, or a divider.
fn app_with_landing_pages() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "blocks-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(folder.join("collections/landing.yaml"), LANDING_PAGES).unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

#[laravel::test(app = app_with_landing_pages)]
async fn a_collection_can_offer_kinds_of_blocks(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let save = |field: serde_json::Value| {
        app.put("/admin/collections/landing")
            .acting_as(&user)
            .json(json!({
                "title": { "en": "Landing pages" },
                "route": "/landing/{slug}",
                "tabs": [{ "fields": [field] }],
            }))
            .header("x-inertia", "true")
    };

    save(json!({ "handle": "content", "type": "blocks", "sets": [] }))
        .await
        .assert_invalid_messages(&[("tabs.0.fields.0.sets", "validation.sets_required")]);

    save(json!({
        "handle": "content",
        "type": "blocks",
        "sets": [
            { "handle": "quote", "fields": [
                // A block keeps its kind under `type`, and holds neither groups nor blocks.
                { "handle": "type", "type": "text" },
                { "handle": "rows", "type": "group" },
                { "handle": "more", "type": "blocks" },
            ] },
            { "handle": "quote" },
            { "handle": "Not a handle" },
            {},
        ],
    }))
    .await
    .assert_invalid_messages(&[
        (
            "tabs.0.fields.0.sets.0.fields.0.handle",
            "validation.field_handle_taken",
        ),
        ("tabs.0.fields.0.sets.0.fields.1.type", "validation.invalid"),
        ("tabs.0.fields.0.sets.0.fields.2.type", "validation.invalid"),
        ("tabs.0.fields.0.sets.1.handle", "validation.set_handle_taken"),
        ("tabs.0.fields.0.sets.2.handle", "validation.field_handle"),
        ("tabs.0.fields.0.sets.3.handle", "validation.required"),
    ]);

    save(json!({
        "handle": "content",
        "type": "blocks",
        "max": 10,
        "sets": [
            {
                "handle": "quote",
                "label": { "en": "Quote", "de": "Zitat" },
                "fields": [
                    { "handle": "text", "type": "textarea", "required": true },
                    { "handle": "author", "type": "text", "width": 50 },
                ],
            },
            { "handle": "divider" },
        ],
    }))
    .await
    .assert_session_has("status", "collections.updated");

    let field = Collection::find("landing").await?.unwrap().fields.remove(0);

    assert_eq!(field.max, Some(10));
    assert_eq!(field.sets.len(), 2);
    assert_eq!(field.sets[0].fields[1].width, 50);

    app.get("/admin/collections/landing/entries/create")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.type", "blocks")
        .equals("collection.tabs.0.fields.0.sets.0.handle", "quote")
        .equals("collection.tabs.0.fields.0.sets.0.label", "Zitat")
        .equals("collection.tabs.0.fields.0.sets.0.fields.0.handle", "text")
        // A kind without a name of its own is called by its handle.
        .equals("collection.tabs.0.fields.0.sets.1.label", "Divider");

    app.get("/admin/collections/landing/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.sets.0.label.de", "Zitat")
        .equals("collection.tabs.0.fields.0.sets.0.fields.1.handle", "author");

    Ok(())
}

#[laravel::test(app = app_with_landing_pages)]
async fn an_entry_keeps_its_blocks_in_order_each_with_the_fields_of_its_kind(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let save = |blocks: serde_json::Value| {
        app.post("/admin/collections/landing/entries")
            .acting_as(&user)
            .json(json!({ "title": "Spring sale", "data": { "content": blocks } }))
            .header("x-inertia", "true")
    };

    save(json!("a text")).await.assert_invalid(&["data.content"]);

    // Problems are reported at the block's place among those that were sent.
    save(json!([
        { "type": "gone" },
        { "type": "text", "heading": "  " },
        { "type": "gallery", "pictures": ["x"] },
    ]))
    .await
    .assert_invalid_messages(&[
        ("data.content.1.heading", "validation.required"),
        ("data.content.2.pictures", "validation.invalid"),
    ]);

    let divider = json!({ "type": "divider" });

    save(json!([divider, divider, divider, divider]))
        .await
        .assert_invalid_messages(&[("data.content", "validation.too_many")]);

    save(json!([
        { "type": "gallery", "pictures": [2, "1", 2], "heading": "not a gallery's field" },
        // A kind the collection no longer offers is dropped and doesn't count.
        { "type": "gone", "heading": "Old" },
        { "heading": "No kind" },
        { "type": "text", "heading": " Welcome ", "body": "Some **bold** text." },
        { "type": "divider", "anything": true },
    ]))
    .await
    .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert_eq!(
        entry.data["content"],
        json!([
            { "type": "gallery", "pictures": [2, 1] },
            { "type": "text", "heading": "Welcome", "body": "Some **bold** text." },
            { "type": "divider" },
        ])
    );

    Ok(())
}

#[laravel::test(app = app_with_landing_pages)]
async fn a_page_gets_its_blocks_with_their_kind_and_prepared_values(app: Application) -> laravel::Result<()> {
    let pier = Asset::factory()
        .state(|asset, _| asset.name("Pier.png"))
        .create()
        .await?;
    let pier_id = pier.id;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("landing")
                .title("Spring sale")
                .slug("spring-sale")
                .published(true)
                .data(json!({ "content": [
                    { "type": "text", "heading": "Welcome", "body": "Some **bold** text." },
                    { "type": "gone", "heading": "Old" },
                    { "type": "gallery", "pictures": [pier_id] },
                    { "type": "divider" },
                ] }))
        })
        .create()
        .await?;

    // The stock template shows each block's fields one after the other.
    app.get("/landing/spring-sale")
        .await
        .assert_ok()
        .assert_see("Welcome")
        .assert_see("<strong>bold</strong>")
        .assert_see(&format!("/img/{pier_id}/"))
        .assert_dont_see("Old");

    let drawn = app::pages::draw("/landing/spring-sale", 1).await?.unwrap();
    let block = |pointer: &str| drawn.data.pointer(&format!("/entry/content/{pointer}")).cloned();

    assert_eq!(block("0/type"), Some(json!("text")));
    assert_eq!(block("0/heading"), Some(json!("Welcome")));
    assert_eq!(block("1/type"), Some(json!("gallery")));
    assert_eq!(block("1/pictures/0/name"), Some(json!("Pier.png")));
    assert_eq!(block("2"), Some(json!({ "type": "divider" })));
    assert_eq!(block("3"), None);

    // The asset knows the entry that shows it in a block.
    let user = User::factory().create().await?;

    app.get(format!("/admin/assets/{pier_id}/edit"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Spring sale");

    Ok(())
}
