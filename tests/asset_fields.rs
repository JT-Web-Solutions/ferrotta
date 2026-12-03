use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Asset, Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test. Its projects have a gallery of at
/// most three pictures and a list of downloads.
fn app_with_projects() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "asset-fields-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(
        folder.join("collections/projects.yaml"),
        "title: Projects\nroute: /projects/{slug}\nfields:\n  - handle: gallery\n    type: images\n    max: 3\n  - handle: downloads\n    type: files\n  - handle: text\n    type: richtext\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn picture(name: &'static str) -> laravel::Result<Asset> {
    Asset::factory().state(move |asset, _| asset.name(name)).create().await
}

async fn pdf(name: &'static str) -> laravel::Result<Asset> {
    Asset::factory()
        .state(move |asset, _| asset.name(name).mime("application/pdf").size(1_500_000))
        .create()
        .await
}

#[laravel::test(app = app_with_projects)]
async fn a_collection_can_have_fields_for_several_pictures_and_files(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/admin/collections/projects")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Projects" },
            "route": "/projects/{slug}",
            "tabs": [{ "fields": [
                { "handle": "gallery", "type": "images", "max": 0 },
                { "handle": "downloads", "type": "files", "max": 5 },
            ] }],
        }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("tabs.0.fields.0.max", "validation.invalid")]);

    app.get("/admin/collections/projects/entries/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.type", "images")
        .equals("collection.tabs.0.fields.0.max", 3)
        .equals("collection.tabs.0.fields.1.type", "files");

    Ok(())
}

#[laravel::test(app = app_with_projects)]
async fn an_entry_keeps_its_files_in_the_order_they_were_given(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let save = |data: serde_json::Value| {
        app.post("/admin/collections/projects/entries")
            .acting_as(&user)
            .json(json!({ "title": "Harbor", "data": data }))
            .header("x-inertia", "true")
    };

    save(json!({ "gallery": [4, 3, 2, 1] }))
        .await
        .assert_invalid_messages(&[("data.gallery", "validation.too_many")]);

    save(json!({ "downloads": ["a file"] }))
        .await
        .assert_invalid_messages(&[("data.downloads", "validation.invalid")]);

    save(json!({ "gallery": [3, "1", 3, 2], "downloads": 7 }))
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert_eq!(entry.data["gallery"], json!([3, 1, 2]));
    assert_eq!(entry.data["downloads"], json!([7]));

    Ok(())
}

