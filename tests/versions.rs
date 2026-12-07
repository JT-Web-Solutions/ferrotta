use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::mail::{ReviewDecided, ReviewRequested};
use app::models::{Entry, EntryRevision, User};
use app::workflows::Workflow;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

const REVIEW: &str = "
title:
  en: Review
  de: Prüfung
steps:
  - title: Editorial
    roles:
      - editor
  - title: Legal
    roles:
      - legal
bypass:
  - chief
";

/// An application whose content folder belongs to one test. News keep versions, posts also pass
/// a review by an editor and then by legal, and pages keep nothing.
fn app_with_versions() -> Application {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "versions-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);

    for (file, yaml) in [
        (
            "collections/news.yaml",
            "title: News\nroute: /news/{slug}\nrevisions: true\n",
        ),
        (
            "collections/posts.yaml",
            "title: Posts\nroute: /posts/{slug}\nrevisions: true\nworkflow: review\n",
        ),
        ("collections/pages.yaml", "title: Pages\nroute: /{slug}\n"),
        ("workflows/review.yaml", REVIEW),
        ("roles/writer.yaml", "title: Writer\npermissions:\n  - entries\n"),
        ("roles/editor.yaml", "title: Editor\npermissions:\n  - entries\n"),
        ("roles/legal.yaml", "title: Legal\npermissions:\n  - entries\n"),
        ("roles/chief.yaml", "title: Chief\npermissions:\n  - entries\n"),
    ] {
        let path = folder.join(file);

        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, yaml).unwrap();
    }

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .create()
}

async fn with_role(role: &'static str) -> laravel::Result<User> {
    User::factory().state(move |user, _| user.role(role)).create().await
}

async fn the_entry() -> laravel::Result<Entry> {
    Ok(Entry::query().first().await?.unwrap())
}

fn save(app: &Application, user: &User, address: &str, publish: bool, title: &str) -> laravel::testing::TestRequest {
    let form = json!({ "title": title, "slug": "hello", "published": publish });

    if address.ends_with("/entries") {
        app.post(address)
    } else {
        app.put(address)
    }
    .acting_as(user)
    .json(form)
    .header("x-inertia", "true")
}

