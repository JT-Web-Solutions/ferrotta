use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, Redirection, User};
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test. Pages form a tree at the top of
/// the site, and articles are a plain collection below `/articles`.
fn app_with_a_tree() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "tree-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        ("collections/pages.yaml", "title: Pages\nroute: /{slug}\ntree: true\n"),
        (
            "collections/articles.yaml",
            "title: Articles\nroute: /articles/{slug}\n",
        ),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .with_env("APP_URL", "https://example.com")
        .create()
}

async fn page(slug: &'static str, parent: Option<&Entry>) -> laravel::Result<Entry> {
    let parent = parent.map(|parent| parent.id);

    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("pages")
                .title(slug.to_uppercase())
                .slug(slug)
                .parent_id(parent)
                .published(true)
        })
        .create()
        .await
}

async fn path_of(entry: &Entry) -> laravel::Result<Option<String>> {
    Ok(entry.fresh().await?.unwrap().path)
}

#[laravel::test(app = app_with_a_tree)]
async fn a_page_below_another_has_its_slug_in_the_address(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let services = page("services", None).await?;

    // The form of a new page knows the page it will be below.
    app.get(format!(
        "/admin/collections/pages/entries/create?parent={}",
        services.id
    ))
    .acting_as(&admin)
    .await
    .assert_inertia()
    .equals("collection.tree", true)
    .equals("parent.title", "SERVICES")
    .equals("parent.path", "services");

    app.post("/admin/collections/pages/entries")
        .acting_as(&admin)
        .json(json!({ "title": "Design", "slug": "design", "published": true, "parent": services.id, "data": {} }))
        .await
        .assert_redirect();

    let design = Entry::query().filter(Entry::slug.eq("design")).first().await?.unwrap();

    assert_eq!(design.parent_id, Some(services.id));
    assert_eq!(design.path.as_deref(), Some("services/design"));

    page("logos", Some(&design)).await?;

    app.get("/services/design")
        .await
        .assert_ok()
        .assert_see_html("<link rel=\"canonical\" href=\"https://example.com/services/design\">")
        // The way from the home page leads through the pages above.
        .assert_see_html("\"name\":\"SERVICES\",\"item\":\"https://example.com/services\"");
    app.get("/services/design/logos").await.assert_ok();
    app.get("/design").await.assert_not_found();
    app.get("/services/logos").await.assert_not_found();

    let drawn = app::pages::draw("/services/design", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/url"), Some(&json!("/services/design")));
    assert_eq!(drawn.data.pointer("/entry/depth"), Some(&json!(1)));
    assert_eq!(drawn.data.pointer("/parent/url"), Some(&json!("/services")));
    assert_eq!(
        drawn.data.pointer("/children/0/url"),
        Some(&json!("/services/design/logos"))
    );
    assert_eq!(drawn.data.pointer("/breadcrumbs/0/title"), Some(&json!("SERVICES")));
    assert_eq!(drawn.data.pointer("/breadcrumbs/1/current"), Some(&json!(true)));

    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_see("https://example.com/services/design/logos");

    Ok(())
}

#[laravel::test(app = app_with_a_tree)]
async fn the_tree_is_arranged_and_moved_pages_leave_redirects(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let about = page("about", None).await?;
    let team = page("team", None).await?;
    let jobs = page("jobs", None).await?;
    let home = page("home", None).await?;

    app.put("/admin/collections/pages/tree")
        .acting_as(&admin)
        .json(json!({ "items": [
            { "id": home.id },
            { "id": about.id },
            { "id": jobs.id, "parent": about.id },
            { "id": team.id, "parent": about.id },
        ] }))
        .await
        .assert_session_has("status", "entries.tree.updated");

    app.get("/admin/collections/pages/tree")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Entries/Tree")
        .equals("items.0.slug", "home")
        .equals("items.0.fixed", true)
        .equals("items.2.slug", "jobs")
        .equals("items.2.depth", 1)
        .equals("items.3.slug", "team");

    app.get("/about/team").await.assert_ok();
    app.get("/team")
        .await
        .assert_status(301)
        .assert_redirect_to("/about/team");
    app.get("/").await.assert_ok();

    // A page comes after the page it's below, every page is named once, and the home page
    // stays alone at the top.
    for items in [
        json!([{ "id": home.id }, { "id": about.id }]),
        json!([{ "id": home.id }, { "id": jobs.id, "parent": about.id }, { "id": about.id }, { "id": team.id }]),
        json!([{ "id": home.id }, { "id": about.id, "parent": home.id }, { "id": jobs.id }, { "id": team.id }]),
        json!([{ "id": about.id }, { "id": home.id, "parent": about.id }, { "id": jobs.id }, { "id": team.id }]),
    ] {
        app.put("/admin/collections/pages/tree")
            .acting_as(&admin)
            .json(json!({ "items": items }))
            .await
            .assert_session_has("status", "entries.tree.outdated");
    }

    assert_eq!(path_of(&team).await?.as_deref(), Some("about/team"));

    // A plain collection has no tree.
    app.get("/admin/collections/articles/tree")
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_a_tree)]
async fn the_pages_below_a_page_follow_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let about = page("about", None).await?;
    let team = page("team", Some(&about)).await?;
    let anna = page("anna", Some(&team)).await?;

    app.put(format!("/admin/collections/pages/entries/{}", about.id))
        .acting_as(&admin)
        .json(json!({ "title": "About us", "slug": "company", "published": true, "data": {} }))
        .await
        .assert_redirect();

    assert_eq!(path_of(&anna).await?.as_deref(), Some("company/team/anna"));

    app.get("/company/team/anna").await.assert_ok();
    app.get("/about/team/anna")
        .await
        .assert_redirect_to("/company/team/anna");
    app.get("/about").await.assert_redirect_to("/company");

    // The pages below a deleted page move up to where it was.
    app.delete(format!("/admin/collections/pages/entries/{}", team.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert_eq!(path_of(&anna).await?.as_deref(), Some("company/anna"));
    assert_eq!(anna.fresh().await?.unwrap().parent_id, Some(about.id));

    app.get("/company/anna").await.assert_ok();
    app.get("/company/team/anna").await.assert_redirect_to("/company/anna");

    Ok(())
}

#[laravel::test(app = app_with_a_tree)]
async fn a_tree_can_be_switched_off_and_on_again(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let about = page("about", None).await?;

    page("team", Some(&about)).await?;

    let blueprint = |tree: bool| json!({ "title": { "en": "Pages" }, "route": "/{slug}", "tree": tree, "tabs": [] });

    app.put("/admin/collections/pages")
        .acting_as(&admin)
        .json(blueprint(false))
        .await
        .assert_session_has("status", "collections.updated");

    app.get("/team").await.assert_ok();
    app.get("/about/team").await.assert_redirect_to("/team");

    app.put("/admin/collections/pages")
        .acting_as(&admin)
        .json(blueprint(true))
        .await
        .assert_session_has("status", "collections.updated");

    // The redirect away from the page's address makes room for the page.
    app.get("/about/team").await.assert_ok();
    app.get("/team").await.assert_redirect_to("/about/team");

    assert_eq!(Redirection::query().count().await?, 1);

    // A tree needs pages.
    app.put("/admin/collections/pages")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Pages" }, "tree": true, "tabs": [] }))
        .await
        .assert_invalid(&["tree"]);

    Ok(())
}

#[laravel::test(app = app_with_a_tree)]
async fn a_plain_collection_keeps_flat_addresses(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let first = Entry::factory()
        .state(|entry, _| entry.collection("articles").slug("first").published(true))
        .create()
        .await?;

    app.post("/admin/collections/articles/entries")
        .acting_as(&admin)
        .json(json!({ "title": "Second", "slug": "second", "published": true, "parent": first.id, "data": {} }))
        .await
        .assert_redirect();

    let second = Entry::query().filter(Entry::slug.eq("second")).first().await?.unwrap();

    assert_eq!(second.parent_id, None);
    assert_eq!(second.path, None);

    app.get("/articles/second").await.assert_ok();
    app.get("/articles/first/second").await.assert_not_found();

    Ok(())
}
