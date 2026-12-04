use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use app::navigation::Navigation;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because these tests write menus.
/// It starts with a `pages` collection whose entries sit at the top of the site.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "navigation-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(folder.join("collections/pages.yaml"), "title: Pages\nroute: /{slug}\n").unwrap();
    std::fs::write(folder.join("collections/notes.yaml"), "title: Notes\n").unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn page(slug: &'static str, title: &'static str, published: bool) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| entry.collection("pages").slug(slug).title(title).published(published))
        .create()
        .await
}

#[laravel::test(app = app_with_own_content)]
async fn a_menu_can_be_created_and_filled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let about = page("about", "About us", true).await?;
    let team = page("team", "Team", true).await?;

    app.get("/admin/navigation")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Navigation/Index")
        .equals("menus", json!([]));

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main menu", "de": "Hauptmenü" } }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "navigation.created");

    app.put("/admin/navigation/main")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Main menu" },
            "items": [
                { "entry": about.id, "title": "About", "children": [{ "entry": team.id }] },
                { "title": "GitHub", "url": "https://github.com" },
            ],
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "navigation.updated");

    let menu = Navigation::find("main").await?.unwrap();

    assert_eq!(menu.items.len(), 2);
    assert_eq!(menu.items[0].entry, Some(about.id));
    assert_eq!(menu.items[0].children[0].entry, Some(team.id));
    assert_eq!(menu.items[1].url.as_deref(), Some("https://github.com"));

    app.get("/admin/navigation/main/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Navigation/Edit")
        .equals("menu.handle", "main")
        .equals("menu.items.0.title", "About")
        .equals("menu.items.0.linked.title", "About us")
        .equals("menu.items.0.linked.page", true)
        .equals("menu.items.0.children.0.title", "")
        .equals("menu.items.0.children.0.linked.title", "Team")
        .equals("menu.items.1.url", "https://github.com");

    app.get("/admin/navigation")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("menus.0.handle", "main")
        .equals("menus.0.items", 3);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_menu_needs_a_name_and_a_free_handle(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let create = |form: serde_json::Value| {
        app.post("/admin/navigation")
            .acting_as(&user)
            .json(form)
            .header("x-inertia", "true")
    };

    create(json!({}))
        .await
        .assert_invalid_messages(&[("handle", "validation.required"), ("title.en", "validation.required")]);

    for handle in ["Main", "main-menu", "1st", "../main"] {
        create(json!({ "handle": handle, "title": { "en": "Main" } }))
            .await
            .assert_invalid_messages(&[("handle", "validation.navigation_handle")]);
    }

    create(json!({ "handle": "main", "title": { "en": "Main" } })).await;
    create(json!({ "handle": "main", "title": { "en": "Main" } }))
        .await
        .assert_invalid_messages(&[("handle", "validation.navigation_taken")]);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn invalid_items_are_reported_where_they_are(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let about = page("about", "About us", true).await?;

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main" } }))
        .await;

    app.put("/admin/navigation/main")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Main" },
            "items": [
                { "title": "No address" },
                { "url": "/contact" },
                { "title": "Script", "url": "javascript:alert(1)" },
                { "entry": about.id, "children": [{ "entry": 999 }, { "title": "Mail", "url": "mailto:hi@example.com" }] },
            ],
        }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[
            ("items.0.url", "validation.required"),
            ("items.1.title", "validation.required"),
            ("items.2.url", "validation.navigation_url"),
            ("items.3.children.0.entry", "validation.entry_missing"),
        ]);

    assert!(Navigation::find("main").await?.unwrap().items.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn pages_are_given_the_menus_visitors_may_see(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let about = page("about", "About us", true).await?;
    let team = page("team", "Team", true).await?;
    let draft = page("draft", "Draft", false).await?;
    let hidden = page("hidden", "Hidden below a draft", true).await?;
    let note = Entry::factory()
        .state(|entry, _| entry.collection("notes").slug("note").published(true))
        .create()
        .await?;

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main" } }))
        .await;

    app.put("/admin/navigation/main")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Main" },
            "items": [
                { "entry": about.id, "title": "About", "children": [{ "entry": team.id }] },
                { "entry": draft.id, "children": [{ "entry": hidden.id }] },
                { "entry": note.id },
                { "title": "GitHub", "url": "https://github.com", "new_tab": true },
            ],
        }))
        .await;

    app.get("/team")
        .await
        .assert_ok()
        // The draft, what's below it, and the entry without a page are left out.
        .assert_see_html("target=\"_blank\"")
        .assert_see("GitHub");

    let drawn = app::pages::draw("/team", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/nav/main/0/title"), Some(&json!("About")));
    assert_eq!(drawn.data.pointer("/nav/main/0/url"), Some(&json!("/about")));
    assert_eq!(drawn.data.pointer("/nav/main/0/active"), Some(&json!(false)));
    assert_eq!(drawn.data.pointer("/nav/main/0/open"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/nav/main/0/children/0/title"), Some(&json!("Team")));
    assert_eq!(drawn.data.pointer("/nav/main/0/children/0/active"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/nav/main/1/title"), Some(&json!("GitHub")));
    assert_eq!(drawn.data.pointer("/nav/main/1/external"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/nav/main/1/new_tab"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/nav/main/0/new_tab"), Some(&json!(false)));
    assert_eq!(drawn.data.pointer("/nav/main/2"), None);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_menu_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "footer", "title": { "en": "Footer" } }))
        .await;

    app.delete("/admin/navigation/footer")
        .acting_as(&user)
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "navigation.deleted");

    assert!(Navigation::find("footer").await?.is_none());

    Ok(())
}