#[laravel::test(app = app_with_projects)]
async fn a_page_shows_its_gallery_and_its_downloads(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pier = picture("Pier.png").await?;
    let crane = picture("Crane.png").await?;
    let plan = pdf("Plan.pdf").await?;
    let gone = picture("Gone.png").await?;
    let (pier_id, crane_id, plan_id, gone_id) = (pier.id, crane.id, plan.id, gone.id);

    gone.delete().await?;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("projects")
                .title("Harbor")
                .slug("harbor")
                .published(true)
                .data(json!({
                    // A file that isn't a picture, and one that was deleted, are left out of a gallery.
                    "gallery": [crane_id, plan_id, gone_id, pier_id],
                    "downloads": [plan_id, crane_id],
                }))
        })
        .create()
        .await?;

    app.get("/projects/harbor")
        .await
        .assert_ok()
        // The stock template draws a grid of pictures and a list of links with their sizes.
        .assert_see_html("<div class=\"grid grid-cols-2")
        .assert_see(&format!("/img/{crane_id}/"))
        .assert_see("Plan.pdf")
        .assert_see("1.4 MB");

    let drawn = app::pages::draw("/projects/harbor", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/gallery/0/name"), Some(&json!("Crane.png")));
    assert_eq!(drawn.data.pointer("/entry/gallery/1/name"), Some(&json!("Pier.png")));
    assert_eq!(drawn.data.pointer("/entry/gallery/2"), None);
    assert_eq!(drawn.data.pointer("/entry/downloads/0/name"), Some(&json!("Plan.pdf")));
    assert_eq!(
        drawn.data.pointer("/entry/downloads/0/type"),
        Some(&json!("application/pdf"))
    );
    assert_eq!(drawn.data.pointer("/entry/downloads/0/is_image"), Some(&json!(false)));
    assert_eq!(drawn.data.pointer("/entry/downloads/1/name"), Some(&json!("Crane.png")));

    // A file knows the entries that show it in a list.
    app.get(format!("/admin/assets/{plan_id}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.0.title", "Harbor");

    // A files field chooses among everything, an images field among pictures.
    app.get("/admin/asset-options?kind=any&search=plan")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(1)
        .assert_json_path("0.name", "Plan.pdf");
    app.get("/admin/asset-options?search=plan")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(0);

    Ok(())
}

#[laravel::test(app = app_with_projects)]
async fn rich_text_keeps_tables_and_the_pictures_that_are_assets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pier = picture("Pier.png").await?.id;

    app.post("/admin/collections/projects/entries")
        .acting_as(&user)
        .json(json!({ "title": "Harbor", "data": { "text": format!(
            "<p>The pier</p>\
             <img src=\"/old/address.png\" data-asset=\"{pier}\" alt=\"a &gt; b\" onerror=\"alert(1)\">\
             <img src=\"https://elsewhere.example/tracker.gif\">\
             <table style=\"width: 10px\"><tbody><tr><th colspan=\"2\"><p>Berth</p></th></tr>\
             <tr><td><p>1</p></td><td><script>alert(1)</script><p>2</p></td></tr></tbody></table>"
        ) } }))
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();
    let text = entry.data["text"].as_str().unwrap();

    assert!(text.contains(&format!("data-asset=\"{pier}\"")));
    assert!(text.contains("<th colspan=\"2\"><p>Berth</p></th>"));
    assert!(!text.contains("elsewhere.example"));
    assert!(!text.contains("onerror"));
    assert!(!text.contains("script"));
    assert!(!text.contains("style"));

    // A picture alone is a text, an empty paragraph isn't.
    assert_eq!(app::richtext::clean("<p></p>"), "");
    assert_ne!(app::richtext::clean("<img src=\"/a.png\" data-asset=\"1\">"), "");
    assert_eq!(app::richtext::clean("<img src=\"/a.png\">"), "");

    Ok(())
}

#[laravel::test(app = app_with_projects)]
async fn a_page_shows_the_pictures_of_its_text_from_their_assets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let pier = Asset::factory()
        .state(|asset, _| asset.name("Pier.png").alt("The pier at dawn"))
        .create()
        .await?
        .id;
    let gone = picture("Gone.png").await?;
    let gone_id = gone.id;

    gone.delete().await?;

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("projects")
                .title("Harbor")
                .slug("harbor")
                .published(true)
                .data(json!({ "text": format!(
                    "<p>Before</p><img src=\"/old/address.png\" alt=\"old\" data-asset=\"{pier}\">\
                     <img src=\"/old/gone.png\" data-asset=\"{gone_id}\"><p>After</p>"
                ) }))
        })
        .create()
        .await?;

    let drawn = app::pages::draw("/projects/harbor", 1).await?.unwrap();
    let text = drawn
        .data
        .pointer("/entry/text")
        .and_then(|text| text.as_str())
        .unwrap();

    // The tag is written anew: the asset's current address and description, and a choice of sizes.
    assert!(text.starts_with("<p>Before</p><img src=\""));
    assert!(text.ends_with("<p>After</p>"));
    assert!(text.contains(&format!("/img/{pier}/")));
    assert!(text.contains("alt=\"The pier at dawn\""));
    assert!(text.contains("loading=\"lazy\""));
    assert!(!text.contains("/old/"));
    assert_eq!(text.matches("<img").count(), 1);

    app.get(format!("/admin/assets/{pier}/edit"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.0.title", "Harbor");

    Ok(())
}
