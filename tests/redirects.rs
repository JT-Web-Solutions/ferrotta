use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, Redirection, User};
use laravel::testing::prelude::*;
use serde_json::json;

const WEBSITES: &str = "
- handle: default
  name: English
  lang: en
- handle: de
  name: Deutsch
  lang: de
  url: /de
";

/// An application whose content folder belongs to one test. Articles have pages below
/// `/articles`, and notes have none. A mover manages redirects; a writer only edits entries.
fn app_with_redirects() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "redirects-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        (
            "collections/articles.yaml",
            "title: Articles\nroute: /articles/{slug}\n",
        ),
        ("collections/notes.yaml", "title: Notes\n"),
        ("roles/mover.yaml", "title: Mover\npermissions:\n  - redirects.edit\n"),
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

async fn redirect(site: &str, source: &str, target: &str, status: i32) -> laravel::Result<Redirection> {
    Redirection::create()
        .site(site)
        .source(source)
        .target(target)
        .status(status)
        .await
}

async fn article(slug: &'static str, published: bool) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title("Baking bread")
                .slug(slug)
                .published(published)
        })
        .create()
        .await
}

#[laravel::test(app = app_with_redirects)]
async fn an_address_without_a_page_sends_visitors_on(app: Application) -> laravel::Result<()> {
    let moved = redirect("default", "/old", "/articles/bread", 301).await?;

    redirect("default", "/shop", "https://shop.example.com/start?from=site", 302).await?;
    redirect("default", "/blog/*", "/articles/*", 301).await?;
    redirect("default", "/blog/2020/*", "/archive", 301).await?;
    redirect("de", "/alt", "/articles/brot", 301).await?;

    app.get("/old")
        .await
        .assert_status(301)
        .assert_redirect_to("/articles/bread");
    app.get("/old/")
        .await
        .assert_status(301)
        .assert_redirect_to("/articles/bread");
    // What follows the `?` goes along, unless the target brings its own.
    app.get("/old?utm_source=mail")
        .await
        .assert_redirect_to("/articles/bread?utm_source=mail");
    app.get("/shop?a=1")
        .await
        .assert_status(302)
        .assert_redirect_to("https://shop.example.com/start?from=site");

    // The longest address with a `/*` wins, and the `*` carries the rest over.
    app.get("/blog/first").await.assert_redirect_to("/articles/first");
    app.get("/blog/2020/first").await.assert_redirect_to("/archive");
    app.get("/blog").await.assert_not_found();

    // Each website has its own redirects, which lead to its own addresses.
    app.get("/de/alt").await.assert_redirect_to("/de/articles/brot");
    app.get("/alt").await.assert_not_found();
    app.get("/de/old").await.assert_not_found();

    let moved = moved.fresh().await?.unwrap();

    assert_eq!(moved.hits, 3);
    assert!(moved.last_hit_at.is_some());

    // A page at the address wins over a redirect.
    article("bread", true).await?;
    redirect("default", "/articles/bread", "/old", 301).await?;
    app.get("/articles/bread").await.assert_ok().assert_see("Baking bread");

    Ok(())
}

#[laravel::test(app = app_with_redirects)]
async fn a_published_entry_that_moves_leaves_a_redirect_behind(app: Application) -> laravel::Result<()> {
    let mut entry = article("bread", true).await?;

    redirect("default", "/old", "/articles/bread", 302).await?;
    redirect("default", "/articles/loaf", "/elsewhere", 301).await?;

    entry.update().slug("loaf").await?;

    app.get("/articles/bread")
        .await
        .assert_status(301)
        .assert_redirect_to("/articles/loaf");
    app.get("/articles/loaf").await.assert_ok();
    // What led to the old address leads to the new one, without a detour.
    app.get("/old")
        .await
        .assert_status(302)
        .assert_redirect_to("/articles/loaf");

    let made = Redirection::query()
        .filter(Redirection::source.eq("/articles/bread"))
        .first()
        .await?
        .unwrap();

    assert!(made.automatic);

    // Moving back leaves no redirect that would hide the page.
    entry.update().slug("bread").await?;
    app.get("/articles/bread").await.assert_ok();
    app.get("/articles/loaf").await.assert_redirect_to("/articles/bread");

    // Drafts and entries without a page leave nothing behind.
    let mut draft = article("draft", false).await?;

    draft.update().slug("sketch").await?;
    draft.update().slug("final").published(true).await?;

    let mut note = Entry::factory()
        .state(|entry, _| entry.collection("notes").slug("note").published(true).data(json!({})))
        .create()
        .await?;

    note.update().slug("memo").await?;
    assert_eq!(Redirection::query().count().await?, 2);

    Ok(())
}