#[test]
fn a_menu_file_with_a_mistake_says_what_is_wrong() {
    assert!(Navigation::parse("main", "title: Main\nitems:\n  - title: Home\n    url: /").is_ok());

    for yaml in [
        "title: Main\nitems:\n  - title: Nowhere",
        "title: Main\nitems:\n  - url: /contact",
        "title: Main\nitems:\n  - entry: 1\n    url: /",
        "title: Main\nitems:\n  - entry: 1\n    children:\n      - entry: 2\n        children:\n          - entry: 3",
    ] {
        assert!(Navigation::parse("main", yaml).is_err(), "{yaml}");
    }
}

#[laravel::test(app = app_with_own_content)]
async fn an_item_can_lead_to_a_collections_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let content = app::content_files::folder("collections");

    std::fs::write(
        content.join("blog.yaml"),
        "title:\n  en: Blog\nroute: /blog/{slug}\nlist: true\n",
    )
    .unwrap();

    page("about", "About us", true).await?;

    app.post("/admin/navigation")
        .acting_as(&user)
        .json(json!({ "handle": "main", "title": { "en": "Main" } }))
        .await;

    let save = |items: serde_json::Value| {
        app.put("/admin/navigation/main")
            .acting_as(&user)
            .json(json!({ "title": { "en": "Main" }, "items": items }))
            .header("x-inertia", "true")
    };

    save(json!([{ "collection": "gone" }]))
        .await
        .assert_invalid_messages(&[("items.0.collection", "validation.collection_missing")]);

    // Notes have no list, so the item that leads there stays hidden.
    save(json!([{ "collection": "blog" }, { "collection": "blog", "title": "News" }, { "collection": "notes" }]))
        .await
        .assert_session_has("status", "navigation.updated");

    app.get("/admin/navigation/main/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("menu.items.0.collection", "blog")
        .equals("menu.items.0.listed.url", "/blog")
        .equals("menu.items.2.listed.url", json!(null));

    app.get("/blog").await.assert_ok();

    let drawn = app::pages::draw("/blog", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/nav/main/0/title"), Some(&json!("Blog")));
    assert_eq!(drawn.data.pointer("/nav/main/0/url"), Some(&json!("/blog")));
    assert_eq!(drawn.data.pointer("/nav/main/0/active"), Some(&json!(true)));
    assert_eq!(drawn.data.pointer("/nav/main/1/title"), Some(&json!("News")));
    assert_eq!(drawn.data.pointer("/nav/main/2"), None);

    Ok(())
}
