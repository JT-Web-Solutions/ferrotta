use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::models::{Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder starts empty and belongs to one test, because these tests write collections.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "content-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

fn articles() -> serde_json::Value {
    json!({
        "handle": "articles",
        "title": { "en": "Articles", "de": "Artikel" },
    })
}

#[laravel::test(app = app_with_own_content)]
async fn a_collection_can_be_created(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/collections/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Collections/Create");

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "collections.created");

    let collection = Collection::find("articles").await?.unwrap();

    assert_eq!(collection.title.in_locale("de"), "Artikel");
    assert!(collection.fields.is_empty());

    app.get("/admin/collections/articles/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Collections/Edit")
        .equals("collection.handle", "articles")
        .equals("collection.title.en", "Articles")
        .equals("collection.title.de", "Artikel")
        .equals("entries", 0);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_collection_needs_a_name_and_a_free_handle(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await;

    app.post("/admin/collections")
        .acting_as(&user)
        .form([("handle", "articles"), ("title[en]", ""), ("title[de]", "Artikel")])
        .await
        .assert_invalid_messages(&[
            ("handle", "validation.collection_taken"),
            ("title.en", "validation.required"),
        ]);

    app.post("/admin/collections")
        .acting_as(&user)
        .form([("handle", "../Pages"), ("title[en]", "Pages")])
        .await
        .assert_invalid_messages(&[("handle", "validation.collection_handle")]);

    assert!(Collection::find("pages").await?.is_none());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn fields_are_saved_in_the_order_they_were_arranged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await;

    app.put("/admin/collections/articles")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Articles", "de": "" },
            "tabs": [{ "title": { "en": "", "de": "" }, "fields": [
                {
                    "handle": "category",
                    "type": "select",
                    "label": { "en": "Category", "de": "Kategorie" },
                    "instructions": { "en": "", "de": "" },
                    "required": true,
                    "options": [
                        { "value": "news", "label": { "en": "News", "de": "Neuigkeiten" } },
                        { "value": "guide", "label": { "en": "", "de": "" } },
                    ],
                },
                {
                    "handle": "body",
                    "type": "richtext",
                    "label": { "en": "", "de": "" },
                    "instructions": { "en": "The article's text.", "de": "" },
                    "required": false,
                    "options": [],
                },
            ] }],
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "collections.updated");

    app.get("/admin/collections/articles/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.title.de", "")
        .equals("collection.tabs.0.fields.0.handle", "category")
        .equals("collection.tabs.0.fields.0.required", true)
        .equals("collection.tabs.0.fields.0.label.de", "Kategorie")
        .equals("collection.tabs.0.fields.0.options.0.value", "news")
        .equals("collection.tabs.0.fields.0.options.1.value", "guide")
        .equals("collection.tabs.0.fields.0.options.1.label.en", "guide")
        .equals("collection.tabs.0.fields.1.handle", "body")
        .equals("collection.tabs.0.fields.1.type", "richtext")
        .equals("collection.tabs.0.fields.1.instructions.en", "The article's text.");

    // The entry form follows the blueprint.
    app.get("/admin/collections/articles/entries/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.label", "Category")
        .equals("collection.tabs.0.fields.1.label", "Body");

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn invalid_fields_are_reported_where_they_are(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await;

    app.put("/admin/collections/articles")
        .acting_as(&user)
        .form([
            ("title[en]", "Articles"),
            ("tabs[0][fields][0][handle]", "title"),
            ("tabs[0][fields][0][type]", "text"),
            ("tabs[0][fields][1][handle]", "Summary Text"),
            ("tabs[0][fields][1][type]", "textarea"),
            ("tabs[0][fields][2][handle]", "kind"),
            ("tabs[0][fields][2][type]", "select"),
            ("tabs[0][fields][3][handle]", "kind"),
            ("tabs[0][fields][3][type]", "gallery"),
            ("tabs[0][fields][4][handle]", "related"),
            ("tabs[0][fields][4][type]", "entries"),
            ("tabs[0][fields][5][handle]", "rows"),
            ("tabs[0][fields][5][type]", "group"),
            ("tabs[0][fields][6][handle]", "narrow"),
            ("tabs[0][fields][6][type]", "text"),
            ("tabs[0][fields][6][width]", "40"),
        ])
        .await
        .assert_invalid_messages(&[
            ("tabs.0.fields.0.handle", "validation.field_handle_reserved"),
            ("tabs.0.fields.1.handle", "validation.field_handle"),
            ("tabs.0.fields.2.options", "validation.options_required"),
            ("tabs.0.fields.3.handle", "validation.field_handle_taken"),
            ("tabs.0.fields.3.type", "validation.invalid"),
            ("tabs.0.fields.4.collection", "validation.required"),
            ("tabs.0.fields.5.fields", "validation.fields_required"),
            ("tabs.0.fields.6.width", "validation.invalid"),
        ]);

    assert!(Collection::find("articles").await?.unwrap().fields.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn tabs_widths_and_groups_are_saved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let texts = |en: &str| json!({ "en": en, "de": "" });

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await;

    app.put("/admin/collections/articles")
        .acting_as(&user)
        .json(json!({
            "title": texts("Articles"),
            "tabs": [
                {
                    "title": texts("Main"),
                    "fields": [
                        { "handle": "intro_heading", "type": "section", "label": texts("Introduction"), "required": true },
                        { "handle": "subtitle", "type": "text", "width": 50 },
                        { "handle": "cover", "type": "image", "width": 50 },
                    ],
                },
                {
                    "title": texts("More"),
                    "fields": [
                        { "handle": "related", "type": "entries", "collection": "articles", "max": 3 },
                        {
                            "handle": "downloads",
                            "type": "group",
                            "max": 5,
                            "fields": [
                                { "handle": "label", "type": "text", "required": true, "width": 66 },
                                { "handle": "size", "type": "number", "width": 33 },
                            ],
                        },
                    ],
                },
            ],
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "collections.updated");

    app.get("/admin/collections/articles/entries/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.title", "Main")
        .equals("collection.tabs.0.fields.0.type", "section")
        .equals("collection.tabs.0.fields.0.required", false)
        .equals("collection.tabs.0.fields.1.width", 50)
        .equals("collection.tabs.1.title", "More")
        .equals("collection.tabs.1.fields.0.collection", "articles")
        .equals("collection.tabs.1.fields.0.max", 3)
        .equals("collection.tabs.1.fields.1.fields.0.handle", "label")
        .equals("collection.tabs.1.fields.1.fields.0.width", 66);

    app.get("/admin/collections")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collections.0.fields", 4);

    // Several tabs each need a name, and a group can't hold another group.
    app.put("/admin/collections/articles")
        .acting_as(&user)
        .json(json!({
            "title": texts("Articles"),
            "tabs": [
                { "title": texts(""), "fields": [] },
                {
                    "title": texts("More"),
                    "fields": [{
                        "handle": "rows",
                        "type": "group",
                        "fields": [{ "handle": "inner", "type": "group" }, { "handle": "title", "type": "text" }],
                    }],
                },
            ],
        }))
        .await
        .assert_invalid(&["tabs.0.title.en", "tabs.1.fields.0.fields.0.type"])
        .assert_valid(&["tabs.1.fields.0.fields.1.handle"]);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn deleting_a_collection_removes_its_entries(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/collections")
        .acting_as(&user)
        .json(articles())
        .header("x-inertia", "true")
        .await;

    Entry::factory()
        .count(2)
        .state(|entry, _| entry.collection("articles"))
        .create()
        .await?;
    Entry::factory()
        .state(|entry, _| entry.collection("pages"))
        .create()
        .await?;

    app.delete("/admin/collections/articles")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/collections")
        .assert_session_has("status", "collections.deleted");

    assert!(Collection::find("articles").await?.is_none());
    app.assert_database_count("entries", 1).await;

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_collection_can_be_given_an_address_on_the_site(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let save = |handle: &'static str, route: serde_json::Value| {
        app.put(format!("/admin/collections/{handle}"))
            .acting_as(&user)
            .json(json!({ "title": { "en": "Articles" }, "route": route }))
            .header("x-inertia", "true")
    };

    for handle in ["articles", "news"] {
        app.post("/admin/collections")
            .acting_as(&user)
            .json(json!({ "handle": handle, "title": { "en": "Articles" } }))
            .await;
    }

    save("articles", json!("/blog/{slug}"))
        .await
        .assert_session_has("status", "collections.updated");

    assert_eq!(
        Collection::find("articles").await?.unwrap().route.as_deref(),
        Some("/blog/{slug}")
    );

    app.get("/admin/collections/articles/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.route", "/blog/{slug}");

    save("articles", json!("/blog"))
        .await
        .assert_invalid_messages(&[("route", "validation.route")]);
    save("articles", json!("/admin/{slug}"))
        .await
        .assert_invalid_messages(&[("route", "validation.route_reserved")]);
    save("news", json!("/blog/{slug}"))
        .await
        .assert_invalid_messages(&[("route", "validation.route_taken")]);

    // The list of a collection's entries lives at the address's folder, so it needs one.
    let list = |route: serde_json::Value| {
        app.put("/admin/collections/articles")
            .acting_as(&user)
            .json(json!({ "title": { "en": "Articles" }, "route": route, "list": true }))
            .header("x-inertia", "true")
    };

    list(json!("/blog/{slug}"))
        .await
        .assert_session_has("status", "collections.updated");

    let saved = Collection::find("articles").await?.unwrap();

    assert_eq!(saved.list_path(), Some("/blog"));

    app.get("/admin/collections/articles/entries")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.list_url", "/blog");

    for route in [json!("/{slug}"), json!(null)] {
        list(route)
            .await
            .assert_invalid_messages(&[("list", "validation.list_route")]);
    }

    // An address left empty takes the pages away again.
    save("articles", json!(null))
        .await
        .assert_session_has("status", "collections.updated");

    assert_eq!(Collection::find("articles").await?.unwrap().route, None);

    Ok(())
}