#[laravel::test(app = app_with_redirects)]
async fn redirects_are_managed_in_the_admin(app: Application) -> laravel::Result<()> {
    let mover = User::factory().state(|user, _| user.role("mover")).create().await?;
    let writer = User::factory().state(|user, _| user.role("writer")).create().await?;

    app.get("/admin/redirects").acting_as(&writer).await.assert_forbidden();
    app.post("/admin/redirects")
        .acting_as(&writer)
        .json(json!({ "source": "/old", "target": "/new" }))
        .await
        .assert_forbidden();

    app.post("/admin/redirects")
        .acting_as(&mover)
        .json(json!({ "source": " /old/ ", "target": "/new", "status": 302 }))
        .await
        .assert_session_has("status", "redirects.created");

    let made = Redirection::query().first().await?.unwrap();

    assert_eq!(
        (
            made.site.as_str(),
            made.source.as_str(),
            made.target.as_str(),
            made.status
        ),
        ("default", "/old", "/new", 302)
    );

    redirect("de", "/alt", "/neu", 301).await?;

    // The list holds the redirects of the website being worked on.
    app.get("/admin/redirects")
        .acting_as(&mover)
        .await
        .assert_inertia()
        .component("Admin/Redirects/Index")
        .equals("redirects.total", 1)
        .equals("redirects.data.0.source", "/old");
    app.get("/admin/redirects?search=nothing")
        .acting_as(&mover)
        .await
        .assert_inertia()
        .equals("redirects.total", 0);

    app.put(format!("/admin/redirects/{}", made.id))
        .acting_as(&mover)
        .json(json!({ "source": "/older/*", "target": "https://example.com/*", "status": 301 }))
        .await
        .assert_session_has("status", "redirects.updated");
    app.get("/older/page")
        .await
        .assert_status(301)
        .assert_redirect_to("https://example.com/page");

    app.delete(format!("/admin/redirects/{}", made.id))
        .acting_as(&mover)
        .await
        .assert_session_has("status", "redirects.deleted");
    app.get("/older/page").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_redirects)]
async fn a_redirect_needs_addresses_that_work(app: Application) -> laravel::Result<()> {
    let mover = User::factory().state(|user, _| user.role("mover")).create().await?;

    redirect("default", "/taken", "/new", 301).await?;

    for (source, target, status, invalid) in [
        ("", "", 301, vec!["source", "target"]),
        ("old", "new", 301, vec!["source", "target"]),
        ("/admin/users", "ftp://example.com", 301, vec!["source", "target"]),
        ("/a/*/b", "/new", 301, vec!["source"]),
        ("/old?x=1", "/new", 301, vec!["source"]),
        ("/taken/", "/new", 301, vec!["source"]),
        ("/old", "/new/*", 301, vec!["target"]),
        ("/old", "/old/", 301, vec!["target"]),
        ("/old", "/new", 307, vec!["status"]),
    ] {
        app.post("/admin/redirects")
            .acting_as(&mover)
            .json(json!({ "source": source, "target": target, "status": status }))
            .await
            .assert_invalid(&invalid);
    }

    assert_eq!(Redirection::query().count().await?, 1);

    Ok(())
}
