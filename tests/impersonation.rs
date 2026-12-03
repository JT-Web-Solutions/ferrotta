use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test, with three roles besides the
/// administrator: `support` may sign in as others, `editor` and `manager` may not.
fn app_with_roles() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "impersonation-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("roles")).unwrap();

    for (file, permissions) in [
        ("support", "[entries, users, users.impersonate]"),
        ("editor", "[entries]"),
        ("manager", "[entries, settings]"),
    ] {
        let yaml = format!("title: {file}\npermissions: {permissions}\n");

        std::fs::write(folder.join(format!("roles/{file}.yaml")), yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn user_with_role(role: &'static str) -> laravel::Result<User> {
    User::factory().state(move |user, _| user.role(role)).create().await
}

#[laravel::test(app = app_with_roles)]
async fn an_administrator_signs_in_as_a_user_and_switches_back(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = user_with_role("editor").await?;

    app.get(format!("/admin/users/{}/edit", editor.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("impersonable", true)
        .equals("auth.impersonator", json!(null));

    let switched = app
        .post(format!("/admin/users/{}/impersonation", editor.id))
        .acting_as(&admin)
        .await;

    switched
        .assert_authenticated_as(&editor)
        .assert_session_has("impersonator", admin.id);

    app.get("/admin")
        .with_cookies_from(&switched)
        .await
        .assert_inertia()
        .equals("auth.user.id", editor.id)
        .equals("auth.permissions", json!(["entries"]))
        .equals("auth.impersonator.name", admin.name.as_str());

    app.get("/admin/users")
        .with_cookies_from(&switched)
        .await
        .assert_forbidden();

    let back = app.delete("/admin/impersonation").with_cookies_from(&switched).await;

    back.assert_authenticated_as(&admin)
        .assert_session_missing("impersonator")
        .assert_session_has("status", "users.impersonation.ended")
        .assert_redirect_to("/admin/users");

    Ok(())
}

#[laravel::test(app = app_with_roles)]
async fn signing_in_as_someone_else_never_gives_more_than_the_own_role(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let support = user_with_role("support").await?;
    let editor = user_with_role("editor").await?;
    let manager = user_with_role("manager").await?;
    let impersonation = |user: &User| format!("/admin/users/{}/impersonation", user.id);

    app.post(impersonation(&editor))
        .await
        .assert_redirect_to("/admin/login");

    // Without the permission, and without the users area, nobody switches.
    app.post(impersonation(&editor))
        .acting_as(&manager)
        .await
        .assert_forbidden();

    app.get("/admin/users")
        .acting_as(&support)
        .await
        .assert_inertia()
        .equals("impersonable", json!([editor.id]));

    for stronger in [&admin, &manager, &support] {
        app.post(impersonation(stronger))
            .acting_as(&support)
            .await
            .assert_forbidden();
    }

    app.post(impersonation(&editor))
        .acting_as(&support)
        .await
        .assert_authenticated_as(&editor);

    // An administrator reaches everyone but themselves.
    app.post(impersonation(&admin))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.post(impersonation(&support))
        .acting_as(&admin)
        .await
        .assert_authenticated_as(&support);

    Ok(())
}

#[laravel::test(app = app_with_roles)]
async fn nobody_switches_twice_or_back_without_having_switched(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let support = user_with_role("support").await?;
    let editor = user_with_role("editor").await?;

    app.delete("/admin/impersonation")
        .acting_as(&admin)
        .await
        .assert_not_found();

    app.post(format!("/admin/users/{}/impersonation", editor.id))
        .acting_as(&support)
        .with_session(json!({ "impersonator": admin.id }))
        .await
        .assert_forbidden();

    app.get("/admin/users")
        .acting_as(&support)
        .with_session(json!({ "impersonator": admin.id }))
        .await
        .assert_inertia()
        .equals("impersonable", json!([]));

    // Whoever was deleted while they were someone else is signed out.
    let gone = admin.id;
    admin.delete().await?;

    app.delete("/admin/impersonation")
        .acting_as(&editor)
        .with_session(json!({ "impersonator": gone }))
        .await
        .assert_guest();

    Ok(())
}

#[laravel::test(app = app_with_roles)]
async fn errors_are_shown_on_a_page_of_their_own(app: Application) -> laravel::Result<()> {
    let editor = user_with_role("editor").await?;

    app.get("/admin/settings")
        .acting_as(&editor)
        .await
        .assert_forbidden()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 403)
        .equals("auth.user.id", editor.id);

    app.get("/admin/nothing-here")
        .acting_as(&editor)
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);

    Ok(())
}