#[laravel::test(app = app_with_versions)]
async fn changes_to_a_published_entry_stay_a_draft_until_they_are_published(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    save(&app, &admin, "/admin/collections/news/entries", true, "Hello")
        .await
        .assert_session_has("status", "entries.published_now");

    let entry = the_entry().await?;
    let address = format!("/admin/collections/news/entries/{}", entry.id);

    assert!(entry.published);
    app.get("/news/hello").await.assert_ok().assert_see("Hello");

    save(&app, &admin, &address, false, "Changed")
        .await
        .assert_session_has("status", "entries.draft_saved");

    let entry = the_entry().await?;

    assert_eq!(entry.title, "Hello");
    assert!(entry.working.is_some());
    app.get("/news/hello").await.assert_ok().assert_dont_see("Changed");
    app.get(format!("{address}/preview"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_see("Changed");
    app.get(format!("{address}/edit"))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entry.title", "Changed")
        .equals("versions.changed", true)
        .equals("versions.needs_approval", false)
        .equals("versions.history.0.event", "saved")
        .equals("versions.history.1.event", "published");
    app.get("/admin/collections/news/entries")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("entries.data.0.changed", true);

    save(&app, &admin, &address, true, "Changed").await;

    let entry = the_entry().await?;

    assert_eq!(entry.title, "Changed");
    assert!(entry.working.is_none());
    app.get("/news/hello").await.assert_ok().assert_see("Changed");

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn changes_are_discarded_versions_restored_and_entries_unpublished(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    save(&app, &admin, "/admin/collections/news/entries", true, "First").await;

    let entry = the_entry().await?;
    let address = format!("/admin/collections/news/entries/{}", entry.id);
    let first = EntryRevision::query().first().await?.unwrap();

    save(&app, &admin, &address, false, "Second").await;
    app.delete(format!("{address}/draft"))
        .acting_as(&admin)
        .await
        .assert_session_has("status", "entries.draft_discarded");
    assert!(the_entry().await?.working.is_none());

    save(&app, &admin, &address, true, "Second").await;
    app.post(format!("{address}/revisions/{}/restoration", first.id))
        .acting_as(&admin)
        .await
        .assert_session_has("status", "entries.restored");

    let entry = the_entry().await?;

    assert_eq!(entry.title, "Second");
    assert_eq!(entry.candidate().title, "First");

    app.delete(format!("{address}/publication"))
        .acting_as(&admin)
        .await
        .assert_session_has("status", "entries.unpublished");

    let entry = the_entry().await?;

    assert!(!entry.published);
    assert_eq!(entry.title, "First");
    app.get("/news/hello").await.assert_not_found();

    // A collection that keeps no versions has none of this.
    let page = Entry::factory()
        .state(|entry, _| entry.collection("pages").published(true))
        .create()
        .await?;

    app.delete(format!("/admin/collections/pages/entries/{}/publication", page.id))
        .acting_as(&admin)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn an_entry_passes_every_step_of_its_workflow_before_it_is_published(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let writer = with_role("writer").await?;
    let editor = with_role("editor").await?;
    let legal = with_role("legal").await?;

    save(&app, &writer, "/admin/collections/posts/entries", true, "Hello")
        .await
        .assert_session_has("status", "entries.submitted");

    let entry = the_entry().await?;
    let address = format!("/admin/collections/posts/entries/{}", entry.id);
    let decide = |user: &User, decision: &str, form: Value| {
        app.post(format!("{address}/{decision}"))
            .acting_as(user)
            .json(form)
            .header("x-inertia", "true")
    };

    assert!(!entry.published);
    assert_eq!(entry.in_review().unwrap().step, 0);
    mail.assert_queued_where::<ReviewRequested>(|sent| {
        sent.has_to(&editor.email) && sent.mailable().step == "Editorial" && sent.mailable().by == writer.name
    });

    // Whoever waits for an approval neither changes the entry nor approves it.
    save(&app, &writer, &address, false, "Sneaky")
        .await
        .assert_invalid_messages(&[("review", "entries.review.locked")]);
    decide(&writer, "approval", json!({})).await.assert_forbidden();
    decide(&legal, "approval", json!({})).await.assert_forbidden();

    app.get(format!("{address}/edit"))
        .acting_as(&editor)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .equals("versions.review.step", 0)
        .equals("versions.review.steps.1", "Legal")
        .equals("versions.review.by", writer.name.as_str())
        .equals("versions.review.may_decide", true);
    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("reviews.0.title", "Hello")
        .equals("reviews.0.step", "Editorial");
    app.get("/admin")
        .acting_as(&legal)
        .await
        .assert_inertia()
        .equals("reviews", json!([]));

    decide(&editor, "approval", json!({ "note": "Reads well" }))
        .await
        .assert_session_has("status", "entries.review.approved");
    assert_eq!(the_entry().await?.in_review().unwrap().step, 1);
    mail.assert_queued_where::<ReviewRequested>(|sent| sent.has_to(&legal.email) && sent.mailable().step == "Legal");

    decide(&legal, "rejection", json!({ "note": " " }))
        .await
        .assert_invalid_messages(&[("note", "validation.required")]);
    decide(&legal, "rejection", json!({ "note": "Name the source" }))
        .await
        .assert_session_has("status", "entries.review.rejected");
    assert!(the_entry().await?.review.is_none());
    mail.assert_queued_where::<ReviewDecided>(|sent| {
        sent.has_to(&writer.email)
            && !sent.mailable().approved
            && sent.mailable().note.as_deref() == Some("Name the source")
    });

    save(&app, &writer, &address, true, "Hello again").await;
    decide(&editor, "approval", json!({})).await;
    decide(&legal, "approval", json!({}))
        .await
        .assert_session_has("status", "entries.review.published");

    let entry = the_entry().await?;

    assert!(entry.published);
    assert!(entry.review.is_none());
    assert_eq!(entry.title, "Hello again");
    app.get("/posts/hello").await.assert_ok().assert_see("Hello again");
    mail.assert_queued_where::<ReviewDecided>(|sent| sent.has_to(&writer.email) && sent.mailable().approved);

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn those_who_may_approve_a_step_do_not_wait_for_it(app: Application) -> laravel::Result<()> {
    let editor = with_role("editor").await?;
    let writer = with_role("writer").await?;
    let chief = with_role("chief").await?;

    save(&app, &editor, "/admin/collections/posts/entries", true, "Hello").await;

    let entry = the_entry().await?;
    let address = format!("/admin/collections/posts/entries/{}", entry.id);

    // The editor's own step counts as approved, so the entry waits for legal.
    assert_eq!(entry.in_review().unwrap().step, 1);

    // Someone else can't take the request back; whoever asked can.
    app.delete(format!("{address}/review"))
        .acting_as(&writer)
        .await
        .assert_forbidden();
    app.delete(format!("{address}/review"))
        .acting_as(&editor)
        .await
        .assert_session_has("status", "entries.review.withdrawn");
    assert!(the_entry().await?.review.is_none());

    // A role that the workflow lets through publishes right away.
    save(&app, &chief, &address, true, "Hello")
        .await
        .assert_session_has("status", "entries.published_now");
    assert!(the_entry().await?.published);

    app.get("/admin/collections/posts/entries/create")
        .acting_as(&writer)
        .await
        .assert_inertia()
        .equals("needs_approval", true);

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn a_collection_chooses_its_versions_and_its_workflow(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let update = |handle: &str, form: Value| {
        app.put(format!("/admin/collections/{handle}"))
            .acting_as(&admin)
            .json(form)
            .header("x-inertia", "true")
    };

    update("pages", json!({ "title": { "en": "Pages" }, "workflow": "missing" }))
        .await
        .assert_invalid_messages(&[("workflow", "validation.invalid")]);

    // A workflow keeps what waits in the versions, so it switches them on.
    update("pages", json!({ "title": { "en": "Pages" }, "workflow": "review" }))
        .await
        .assert_session_has("status", "collections.updated");

    let pages = Collection::find("pages").await?.unwrap();

    assert!(pages.revisions);
    assert_eq!(pages.workflow.as_deref(), Some("review"));

    // Versions can't go while they hold changes that are nowhere else.
    save(&app, &admin, "/admin/collections/news/entries", true, "Hello").await;

    let entry = the_entry().await?;

    save(
        &app,
        &admin,
        &format!("/admin/collections/news/entries/{}", entry.id),
        false,
        "Changed",
    )
    .await;

    update("news", json!({ "title": { "en": "News" }, "route": "/news/{slug}" }))
        .await
        .assert_invalid_messages(&[("revisions", "validation.revisions_in_use")]);

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn workflows_are_laid_out_in_the_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let writer = with_role("writer").await?;
    let create = |user: &User, form: Value| {
        app.post("/admin/workflows")
            .acting_as(user)
            .json(form)
            .header("x-inertia", "true")
    };

    app.get("/admin/workflows").acting_as(&writer).await.assert_forbidden();
    app.get("/admin/workflows")
        .acting_as(&admin)
        .with_session(json!({ "locale": "de" }))
        .await
        .assert_inertia()
        .component("Admin/Workflows/Index")
        .equals("workflows.0.title", "Prüfung")
        .equals("workflows.0.steps", 2)
        .equals("workflows.0.collections.0", "Posts");

    create(
        &admin,
        json!({
            "handle": "review",
            "title": { "en": "" },
            "steps": [{ "title": { "en": "" } }, { "title": { "en": "Check" }, "roles": ["nobody"] }],
        }),
    )
    .await
    .assert_invalid_messages(&[
        ("handle", "validation.workflow_taken"),
        ("title.en", "validation.required"),
        ("steps.0.title.en", "validation.required"),
        ("steps.0.approvers", "validation.workflow_approvers"),
        ("steps.1.approvers", "validation.invalid"),
    ]);

    create(
        &admin,
        json!({
            "handle": "quick",
            "title": { "en": "Quick" },
            "steps": [{ "title": { "en": "Check" }, "roles": ["editor"], "users": [writer.id] }],
            "bypass": ["chief"],
        }),
    )
    .await
    .assert_redirect_to("/admin/workflows/quick/edit");

    let quick = Workflow::find("quick").await?.unwrap();

    assert_eq!(quick.steps[0].users, vec![writer.id]);
    assert_eq!(quick.bypass, vec!["chief"]);

    // Deleting a workflow frees its collections and what waited in them.
    save(&app, &writer, "/admin/collections/posts/entries", true, "Hello").await;
    assert!(the_entry().await?.review.is_some());

    app.delete("/admin/workflows/review")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/workflows");

    assert!(Workflow::find("review").await?.is_none());
    assert!(Collection::find("posts").await?.unwrap().workflow.is_none());
    assert!(the_entry().await?.review.is_none());

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn a_version_can_be_read_to_compare_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/admin/collections/news/entries")
        .acting_as(&user)
        .json(json!({ "title": "First words", "slug": "words" }))
        .await
        .assert_redirect();

    let entry = Entry::query().first().await?.unwrap();
    let url = format!("/admin/collections/news/entries/{}", entry.id);

    app.put(&url)
        .acting_as(&user)
        .json(json!({ "title": "Second words", "slug": "words" }))
        .await
        .assert_redirect();

    let revisions = EntryRevision::query().order_by(EntryRevision::id).get().await?;

    app.get(format!("{url}/revisions/{}", revisions[0].id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_path("title", "First words");
    app.get(format!("{url}/revisions/{}", revisions[1].id))
        .acting_as(&user)
        .await
        .assert_json_path("title", "Second words");
    app.get(format!("{url}/revisions/0"))
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_versions)]
async fn a_preview_can_be_shared_with_someone_without_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.collection("pages").title("Still a secret").slug("secret"))
        .create()
        .await?;

    app.get("/secret").await.assert_not_found();

    app.get(format!("/admin/collections/pages/entries/{}/edit", entry.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("shared_preview.days", 7);

    let shared = app::api::shared_preview_url(entry.id)?;
    let path = &shared[shared.find("/preview/").unwrap()..];

    // Nobody is signed in here.
    app.get(path)
        .await
        .assert_ok()
        .assert_see("Still a secret")
        .assert_header_contains("x-robots-tag", "noindex");

    // The link is good for this entry only, and not for good.
    app.get(path.replace(&format!("/{}/", entry.id), "/999/"))
        .await
        .assert_not_found();

    app.travel(8.days());
    app.get(path).await.assert_not_found();

    Ok(())
}
