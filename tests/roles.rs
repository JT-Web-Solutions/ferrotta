use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Entry, User};
use app::roles::Role;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, because these tests write roles.
/// It has two collections and no role besides the administrator.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "roles-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("collections")).unwrap();

    for (file, yaml) in [("articles", "title: Articles\n"), ("pages", "title: Pages\n")] {
        std::fs::write(folder.join(format!("collections/{file}.yaml")), yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn user_with_role(role: &'static str) -> laravel::Result<User> {
    User::factory().state(move |user, _| user.role(role)).create().await
}

#[laravel::test(app = app_with_own_content)]
async fn roles_are_created_changed_and_deleted(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/roles").await.assert_redirect_to("/admin/login");

    app.get("/admin/roles")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Roles/Index")
        .equals("roles.0.handle", "admin")
        .equals("roles.0.fixed", true)
        .equals("roles.0.users", 1)
        .missing("roles.1");

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({ "handle": "admin", "title": { "en": " " }, "permissions": ["everything"] }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[
            ("handle", "validation.role_handle"),
            ("title.en", "validation.required"),
            ("permissions", "validation.invalid"),
        ]);

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({
            "handle": "author",
            "title": { "en": "Author", "de": "Autor" },
            "permissions": ["entries:articles", "assets.edit", "entries:articles"],
        }))
        .await
        .assert_redirect_to("/admin/roles")
        .assert_session_has("status", "roles.created");

    let author = Role::find("author").await?.expect("the role exists");

    assert_eq!(author.permissions, ["entries:articles", "assets.edit"]);

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({ "handle": "author", "title": { "en": "Another" } }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("handle", "validation.role_taken")]);

    app.get("/admin/roles/author/edit")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Roles/Edit")
        .equals("role.title.de", "Autor")
        .equals("role.permissions", json!(["entries:articles", "assets.edit"]))
        .equals("collections.0.handle", "articles");

    // Every collection's entries include those of each single one.
    app.put("/admin/roles/author")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Writer" }, "permissions": ["entries:pages", "entries", "settings"] }))
        .await
        .assert_session_has("status", "roles.updated");

    let writer = Role::find("author").await?.unwrap();

    assert_eq!(writer.title.in_locale("en"), "Writer");
    assert_eq!(writer.permissions, ["entries", "settings"]);

    // The administrator is built in.
    app.get("/admin/roles/admin/edit")
        .acting_as(&admin)
        .await
        .assert_not_found();
    app.delete("/admin/roles/admin")
        .acting_as(&admin)
        .await
        .assert_not_found();

    let user = user_with_role("author").await?;

    app.delete("/admin/roles/author")
        .acting_as(&admin)
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("role", "roles.in_use")]);

    user.delete().await?;

    app.delete("/admin/roles/author")
        .acting_as(&admin)
        .await
        .assert_session_has("status", "roles.deleted");

    assert!(Role::find("author").await?.is_none());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_role_opens_only_what_it_allows(app: Application) -> laravel::Result<()> {
    Role::parse(
        "author",
        "title: Author\npermissions:\n- entries:articles\n- globals.manage\n",
    )
    .map_err(laravel::Error::msg)?
    .save()
    .await?;

    let author = user_with_role("author").await?;

    app.get("/admin/collections")
        .acting_as(&author)
        .await
        .assert_inertia()
        .equals("collections.0.handle", "articles")
        .missing("collections.1")
        .equals("auth.permissions", json!(["entries:articles", "globals.manage"]));

    for (path, status) in [
        ("/admin", 200),
        ("/admin/collections/articles/entries", 200),
        ("/admin/collections/articles/entries/create", 200),
        ("/admin/collections/pages/entries", 403),
        ("/admin/collections/articles/edit", 403),
        // Managing global sets shows their list, but filling them in is another permission.
        ("/admin/globals", 200),
        ("/admin/globals/create", 200),
        ("/admin/globals/seo/edit", 403),
        ("/admin/navigation", 403),
        ("/admin/assets", 403),
        ("/admin/settings", 403),
        ("/admin/users", 403),
        ("/admin/roles", 403),
        // What an entry's fields need stays open to everyone who is signed in.
        ("/admin/asset-options", 200),
    ] {
        let response = app.get(path).acting_as(&author).await;

        assert_eq!(response.status(), status, "{path}");
    }

    app.post("/admin/collections/pages/entries")
        .acting_as(&author)
        .json(json!({ "title": "Not mine" }))
        .await
        .assert_forbidden();
    app.post("/admin/collections/articles/entries")
        .acting_as(&author)
        .json(json!({ "title": "Mine" }))
        .await
        .assert_session_has("status", "entries.created");

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn a_role_that_only_views_changes_nothing(app: Application) -> laravel::Result<()> {
    Role::parse(
        "guest",
        "title: Guest\npermissions:\n- entries.view:articles\n- assets.view\n- redirects.view\n",
    )
    .map_err(laravel::Error::msg)?
    .save()
    .await?;

    let admin = user_with_role("admin").await?;
    let guest = user_with_role("guest").await?;

    app.post("/admin/collections/articles/entries")
        .acting_as(&admin)
        .json(json!({ "title": "Hello" }))
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.expect("the entry was created").id;
    let entry_url = format!("/admin/collections/articles/entries/{entry}");

    app.get("/admin/collections")
        .acting_as(&guest)
        .await
        .assert_inertia()
        .equals("collections.0.handle", "articles")
        .missing("collections.1");

    for (path, status) in [
        ("/admin/collections/articles/entries".to_owned(), 200),
        (format!("{entry_url}/edit"), 200),
        ("/admin/collections/articles/entries/create".to_owned(), 403),
        ("/admin/collections/articles/import".to_owned(), 403),
        ("/admin/collections/pages/entries".to_owned(), 403),
        ("/admin/assets".to_owned(), 200),
        ("/admin/redirects".to_owned(), 200),
        ("/admin/redirects/create".to_owned(), 403),
        ("/admin/navigation".to_owned(), 403),
        ("/admin/globals".to_owned(), 403),
    ] {
        let response = app.get(&path).acting_as(&guest).await;

        assert_eq!(response.status(), status, "{path}");
    }

    app.post("/admin/collections/articles/entries")
        .acting_as(&guest)
        .json(json!({ "title": "Not allowed" }))
        .await
        .assert_forbidden();
    app.put(&entry_url)
        .acting_as(&guest)
        .json(json!({ "title": "Changed" }))
        .await
        .assert_forbidden();
    app.delete(&entry_url).acting_as(&guest).await.assert_forbidden();
    app.post("/admin/redirects")
        .acting_as(&guest)
        .json(json!({ "source": "/old", "target": "/new" }))
        .await
        .assert_forbidden();
    // Uploading from an entry is for those who work on something.
    app.post("/admin/assets").acting_as(&guest).await.assert_forbidden();

    app.assert_database_has("entries", json!({ "title": "Hello" })).await;

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn working_on_something_includes_seeing_it(_app: Application) -> laravel::Result<()> {
    let editor = Role::parse(
        "editor",
        "title: Editor\npermissions:\n- entries:articles\n- assets.edit\n- forms.submissions\n",
    )
    .map_err(laravel::Error::msg)?;

    assert!(editor.allows("entries.view:articles"));
    assert!(!editor.allows("entries.view:pages"));
    assert!(editor.allows("assets.view"));
    assert!(editor.allows("forms.view"));
    assert!(!editor.allows("globals.view"));
    assert!(editor.changes_something());

    let guest = Role::parse("guest", "title: Guest\npermissions:\n- entries.view\n").map_err(laravel::Error::msg)?;

    assert!(guest.allows("entries.view:pages"));
    assert!(!guest.allows("entries:pages"));
    assert!(!guest.changes_something());

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn users_are_given_roles_that_exist(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    // A user whose role was deleted can sign in, but opens nothing until they're given another.
    let stranded = user_with_role("gone").await?;

    app.get("/admin/collections")
        .acting_as(&stranded)
        .await
        .assert_inertia()
        .missing("collections.0")
        .equals("auth.permissions", json!([]));
    app.get("/admin/collections/pages/entries")
        .acting_as(&stranded)
        .await
        .assert_forbidden();

    app.put(format!("/admin/users/{}", stranded.id))
        .acting_as(&admin)
        .json(json!({ "name": stranded.name, "email": stranded.email, "role": "author" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("role", "validation.option")]);

    Role::parse("author", "title: Author\npermissions:\n- entries\n")
        .map_err(laravel::Error::msg)?
        .save()
        .await?;

    app.get(format!("/admin/users/{}/edit", stranded.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("roles.0.handle", "admin")
        .equals("roles.1.handle", "author")
        .equals("roles.1.title", "Author");

    app.put(format!("/admin/users/{}", stranded.id))
        .acting_as(&admin)
        .json(json!({ "name": stranded.name, "email": stranded.email, "role": "author" }))
        .await
        .assert_session_has("status", "users.updated");

    let author = User::find(stranded.id).await?.unwrap();

    app.get("/admin/collections/pages/entries")
        .acting_as(&author)
        .await
        .assert_ok();

    Ok(())
}
