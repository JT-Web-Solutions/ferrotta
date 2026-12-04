use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Asset, Entry, User};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const THINGS: &str = "
title: Things
route: /things/{slug}
fields:
  - handle: color
    type: color
  - handle: opens
    type: time
  - handle: snippet
    type: code
  - handle: film
    type: video
  - handle: button
    type: link
    collection: things
  - handle: elsewhere
    type: link
  - handle: authors
    type: users
    max: 2
  - handle: steps
    type: list
    max: 3
  - handle: prices
    type: table
  - handle: contact
    type: email
  - handle: hotline
    type: phone
  - handle: size
    type: radio
    options:
      s: Small
      l: Large
  - handle: extras
    type: checkboxes
    options:
      gift: Gift wrap
      card: Greeting card
";

/// An application whose content folder belongs to one test, with a collection that has a field
/// of every newer type.
fn app_with_fields() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "fields-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(folder.join("collections/things.yaml"), THINGS).unwrap();
    std::fs::write(folder.join("settings.yaml"), "api:\n  public: true\n").unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn thing(title: &'static str) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| {
            entry
                .collection("things")
                .title(title)
                .slug(title.to_lowercase())
                .published(true)
        })
        .create()
        .await
}

async fn save(app: &Application, user: &User, entry: &Entry, data: Value) -> laravel::testing::TestResponse {
    app.put(format!("/admin/collections/things/entries/{}", entry.id))
        .acting_as(user)
        .json(json!({ "title": entry.title, "slug": entry.slug, "published": true, "data": data }))
        .header("x-inertia", "true")
        .await
}

#[laravel::test(app = app_with_fields)]
async fn values_are_cleaned_and_shown_as_templates_take_them(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .state(|user, _| user.name("Ada Lovelace"))
        .create()
        .await?;
    let target = thing("Target").await?;
    let entry = thing("Lamp").await?;

    save(
        &app,
        &user,
        &entry,
        json!({
            "color": "#1A7",
            "opens": "08:30:00",
            "snippet": "fn main() {\n    run();\n}\n",
            "film": "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=5",
            "button": format!("entry::{}", target.id),
            "elsewhere": "mailto:hello@example.com",
            "authors": [user.id, user.id],
            "steps": [" Unpack ", "", "Plug in"],
            "prices": [["Size", "Price"], ["", ""], ["Small"]],
            "contact": "shop@example.com",
            "hotline": "+49 2921 12345",
            "size": "l",
            "extras": ["card", "gift"],
        }),
    )
    .await
    .assert_session_has("status", "entries.updated");

    let stored = entry.fresh().await?.unwrap().data;

    assert_eq!(stored["color"], "#11aa77");
    assert_eq!(stored["opens"], "08:30");
    assert_eq!(stored["snippet"], "fn main() {\n    run();\n}");
    assert_eq!(stored["authors"], json!([user.id]));
    assert_eq!(stored["steps"], json!(["Unpack", "Plug in"]));
    assert_eq!(stored["prices"], json!([["Size", "Price"], ["Small", ""]]));
    assert_eq!(stored["extras"], json!(["gift", "card"]));

    app.get(format!("/api/v1/collections/things/entries/{}", entry.id))
        .await
        .assert_ok()
        .assert_json_path("data.color", "#11aa77")
        .assert_json_path("data.opens", "08:30")
        .assert_json_path(
            "data.film",
            json!({
                "url": "https://www.youtube.com/watch?v=dQw4w9WgXcQ&t=5",
                "provider": "youtube",
                "id": "dQw4w9WgXcQ",
                "embed_url": "https://www.youtube-nocookie.com/embed/dQw4w9WgXcQ",
            }),
        )
        .assert_json_path(
            "data.button",
            json!({ "type": "entry", "url": "/things/target", "title": "Target", "id": target.id }),
        )
        .assert_json_path(
            "data.elsewhere",
            json!({ "type": "url", "url": "mailto:hello@example.com" }),
        )
        // Of a user, only the name leaves the admin.
        .assert_json_path("data.authors", json!([{ "id": user.id, "name": "Ada Lovelace" }]))
        .assert_json_path("data.steps", json!(["Unpack", "Plug in"]))
        .assert_json_path("data.prices.1", json!(["Small", ""]))
        .assert_json_path("data.contact", "shop@example.com")
        .assert_json_path("data.size", json!({ "value": "l", "label": "Large" }))
        .assert_json_path("data.extras.1", json!({ "value": "card", "label": "Greeting card" }));

    // The page finds the entry by what a list or a table holds.
    app.get("/api/v1/collections/things/entries?filter[steps]=Unpack")
        .await
        .assert_ok()
        .assert_json_count_at("data", 1);

    Ok(())
}

