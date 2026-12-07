use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::globals::GlobalSet;
use app::models::{Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because these tests write global sets.
/// Its `pages` collection lets an entry describe itself to search engines.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "globals-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(
        folder.join("collections/pages.yaml"),
        "title: Pages\nroute: /{slug}\nfields:\n- handle: meta_description\n  type: textarea\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

#[laravel::test(app = app_with_own_content)]
async fn a_global_set_is_created_given_fields_and_filled(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/globals").await.assert_redirect_to("/admin/login");

    app.get("/admin/globals")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/Globals/Index")
        .equals("sets", json!([]));

    app.post("/admin/globals")
        .acting_as(&user)
        .json(json!({ "handle": "company", "title": { "en": "Company", "de": "Firma" } }))
        .header("x-inertia", "true")
        .await
        .assert_redirect_to("/admin/globals/company/blueprint")
        .assert_session_has("status", "globals.created");

    app.put("/admin/globals/company/blueprint")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Company", "de": "Firma" },
            "tabs": [{ "fields": [
                // A set has no title of its own, so a field may be called that.
                { "handle": "title", "type": "text", "required": true },
                { "handle": "phone", "type": "text" },
            ] }],
        }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "globals.blueprint_updated");

    app.get("/admin/globals/company/edit")
        .acting_as(&user)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .component("Admin/Globals/Edit")
        .equals("set.title", "Firma")
        .equals("set.tabs.0.fields.1.handle", "phone");

    app.put("/admin/globals/company")
        .acting_as(&user)
        .json(json!({ "data": { "phone": "0123" } }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["data.title"]);

    app.put("/admin/globals/company")
        .acting_as(&user)
        .json(json!({ "data": { "title": "ACME", "phone": "0123", "unknown": "dropped" } }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "globals.updated");

    let set = GlobalSet::find("company").await?.unwrap();

    assert_eq!(json!(set.data), json!({ "title": "ACME", "phone": "0123" }));

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_global_set_needs_a_handle_templates_can_write(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for handle in ["", "Company", "my-set", "1st"] {
        app.post("/admin/globals")
            .acting_as(&user)
            .json(json!({ "handle": handle, "title": { "en": "Company" } }))
            .header("x-inertia", "true")
            .await
            .assert_invalid(&["handle"]);
    }

    app.post("/admin/globals")
        .acting_as(&user)
        .json(json!({ "handle": "company" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["title.en"]);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn removing_a_field_removes_its_value_and_a_set_can_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    GlobalSet::parse(
        "company",
        "title: Company\nfields:\n- handle: phone\n  type: text\n- handle: fax\n  type: text\ndata:\n  phone: '1'\n  fax: '2'\n",
    )
    .unwrap()
    .save()
    .await?;

    app.put("/admin/globals/company/blueprint")
        .acting_as(&user)
        .json(json!({ "title": { "en": "Company" }, "tabs": [{ "fields": [{ "handle": "phone", "type": "text" }] }] }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "globals.blueprint_updated");

    assert_eq!(
        json!(GlobalSet::find("company").await?.unwrap().data),
        json!({ "phone": "1" })
    );

    app.delete("/admin/globals/company")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/globals")
        .assert_session_has("status", "globals.deleted");

    assert!(GlobalSet::find("company").await?.is_none());
    app.get("/admin/globals/company/edit")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn templates_are_given_the_globals_and_entries_override_the_seo_defaults(
    app: Application,
) -> laravel::Result<()> {
    GlobalSet::parse(
        "seo",
        "title: SEO\nfields:\n- handle: site_name\n  type: text\n- handle: meta_description\n  type: textarea\n- handle: noindex\n  type: toggle\ndata:\n  site_name: ACME\n  meta_description: We make everything.\n  noindex: true\n",
    )
    .unwrap()
    .save()
    .await?;

    let page = |slug: &'static str, title: &'static str, description: &'static str| {
        Entry::factory()
            .state(move |entry, _| {
                entry
                    .collection("pages")
                    .slug(slug)
                    .title(title)
                    .published(true)
                    .data(json!({ "meta_description": description }))
            })
            .create()
    };

    page("about", "About us", "").await?;
    page("jobs", "Jobs", "Work with us.").await?;

    app.get("/about")
        .await
        .assert_ok()
        .assert_see_html("<title>About us | ACME</title>")
        .assert_see_html(r#"<meta name="description" content="We make everything.">"#)
        .assert_see_html(r#"<meta name="robots" content="noindex, nofollow">"#);

    let drawn = app::pages::draw("/about", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/globals/seo/site_name"), Some(&json!("ACME")));
    assert_eq!(drawn.data.pointer("/seo/title"), Some(&json!("About us | ACME")));
    assert_eq!(
        drawn.data.pointer("/seo/description"),
        Some(&json!("We make everything."))
    );

    app.get("/jobs")
        .await
        .assert_ok()
        .assert_see_html(r#"<meta name="description" content="Work with us.">"#);

    let drawn = app::pages::draw("/jobs", 1).await?.unwrap();

    assert_eq!(drawn.data.pointer("/seo/description"), Some(&json!("Work with us.")));

    Ok(())
}

#[laravel::test]
async fn a_site_without_globals_names_itself_after_the_application(app: Application) -> laravel::Result<()> {
    Entry::factory()
        .state(|entry, _| {
            entry
                .collection("pages")
                .slug("about")
                .title("About us")
                .published(true)
        })
        .create()
        .await?;

    let name = laravel::config().app.name.clone();

    app.get("/about")
        .await
        .assert_ok()
        .assert_dont_see_html(r#"<meta name="robots""#);

    let drawn = app::pages::draw("/about", 1).await?.unwrap();

    assert_eq!(
        drawn.data.pointer("/seo/title"),
        Some(&json!(format!("About us | {name}")))
    );

    Ok(())
}
