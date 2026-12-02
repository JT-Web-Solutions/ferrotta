use app::jobs::PublishEntry;
use app::models::{Entry, User};
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

const ENTRIES: &str = "/admin/collections/pages/entries";
const LONG_AGO: &str = "2020-01-01T08:00:00Z";
const FAR_AHEAD: &str = "2099-01-01T08:00:00Z";

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

#[laravel::test]
async fn publishing_without_a_date_goes_live_now(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post(ENTRIES)
        .acting_as(&user)
        .json(json!({ "title": "Hello", "published": true, "publish_at": null }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert!(entry.published);
    assert!(entry.publish_at.is_some());
    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn a_date_in_the_future_schedules_the_entry(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post(ENTRIES)
        .acting_as(&user)
        .json(json!({ "title": "Hello", "published": true, "publish_at": FAR_AHEAD }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "entries.created");

    let entry = Entry::query().first().await?.unwrap();

    assert!(!entry.published);
    assert!(entry.is_scheduled());
    assert_eq!(entry.publish_at, Some(time(FAR_AHEAD)));
    queue.assert_pushed_times::<PublishEntry>(1);
    queue.assert_pushed_where::<PublishEntry>(|job| job.entry_id == entry.id);

    app.get(ENTRIES)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.data.0.published", false)
        .equals("entries.data.0.publish_at", FAR_AHEAD);

    Ok(())
}

#[laravel::test]
async fn a_date_in_the_past_publishes_right_away_and_is_kept(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let queue = queue::fake();

    app.post(ENTRIES)
        .acting_as(&user)
        .json(json!({ "title": "Hello", "published": true, "publish_at": LONG_AGO }))
        .header("x-inertia", "true")
        .await;

    let entry = Entry::query().first().await?.unwrap();

    assert!(entry.published);
    assert_eq!(entry.publish_at, Some(time(LONG_AGO)));
    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn saving_as_a_draft_cancels_a_schedule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let entry = Entry::factory()
        .state(|entry, _| entry.slug("hello").publish_at(Some(time(FAR_AHEAD))))
        .create()
        .await?;

    app.put(format!("{ENTRIES}/{}", entry.id))
        .acting_as(&user)
        .json(json!({ "title": "Hello", "slug": "hello", "published": false, "publish_at": FAR_AHEAD }))
        .header("x-inertia", "true")
        .await
        .assert_session_has("status", "entries.updated");

    let entry = entry.fresh().await?.unwrap();

    assert!(!entry.published);
    assert_eq!(entry.publish_at, None);

    Ok(())
}

#[laravel::test]
async fn a_due_entry_is_published_by_its_job(app: Application) -> laravel::Result<()> {
    let entry = Entry::factory()
        .state(|entry, _| entry.publish_at(Some(time(LONG_AGO))))
        .create()
        .await?;

    app.job(PublishEntry { entry_id: entry.id }).await.assert_succeeded();

    assert!(entry.fresh().await?.unwrap().published);

    Ok(())
}

#[laravel::test]
async fn the_job_leaves_other_entries_alone(app: Application) -> laravel::Result<()> {
    let moved_later = Entry::factory()
        .state(|entry, _| entry.publish_at(Some(time(FAR_AHEAD))))
        .create()
        .await?;
    let draft = Entry::factory().create().await?;

    app.job(PublishEntry {
        entry_id: moved_later.id,
    })
    .await
    .assert_succeeded();
    app.job(PublishEntry { entry_id: draft.id }).await.assert_succeeded();
    app.job(PublishEntry { entry_id: 999 }).await.assert_succeeded();

    assert!(!moved_later.fresh().await?.unwrap().published);
    assert!(!draft.fresh().await?.unwrap().published);

    Ok(())
}
