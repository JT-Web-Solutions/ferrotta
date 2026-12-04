use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::models::{Activity, Redirection, User};
use laravel::testing::prelude::*;
use serde_json::json;

/// An application whose content folder belongs to one test.
fn app_with_own_content() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "activity-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        ("collections/articles.yaml", "title: Articles\n"),
        ("roles/writer.yaml", "title: Writer\npermissions:\n  - entries\n"),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

/// What the log holds, the oldest first: who, what they did, to which kind of thing, and its name.
async fn log() -> laravel::Result<Vec<(String, String, String, String)>> {
    Ok(Activity::query()
        .order_by(Activity::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|activity| (activity.user_name, activity.action, activity.kind, activity.subject))
        .collect())
}

fn row(who: &str, action: &str, kind: &str, subject: &str) -> (String, String, String, String) {
    (who.to_owned(), action.to_owned(), kind.to_owned(), subject.to_owned())
}

#[laravel::test(app = app_with_own_content)]
async fn changes_in_the_admin_are_recorded_with_who_made_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.name("Ada")).create().await?;
    let entries = "/admin/collections/articles/entries";

    app.post(entries)
        .acting_as(&admin)
        .json(json!({ "title": "Baking bread", "slug": "", "published": false, "data": {} }))
        .await
        .assert_redirect();

    // A submission that's turned away changes nothing, so nothing is recorded.
    app.post(entries)
        .acting_as(&admin)
        .json(json!({ "title": "", "slug": "Not A Slug" }))
        .await;

    app.post("/admin/roles")
        .acting_as(&admin)
        .json(json!({ "handle": "author", "title": { "en": "Author" }, "permissions": ["entries"] }))
        .await
        .assert_redirect();
    app.put("/admin/roles/author")
        .acting_as(&admin)
        .json(json!({ "title": { "en": "Authors" }, "permissions": [] }))
        .await
        .assert_redirect();
    app.delete("/admin/roles/author")
        .acting_as(&admin)
        .await
        .assert_redirect();

    assert_eq!(
        log().await?,
        [
            row("Ada", "created", "entry", "Baking bread"),
            row("Ada", "created", "role", "author"),
            row("Ada", "updated", "role", "author"),
            row("Ada", "deleted", "role", "author"),
        ]
    );

    let recorded = Activity::query().first().await?.unwrap();

    assert_eq!(recorded.user_id, Some(admin.id));
    assert_eq!(recorded.detail.as_deref(), Some("articles"));
    assert_eq!(recorded.site.as_deref(), Some("default"));

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn what_happens_by_itself_is_left_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().state(|user, _| user.name("Ada")).create().await?;

    // A visitor who follows a redirect counts as a hit, which nobody did in the admin.
    Redirection::create()
        .site("default")
        .source("/old")
        .target("/new")
        .status(301)
        .await?;
    app.get("/old").await.assert_status(301);

    assert_eq!(log().await?, []);

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin");

    assert_eq!(log().await?, [row("Ada", "signed_in", "user", "Ada")]);

    Ok(())
}

#[laravel::test(app = app_with_own_content)]
async fn the_log_is_for_those_who_manage_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().state(|user, _| user.name("Ada")).create().await?;
    let writer = User::factory().state(|user, _| user.role("writer")).create().await?;

    app.get("/admin/activity").acting_as(&writer).await.assert_forbidden();

    app.post("/admin/redirects")
        .acting_as(&admin)
        .json(json!({ "source": "/old", "target": "/new", "status": 301 }))
        .await
        .assert_redirect();

    app.get("/admin/activity")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Activity/Index")
        .equals("activities.data.0.kind", "redirect")
        .equals("activities.data.0.subject", "/old")
        .equals("activities.data.0.user_name", "Ada");

    app.get("/admin/activity?search=nothing")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("activities.total", 0);

    app.travel(400.days());
    app.command("activity:prune").await.assert_successful();

    assert_eq!(log().await?, []);

    Ok(())
}
