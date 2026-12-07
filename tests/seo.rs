use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::globals::GlobalSet;
use app::models::{Asset, Entry, MissingPage, Redirection, User};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// An application whose content folder belongs to one test. Articles are listed at `/articles`,
/// pages sit at the top of the site and bring a description field of their own, and notes have
/// no pages.
fn app_for_search_engines() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "seo-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        (
            "collections/articles.yaml",
            "title: Articles\nroute: /articles/{slug}\nlist: true\n",
        ),
        (
            "collections/pages.yaml",
            "title: Pages\nroute: /{slug}\nfields:\n  - handle: meta_description\n    type: text\n",
        ),
        ("collections/notes.yaml", "title: Notes\n"),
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

async fn article(slug: &'static str, data: Value) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .title("Baking bread")
                .slug(slug)
                .published(true)
                .data(data.clone())
        })
        .create()
        .await
}

#[laravel::test(app = app_for_search_engines)]
async fn a_page_tells_search_engines_about_itself(app: Application) -> laravel::Result<()> {
    article(
        "bread",
        json!({ "meta_title": "Bread, simply", "meta_description": "How to bake a loaf." }),
    )
    .await?;
    article("secret", json!({ "noindex": true })).await?;

    // Whatever was added to the address, the page has one address for search engines.
    app.get("/articles/bread?utm_source=mail")
        .await
        .assert_ok()
        .assert_see_html("<title>Bread, simply | ")
        .assert_see_html("<link rel=\"canonical\" href=\"https://example.com/articles/bread\">")
        .assert_see_html("<meta property=\"og:url\" content=\"https://example.com/articles/bread\">")
        .assert_see_html("<meta property=\"og:type\" content=\"article\">")
        .assert_see_html("<meta property=\"og:locale\" content=\"en\">")
        .assert_see_html("<meta property=\"og:description\" content=\"How to bake a loaf.\">")
        .assert_see_html("<meta name=\"twitter:card\" content=\"summary\">")
        .assert_see_html("<meta property=\"article:modified_time\"")
        .assert_see_html("<script type=\"application/ld+json\">")
        .assert_see_html("\"@type\":\"Article\"")
        .assert_see_html("\"headline\":\"Bread, simply\"")
        .assert_see_html("\"@type\":\"BreadcrumbList\"")
        .assert_see_html("\"item\":\"https://example.com/articles\"")
        .assert_see_html("\"target\":\"https://example.com/search?q={search_term_string}\"");

    app.get("/articles")
        .await
        .assert_ok()
        .assert_see_html("<link rel=\"canonical\" href=\"https://example.com/articles\">")
        .assert_see_html("<meta property=\"og:type\" content=\"website\">")
        .assert_see_html("\"@type\":\"WebPage\"");

    // A page that asks to be left out describes itself to nobody.
    app.get("/articles/secret")
        .await
        .assert_ok()
        .assert_see_html("<meta name=\"robots\" content=\"noindex, nofollow\">")
        .assert_dont_see_html("application/ld+json");

    Ok(())
}

