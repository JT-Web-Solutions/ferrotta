use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use app::websites::Website;
use laravel::testing::prelude::*;
use serde_json::json;

const ENTRIES: &str = "/admin/collections/articles/entries";

/// An application whose content folder belongs to one test, because these tests write websites.
/// It has the collections of the other tests, and a German website at `/de` besides the default one.
fn app_with_two_websites() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/content/collections");
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "websites-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();

    for file in ["articles.yaml", "pages.yaml"] {
        std::fs::copy(fixtures.join(file), folder.join("collections").join(file)).unwrap();
    }

    std::fs::write(
        folder.join("websites.yaml"),
        "- handle: default\n  name: English\n  lang: en\n- handle: de\n  name: Deutsch\n  lang: de-DE\n  url: /de\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn article(title: &'static str, site: &'static str, origin: Option<i64>) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .site(site)
                .origin_id(origin)
                .title(title)
                .slug(title.to_lowercase())
                .published(true)
                .data(json!({ "subtitle": title, "body": "Text", "category": "news" }))
        })
        .create()
        .await
}

#[laravel::test]
async fn an_installation_without_websites_has_the_default_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/settings/websites")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Websites/Index")
        .equals("websites.0.handle", "default")
        .equals("websites.0.is_default", true)
        .equals("websites.0.lang", "en")
        .equals("website", "default")
        .missing("websites.1");

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn websites_are_added_changed_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    article("Hallo", "de", None).await?;

    app.post("/admin/settings/websites")
        .acting_as(&user)
        .json(json!({ "handle": "de", "name": " ", "lang": "german", "url": "/admin/fr" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[
            ("handle", "validation.website_taken"),
            ("name", "validation.required"),
            ("lang", "validation.lang"),
            ("url", "validation.website_url"),
        ]);

    app.post("/admin/settings/websites")
        .acting_as(&user)
        .json(json!({ "handle": "fr", "name": "Français", "lang": "fr", "url": "/de" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("url", "validation.website_url_taken")]);

    app.post("/admin/settings/websites")
        .acting_as(&user)
        .json(json!({ "handle": "fr", "name": "Français", "lang": "fr", "url": "https://example.fr/" }))
        .await
        .assert_redirect_to("/admin/settings/websites");

    // The default website keeps its address, whatever is sent.
    app.put("/admin/settings/websites/default")
        .acting_as(&user)
        .json(json!({ "name": "International", "lang": "en-GB", "url": "/elsewhere" }))
        .await
        .assert_redirect_to("/admin/settings/websites");

    let websites = Website::all().await?;

    assert_eq!(
        websites
            .iter()
            .map(|website| (website.handle.as_str(), website.lang.as_str(), website.url.as_str()))
            .collect::<Vec<_>>(),
        [
            ("default", "en-GB", "/"),
            ("de", "de-DE", "/de"),
            ("fr", "fr", "https://example.fr")
        ]
    );

    app.delete("/admin/settings/websites/default")
        .acting_as(&user)
        .await
        .assert_not_found();

    app.delete("/admin/settings/websites/de")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/settings/websites");

    assert!(Website::find("de").await?.is_none());
    // A website's entries go with it.
    assert_eq!(Entry::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn an_address_leads_to_the_website_it_belongs_to(_app: Application) -> laravel::Result<()> {
    let websites = Website::parse(
        "- {handle: default, name: Deutsch, lang: de}\n- {handle: en, name: English, lang: en, url: /en}\n- {handle: fr, name: Français, lang: fr, url: 'https://example.fr'}\n",
    )
    .unwrap();

    for (host, path, website, inside) in [
        (None, "/", "default", "/"),
        (None, "/ueber-uns", "default", "/ueber-uns"),
        (None, "/en", "en", "/"),
        (None, "/en/about", "en", "/about"),
        // A path that only starts like a website's isn't inside it.
        (None, "/england", "default", "/england"),
        (Some("example.fr"), "/a-propos", "fr", "/a-propos"),
        (Some("EXAMPLE.fr:8080"), "/", "fr", "/"),
        (Some("example.com"), "/a-propos", "default", "/a-propos"),
    ] {
        let (found, rest) = Website::answering(&websites, host, path);

        assert_eq!(
            (found.handle.as_str(), rest.as_str()),
            (website, inside),
            "{host:?} {path}"
        );
    }

    assert_eq!(websites[1].address("/about"), "/en/about");
    assert_eq!(websites[1].address("/"), "/en");
    assert_eq!(websites[0].address("/"), "/");
    assert_eq!(websites[2].address("/a-propos"), "https://example.fr/a-propos");

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn an_entry_appears_on_a_website_once_it_was_made_there(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let origin = article("Hello", "default", None).await?;

    app.get("/articles/hello").await.assert_ok();
    app.get("/de/articles/hello").await.assert_not_found();

    // The German website lists nothing yet, and offers the entry of the default website.
    app.get(ENTRIES)
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_inertia()
        .equals("website", "de")
        .equals("entries.total", 0)
        .equals("missing.0.id", origin.id)
        .missing("missing.1");

    app.post(format!("{ENTRIES}/{}/localizations", origin.id))
        .acting_as(&user)
        .json(json!({ "website": "de" }))
        .await
        .assert_session_has("website", "de");

    let made = Entry::query()
        .filter(Entry::origin_id.eq(origin.id))
        .first()
        .await?
        .unwrap();

    assert_eq!(
        (made.site.as_str(), made.slug.as_str(), made.published),
        ("de", "hello", false)
    );
    assert_eq!(made.data, json!({}));

    // A draft isn't shown, and making the entry twice leads to the one that's there.
    app.get("/de/articles/hello").await.assert_not_found();

    app.post(format!("{ENTRIES}/{}/localizations", origin.id))
        .acting_as(&user)
        .json(json!({ "website": "de" }))
        .await
        .assert_redirect_to(format!("{ENTRIES}/{}/edit", made.id));

    assert_eq!(Entry::query().count().await?, 2);

    app.get(format!("{ENTRIES}/{}/edit", made.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("origin.id", origin.id)
        .equals("origin.data.body", "Text")
        .equals("counterparts.0.entry", origin.id)
        .equals("counterparts.1.website", "de")
        .equals("counterparts.1.entry", made.id);

    // Only what the entry is given itself is stored; the required body stays with the origin.
    app.put(format!("{ENTRIES}/{}", made.id))
        .acting_as(&user)
        .json(json!({ "title": "Hallo", "slug": "hallo", "published": true, "data": { "subtitle": "Untertitel" } }))
        .await
        .assert_session_has("status", "entries.updated");

    let made = Entry::find(made.id).await?.unwrap();

    assert_eq!(made.data, json!({ "subtitle": "Untertitel" }));

    app.get("/de/articles/hallo").await.assert_ok();
    app.get("/articles/hallo").await.assert_not_found();

    let drawn = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/subtitle"), Some(&json!("Untertitel")));
    assert_eq!(drawn.data.pointer("/entry/body"), Some(&json!("<p>Text</p>")));
    assert_eq!(drawn.data.pointer("/entry/url"), Some(&json!("/de/articles/hallo")));
    assert_eq!(drawn.data.pointer("/entry/category/label"), Some(&json!("Neuigkeiten")));
    assert_eq!(drawn.data.pointer("/site/locale"), Some(&json!("de-DE")));
    assert_eq!(drawn.data.pointer("/site/url"), Some(&json!("/de")));
    assert_eq!(drawn.data.pointer("/collection/url"), Some(&json!("/de/articles")));

    // What changes on the default website shows where it's taken over.
    let mut origin = origin;
    origin
        .update()
        .data(json!({ "subtitle": "Hello", "body": "Changed", "category": "guide" }))
        .await?;
    app::pages::clear().await?;

    let drawn = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/entry/body"), Some(&json!("<p>Changed</p>")));
    assert_eq!(drawn.data.pointer("/entry/subtitle"), Some(&json!("Untertitel")));

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn each_website_has_its_own_entries_slugs_and_lists(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let english = article("News", "default", None).await?;

    article("Only", "default", None).await?;
    article("News", "de", Some(english.id)).await?;
    article("Eigen", "de", None).await?;

    // The same slug is free on another website, and taken on the entry's own.
    app.post(ENTRIES)
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .json(json!({ "title": "Only", "data": { "body": "Text" } }))
        .await
        .assert_session_has("status", "entries.created");

    app.post(ENTRIES)
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .json(json!({ "title": "Eigen", "data": { "body": "Text" } }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("slug", "validation.slug_taken")]);

    app.get(ENTRIES)
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_inertia()
        .equals("entries.total", 3);

    app.get(ENTRIES)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 2)
        .missing("missing.0");

    let list = app::pages::draw("/de/articles", 1).await?.unwrap();
    let titles: Vec<_> = list.data["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry["title"].as_str().unwrap(), entry["url"].as_str().unwrap()))
        .collect();

    assert_eq!(titles.len(), 2);
    assert!(titles.contains(&("News", "/de/articles/news")));
    assert!(titles.contains(&("Eigen", "/de/articles/eigen")));
    assert_eq!(list.data.pointer("/collection/title"), Some(&json!("Artikel")));

    let sitemap = app.get("/sitemap.xml").await.assert_ok().text();

    for address in [
        "/articles/only<",
        "/de/articles/eigen<",
        "/de/articles/news<",
        "/de/articles<",
    ] {
        assert!(sitemap.contains(address), "{address} in {sitemap}");
    }

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn deleting_an_entry_leaves_what_other_websites_took_over(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let origin = article("Hello", "default", None).await?;

    let made = Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("articles")
                .site("de")
                .origin_id(Some(origin.id))
                .slug("hallo")
                .published(true)
                .data(json!({ "subtitle": "Hallo" }))
        })
        .create()
        .await?;

    app.delete(format!("{ENTRIES}/{}", origin.id))
        .acting_as(&user)
        .await
        .assert_session_has("status", "entries.deleted");

    let made = Entry::find(made.id).await?.unwrap();

    assert_eq!(made.origin_id, None);
    assert_eq!(
        made.data,
        json!({ "subtitle": "Hallo", "body": "Text", "category": "news" })
    );

    app.get("/de/articles/hallo").await.assert_ok();

    Ok(())
}
