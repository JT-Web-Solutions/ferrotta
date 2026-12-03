use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::globals::GlobalSet;
use app::models::{Entry, User};
use app::navigation::Navigation;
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

    for (file, yaml) in [
        (
            "globals/company.yaml",
            "title: Company\nfields:\n- handle: phone\n  type: text\n  required: true\n- handle: claim\n  type: text\ndata:\n  phone: '0123'\n  claim: Hello\n",
        ),
        (
            "navigation/main.yaml",
            "title: Main\nitems:\n- collection: articles\n- title: Elsewhere\n  url: https://example.com\n",
        ),
        (
            "roles/german.yaml",
            "title: German editor\npermissions: [entries, globals.edit, navigation.edit]\nwebsites: [de]\n",
        ),
    ] {
        std::fs::create_dir_all(folder.join(file).parent().unwrap()).unwrap();
        std::fs::write(folder.join(file), yaml).unwrap();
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

#[laravel::test(app = app_with_two_websites)]
async fn a_website_overrides_single_global_values(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    article("Hello", "default", None).await?;
    article("Hallo", "de", None).await?;

    app.get("/admin/globals/company/edit")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_inertia()
        .equals("origin.data.phone", "0123")
        .missing("set.data.phone");

    // The required phone number stays with the default website; only the claim is the website's own.
    app.put("/admin/globals/company")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .json(json!({ "data": { "claim": "Hallo" } }))
        .await
        .assert_session_has("status", "globals.updated");

    let set = GlobalSet::find("company").await?.unwrap();

    assert_eq!(set.data.get("claim"), Some(&json!("Hello")));
    assert_eq!(set.websites.get("de"), json!({ "claim": "Hallo" }).as_object());

    let german = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();
    let english = app::pages::draw("/articles/hello", 1).await?.unwrap();

    assert_eq!(german.data.pointer("/globals/company/claim"), Some(&json!("Hallo")));
    assert_eq!(german.data.pointer("/globals/company/phone"), Some(&json!("0123")));
    assert_eq!(english.data.pointer("/globals/company/claim"), Some(&json!("Hello")));

    // Taking every value over again leaves nothing of the website's own in the file.
    app.put("/admin/globals/company")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .json(json!({ "data": {} }))
        .await
        .assert_session_has("status", "globals.updated");

    assert!(GlobalSet::find("company").await?.unwrap().websites.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn a_website_shows_the_default_menu_until_it_has_its_own(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    article("Hallo", "de", None).await?;

    let drawn = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/nav/main/0/url"), Some(&json!("/de/articles")));
    assert_eq!(drawn.data.pointer("/nav/main/0/title"), Some(&json!("Artikel")));
    assert_eq!(drawn.data.pointer("/nav/main/1/title"), Some(&json!("Elsewhere")));

    app.get("/admin/navigation/main/edit")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_inertia()
        .equals("own", false)
        .equals("menu.items.1.title", "Elsewhere");

    app.put("/admin/navigation/main")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .json(json!({ "title": { "en": "Main" }, "items": [{ "title": "Anderswo", "url": "https://example.de" }] }))
        .await
        .assert_session_has("status", "navigation.updated");

    let menu = Navigation::find("main").await?.unwrap();

    assert_eq!(menu.items.len(), 2);
    assert_eq!(menu.websites["de"][0].title.as_deref(), Some("Anderswo"));

    app::pages::clear().await?;

    let drawn = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/nav/main/0/title"), Some(&json!("Anderswo")));
    assert_eq!(drawn.data.pointer("/nav/main/1"), None);

    app.get("/admin/navigation/main/edit")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_inertia()
        .equals("own", true);

    app.delete("/admin/navigation/main/own")
        .acting_as(&user)
        .with_session(json!({ "website": "de" }))
        .await
        .assert_session_has("status", "navigation.own.removed");

    assert!(Navigation::find("main").await?.unwrap().websites.is_empty());

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn a_page_knows_its_versions_on_other_websites(app: Application) -> laravel::Result<()> {
    let english = article("Hello", "default", None).await?;

    article("Hallo", "de", Some(english.id)).await?;
    article("Only", "default", None).await?;

    let drawn = app::pages::draw("/de/articles/hallo", 1).await?.unwrap();

    let site = laravel::config().app.url.trim_end_matches('/').to_owned();

    assert_eq!(
        drawn.data["translations"],
        json!([
            {
                "handle": "default", "title": "English", "locale": "en", "current": false,
                "url": "/articles/hello", "absolute_url": format!("{site}/articles/hello"),
            },
            {
                "handle": "de", "title": "Deutsch", "locale": "de-DE", "current": true,
                "url": "/de/articles/hallo", "absolute_url": format!("{site}/de/articles/hallo"),
            },
        ])
    );

    app.get("/de/articles/hallo")
        .await
        .assert_ok()
        .assert_see_html(&format!(
            "<link rel=\"alternate\" hreflang=\"en\" href=\"{site}/articles/hello\">"
        ))
        .assert_see_html("<html lang=\"de-DE\">");

    // A page that only one website has names no other versions.
    let only = app::pages::draw("/articles/only", 1).await?.unwrap();

    assert_eq!(only.data["translations"].as_array().map(Vec::len), Some(1));
    app.get("/articles/only").await.assert_ok().assert_dont_see("hreflang");

    let list = app::pages::draw("/de/articles", 1).await?.unwrap();

    assert_eq!(list.data.pointer("/translations/0/url"), Some(&json!("/articles")));
    assert_eq!(list.data.pointer("/translations/1/current"), Some(&json!(true)));

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn a_role_sees_and_edits_only_its_websites(app: Application) -> laravel::Result<()> {
    let editor = User::factory().state(|user, _| user.role("german")).create().await?;
    let english = article("Hello", "default", None).await?;
    let german = article("Hallo", "de", Some(english.id)).await?;

    // The German website is the only one there is for this role, whatever the session says.
    app.get(ENTRIES)
        .acting_as(&editor)
        .with_session(json!({ "website": "default" }))
        .await
        .assert_inertia()
        .equals("website", "de")
        .equals("websites.0.handle", "de")
        .missing("websites.1")
        .equals("entries.total", 1)
        .equals("entries.data.0.id", german.id);

    app.put("/admin/website")
        .acting_as(&editor)
        .json(json!({ "website": "default" }))
        .await
        .assert_forbidden();

    app.get(format!("{ENTRIES}/{}/edit", english.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();

    app.put(format!("{ENTRIES}/{}", english.id))
        .acting_as(&editor)
        .json(json!({ "title": "Taken over", "data": { "body": "Text" } }))
        .await
        .assert_forbidden();

    app.delete(format!("{ENTRIES}/{}", english.id))
        .acting_as(&editor)
        .await
        .assert_forbidden();

    app.get(format!("{ENTRIES}/{}/edit", german.id))
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("counterparts.0.website", "de")
        .missing("counterparts.1");

    // New entries, global values, and menus land on the role's website.
    app.post(ENTRIES)
        .acting_as(&editor)
        .json(json!({ "title": "Neu", "data": { "body": "Text" } }))
        .await
        .assert_session_has("status", "entries.created");

    app.put("/admin/globals/company")
        .acting_as(&editor)
        .json(json!({ "data": { "claim": "Hallo" } }))
        .await
        .assert_session_has("status", "globals.updated");

    let made = Entry::query().filter(Entry::slug.eq("neu")).first().await?.unwrap();
    let set = GlobalSet::find("company").await?.unwrap();

    assert_eq!(made.site, "de");
    assert_eq!(set.data.get("claim"), Some(&json!("Hello")));
    assert_eq!(set.websites["de"].get("claim"), Some(&json!("Hallo")));

    assert_eq!(Entry::find(english.id).await?.unwrap().title, "Hello");

    Ok(())
}

#[laravel::test(app = app_with_two_websites)]
async fn a_role_can_be_limited_to_websites(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.put("/admin/roles/german")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "German editor" }, "permissions": ["entries"], "websites": ["fr"] }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("websites", "validation.invalid")]);

    app.put("/admin/roles/german")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "German editor" }, "permissions": ["entries"], "websites": [] }))
        .await
        .assert_redirect_to("/admin/roles");

    let role = app::roles::Role::find("german").await?.unwrap();

    assert!(role.websites.is_empty());
    assert!(role.works_on("default"));

    app.get("/admin/roles/german/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("every_website.1.handle", "de");

    Ok(())
}