#[laravel::test(app = app_for_search_engines)]
async fn entries_with_pages_bring_fields_for_search_engines(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/collections/articles/entries/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("collection.seo.0.handle", "meta_title")
        .equals("collection.seo.3.handle", "noindex")
        .equals("search_result.home", "https://example.com/");

    // A field the collection defines itself stays the collection's.
    app.get("/admin/collections/pages/entries/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("collection.seo.0.handle", "meta_title")
        .equals("collection.seo.1.handle", "og_image")
        .equals("collection.tabs.0.fields.0.handle", "meta_description");

    // Entries without pages have nothing to tell search engines.
    app.get("/admin/collections/notes/entries/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("collection.seo.0");

    app.post("/admin/collections/articles/entries")
        .acting_as(&admin)
        .json(json!({
            "title": "Baking bread",
            "slug": "bread",
            "published": true,
            "data": { "meta_title": "Bread, simply", "noindex": false },
        }))
        .await
        .assert_redirect();

    app.get("/articles/bread")
        .await
        .assert_ok()
        .assert_see_html("<title>Bread, simply | ");

    // The blueprint editor and the file know nothing of the built-in fields.
    app.get("/admin/collections/articles/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("collection.tabs.0.fields.0");

    Ok(())
}

#[laravel::test(app = app_for_search_engines)]
async fn the_assets_list_finds_pictures_nobody_described(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    Asset::factory()
        .state(|asset, _| asset.name("described.png").alt(Some("A red door".to_owned())))
        .create()
        .await?;
    Asset::factory()
        .state(|asset, _| asset.name("silent.png").folder("team"))
        .create()
        .await?;
    Asset::factory()
        .state(|asset, _| asset.name("price-list.pdf").mime("application/pdf"))
        .create()
        .await?;

    app.get("/admin/assets")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("undescribed.count", 1)
        .equals("undescribed.showing", false);

    // The pictures are looked for in every folder.
    app.get("/admin/assets?alt=missing")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("undescribed.showing", true)
        .equals("assets.total", 1)
        .equals("assets.data.0.name", "silent.png");

    Ok(())
}

#[laravel::test(app = app_for_search_engines)]
async fn addresses_that_lead_nowhere_are_noted_and_can_be_redirected(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    article("bread", json!({})).await?;

    app.get("/old-bread").await.assert_not_found();
    app.get("/old-bread/?from=mail").await.assert_not_found();
    app.get("/gone").await.assert_not_found();
    app.get("/typo").await.assert_not_found();
    // A page that's there isn't missing.
    app.get("/articles/bread").await.assert_ok();

    assert_eq!(MissingPage::query().count().await?, 3);

    app.get("/admin/redirects")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("missing", 3);

    // The most wanted address comes first.
    app.get("/admin/redirects/missing")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Redirects/Missing")
        .equals("pages.total", 3)
        .equals("pages.data.0.path", "/old-bread")
        .equals("pages.data.0.hits", 2);

    app.get("/admin/redirects/create?source=%2Fold-bread")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("source", "/old-bread");

    // An address that's redirected is no longer missing.
    app.post("/admin/redirects")
        .acting_as(&admin)
        .json(json!({ "source": "/old-bread", "target": "/articles/bread", "status": 301 }))
        .await
        .assert_session_has("status", "redirects.created");
    app.get("/old-bread").await.assert_redirect_to("/articles/bread");

    assert_eq!(Redirection::query().count().await?, 1);
    assert_eq!(MissingPage::query().count().await?, 2);

    let typo = MissingPage::query()
        .filter(MissingPage::path.eq("/typo"))
        .first()
        .await?
        .unwrap();

    app.delete(format!("/admin/redirects/missing/{}", typo.id))
        .acting_as(&admin)
        .await
        .assert_session_has("status", "redirects.missing.deleted");

    assert_eq!(MissingPage::query().count().await?, 1);

    app.delete("/admin/redirects/missing")
        .acting_as(&admin)
        .await
        .assert_session_has("status", "redirects.missing.cleared");

    assert_eq!(MissingPage::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_for_search_engines)]
async fn the_set_for_search_engines_brings_fields_the_site_writes_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let icon = Asset::factory().create().await?;

    GlobalSet::parse(
        "seo",
        "title: SEO\nfields:\n- handle: site_name\n  type: text\ndata:\n  site_name: ACME\n",
    )
    .unwrap()
    .save()
    .await?;

    // The built-in fields follow the set's own, named in the admin's language.
    app.get("/admin/globals/seo/edit")
        .acting_as(&admin)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .equals("set.tabs.0.fields.0.handle", "site_name")
        .equals("set.tabs.0.fields.1.handle", "organization_name")
        .equals("set.tabs.0.fields.1.label", "Betreiber der Website")
        .equals("set.tabs.0.fields.7.handle", "bing_verification");

    // The blueprint editor only knows the fields the set defines itself.
    app.get("/admin/globals/seo/blueprint")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("set.tabs.0.fields.1");

    app.put("/admin/globals/seo")
        .acting_as(&admin)
        .json(json!({ "data": {
            "site_name": "ACME",
            "organization_name": "ACME Inc.",
            "social_profiles": ["https://social.example/acme", "acme on the phone"],
            "x_handle": "https://x.com/acme",
            "favicon": icon.id,
            "google_verification": "g-123",
            "bing_verification": "b-456",
        } }))
        .await
        .assert_session_has("status", "globals.updated");

    let set = GlobalSet::find("seo").await?.unwrap();

    assert_eq!(set.count_fields(), 1);
    assert_eq!(set.data["organization_name"], json!("ACME Inc."));

    article("bread", json!({})).await?;

    app.get("/articles/bread")
        .await
        .assert_ok()
        .assert_see_html("<meta name=\"twitter:site\" content=\"@acme\">")
        .assert_see_html("<meta name=\"google-site-verification\" content=\"g-123\">")
        .assert_see_html("<meta name=\"msvalidate.01\" content=\"b-456\">")
        .assert_see_html("<link rel=\"icon\" href=\"")
        .assert_see_html("<link rel=\"apple-touch-icon\" href=\"")
        .assert_see_html("\"@type\":\"Organization\"")
        .assert_see_html("\"name\":\"ACME Inc.\"")
        // Only whole addresses say where else the organization is.
        .assert_see_html("\"sameAs\":[\"https://social.example/acme\"]")
        .assert_see_html("\"publisher\":{\"@id\":\"https://example.com/#organization\"}");

    // Other sets get nothing added.
    GlobalSet::parse("company", "title: Company\n").unwrap().save().await?;

    app.get("/admin/globals/company/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("set.tabs.0.fields.0");

    Ok(())
}