#[laravel::test(app = app_with_fields)]
async fn a_link_follows_what_it_leads_to(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut target = thing("Target").await?;
    let entry = thing("Lamp").await?;
    let file = Asset::factory().create().await?;

    save(
        &app,
        &user,
        &entry,
        json!({ "button": format!("entry::{}", target.id), "elsewhere": format!("asset::{}", file.id) }),
    )
    .await
    .assert_session_has("status", "entries.updated");

    let shown: Value = app
        .get(format!("/api/v1/collections/things/entries/{}", entry.id))
        .await
        .assert_ok()
        .json();

    assert_eq!(shown["data"]["elsewhere"]["type"], "asset");
    assert!(
        shown["data"]["elsewhere"]["url"]
            .as_str()
            .is_some_and(|url| !url.is_empty())
    );

    // An entry that's taken back can't be linked to, so the link leads nowhere.
    target.update().published(false).await?;

    app.get(format!("/api/v1/collections/things/entries/{}", entry.id))
        .await
        .assert_ok()
        .assert_json_path("data.button", Value::Null);

    Ok(())
}

#[laravel::test(app = app_with_fields)]
async fn values_that_dont_fit_are_turned_down(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = thing("Lamp").await?;

    for (field, value) in [
        ("color", json!("red")),
        ("color", json!("#12345")),
        ("opens", json!("25:00")),
        ("opens", json!("8.30")),
        ("film", json!("my holiday video")),
        ("button", json!("javascript:alert(1)")),
        ("button", json!("entry::0")),
        // This field leads to addresses and files only.
        ("elsewhere", json!("entry::1")),
        ("authors", json!([1, 2, 3])),
        ("steps", json!(["one", "two", "three", "four"])),
        ("steps", json!("one")),
        ("prices", json!([["a"], "b"])),
        ("contact", json!("not an address")),
        ("size", json!("xxl")),
        ("extras", json!(["gift", "unknown"])),
    ] {
        save(&app, &user, &entry, json!({ field: value }))
            .await
            .assert_invalid(&[format!("data.{field}").as_str()]);
    }

    Ok(())
}

#[laravel::test(app = app_with_fields)]
async fn editors_pick_users_by_name(app: Application) -> laravel::Result<()> {
    let ada = User::factory()
        .state(|user, _| user.name("Ada Lovelace"))
        .create()
        .await?;
    let grace = User::factory()
        .state(|user, _| user.name("Grace Hopper"))
        .create()
        .await?;

    app.get("/admin/user-options").await.assert_redirect_to("/admin/login");

    let found: Value = app
        .get("/admin/user-options?search=grace")
        .acting_as(&ada)
        .await
        .assert_ok()
        .json();

    assert_eq!(found, json!([{ "id": grace.id, "title": "Grace Hopper" }]));

    app.get(format!("/admin/user-options?ids={}", ada.id))
        .acting_as(&grace)
        .await
        .assert_ok()
        .assert_json(json!([{ "id": ada.id, "title": "Ada Lovelace" }]));

    Ok(())
}
