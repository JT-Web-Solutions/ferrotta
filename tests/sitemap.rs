use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::models::{Entry, User};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

/// An application whose content folder belongs to one test. Its pages can hide themselves from
/// search engines, its articles have an overview page, and its notes have no pages at all.
fn content() -> PathBuf {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "sitemap-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::create_dir_all(folder.join("globals")).unwrap();

    for (file, yaml) in [
        (
            "pages",
            "title: Pages\nroute: /{slug}\nfields:\n- handle: noindex\n  type: toggle\n",
        ),
        ("articles", "title: Articles\nroute: /articles/{slug}\nlist: true\n"),
        ("notes", "title: Notes\n"),
    ] {
        std::fs::write(folder.join(format!("collections/{file}.yaml")), yaml).unwrap();
    }

    folder
}

fn app_with_a_site() -> Application {
    app::testing::configure()
        .with_env("CONTENT_PATH", content().to_str().unwrap())
        .with_env("APP_URL", "https://example.test")
        .create()
}

fn app_with_a_hidden_site() -> Application {
    let folder = content();

    std::fs::write(
        folder.join("globals/seo.yaml"),
        "title: Search engines\nfields:\n- handle: noindex\n  type: toggle\ndata:\n  noindex: true\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .with_env("APP_URL", "https://example.test")
        .create()
}

async fn entry(collection: &'static str, slug: &'static str, published: bool) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| entry.collection(collection).slug(slug).published(published))
        .create()
        .await
}

#[laravel::test(app = app_with_a_site)]
async fn the_sitemap_lists_what_visitors_can_open(app: Application) -> laravel::Result<()> {
    entry("pages", "home", true).await?;
    entry("pages", "about", true).await?;
    entry("pages", "draft", false).await?;
    entry("articles", "first", true).await?;
    entry("notes", "private", true).await?;

    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("pages")
                .slug("thanks")
                .published(true)
                .data(json!({ "noindex": true }))
        })
        .create()
        .await?;

    let today = Timestamp::from(laravel::now()).format("%Y-%m-%d").to_string();

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see_html(&format!(
            "<url><loc>https://example.test/</loc><lastmod>{today}</lastmod></url>"
        ))
        .assert_see_html("<loc>https://example.test/about</loc>")
        .assert_see_html("<loc>https://example.test/articles</loc>")
        .assert_see_html("<loc>https://example.test/articles/first</loc>")
        .assert_dont_see("draft")
        .assert_dont_see("thanks")
        .assert_dont_see("private");

    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8")
        .assert_see("Disallow: /admin")
        .assert_see("Sitemap: https://example.test/sitemap.xml");

    Ok(())
}

#[laravel::test(app = app_with_a_hidden_site)]
async fn a_hidden_site_has_no_sitemap(app: Application) -> laravel::Result<()> {
    entry("pages", "about", true).await?;

    app.get("/sitemap.xml").await.assert_not_found();

    app.get("/robots.txt")
        .await
        .assert_ok()
        .assert_see("Disallow: /admin")
        .assert_dont_see("Sitemap");

    Ok(())
}

#[laravel::test(app = app_with_a_site)]
async fn what_the_form_holds_can_be_previewed_without_saving(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let draft = Entry::factory()
        .state(|entry, _| entry.collection("pages").slug("soon").title("Coming soon"))
        .create()
        .await?;
    let preview = format!("/admin/collections/pages/entries/{}/preview", draft.id);

    app.post(&preview)
        .acting_as(&user)
        .json(json!({ "title": "Almost there", "slug": "soon", "data": { "noindex": true } }))
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_see("Almost there")
        .assert_dont_see("Coming soon");

    // What can't be saved isn't drawn either.
    app.post(&preview)
        .acting_as(&user)
        .json(json!({ "title": "", "slug": "Not A Slug" }))
        .await
        .assert_status(422);

    let kept = draft.fresh().await?.unwrap();

    assert_eq!(kept.title, "Coming soon");
    assert_eq!(kept.data, draft.data);
    app.get("/soon").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_a_site)]
async fn a_draft_can_be_previewed_in_the_admin(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let draft = Entry::factory()
        .state(|entry, _| entry.collection("pages").slug("soon").title("Coming soon"))
        .create()
        .await?;
    let note = entry("notes", "private", false).await?;
    let preview = format!("/admin/collections/pages/entries/{}/preview", draft.id);

    app.get(&preview).await.assert_redirect_to("/admin/login");
    app.get("/soon").await.assert_not_found();

    app.get(&preview)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow")
        .assert_see("Coming soon");

    let collections = Collection::all().await?;
    let pages = collections
        .iter()
        .find(|collection| collection.handle == "pages")
        .unwrap();
    let drawn = app::pages::preview(&collections, pages, &draft).await?;

    assert_eq!(drawn.template, "site.entry");
    assert_eq!(drawn.data.pointer("/preview"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/entry/url"), Some(&json!("/soon")));

    // The preview is never kept for visitors.
    app.get("/soon").await.assert_not_found();

    // An entry of another collection, or of one without pages, has no preview.
    app.get(format!("/admin/collections/articles/entries/{}/preview", draft.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(format!("/admin/collections/notes/entries/{}/preview", note.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
