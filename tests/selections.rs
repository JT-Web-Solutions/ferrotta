use app::models::{Asset, AssetFolder, Entry, User};
use laravel::testing::prelude::*;
use serde_json::json;

const ENTRIES: &str = "/admin/collections/articles/entries";
const SELECTED: &str = "/admin/collections/articles/selected-entries";

async fn article(title: &'static str, slug: &'static str, data: serde_json::Value) -> laravel::Result<Entry> {
    Entry::factory()
        .state(move |entry, _| entry.collection("articles").title(title).slug(slug).data(data.clone()))
        .create()
        .await
}

#[laravel::test]
async fn several_entries_are_published_unpublished_and_deleted_at_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = article("First", "first", json!({})).await?;
    let second = article("Second", "second", json!({})).await?;
    let third = article("Third", "third", json!({})).await?;
    let page = Entry::factory().create().await?;

    app.put(SELECTED)
        .acting_as(&user)
        .json(json!({ "ids": [first.id, second.id, page.id], "published": true }))
        .await
        .assert_redirect()
        .assert_session_has("status", "entries.selection.published");

    assert!(Entry::find(first.id).await?.unwrap().published);
    assert!(Entry::find(second.id).await?.unwrap().publish_at.is_some());
    assert!(!Entry::find(third.id).await?.unwrap().published);
    // An entry of another collection isn't touched, whatever the request names.
    assert!(!Entry::find(page.id).await?.unwrap().published);

    app.put(SELECTED)
        .acting_as(&user)
        .json(json!({ "ids": [first.id], "published": false }))
        .await
        .assert_session_has("status", "entries.selection.unpublished");

    assert!(!Entry::find(first.id).await?.unwrap().published);

    app.delete(SELECTED)
        .acting_as(&user)
        .json(json!({ "ids": [first.id, third.id, page.id] }))
        .await
        .assert_session_has("status", "entries.selection.deleted");

    assert!(Entry::find(first.id).await?.is_none());
    assert!(Entry::find(third.id).await?.is_none());
    assert!(Entry::find(second.id).await?.is_some());
    assert!(Entry::find(page.id).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn the_list_is_narrowed_down_by_a_fields_value_and_a_date(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    article("Summer", "summer", json!({ "subtitle": "Warm days ahead" })).await?;
    article(
        "Winter",
        "winter",
        json!({ "subtitle": "Cold days ahead", "featured": true }),
    )
    .await?;

    app.get(format!("{ENTRIES}?field=subtitle&value=warm"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.field", "subtitle")
        .equals("entries.total", 1)
        .equals("entries.data.0.title", "Summer");

    // A switch nobody touched is off.
    app.get(format!("{ENTRIES}?field=featured&value=false"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 1)
        .equals("entries.data.0.title", "Summer");

    // A field the list can't be narrowed down by is no filter at all.
    app.get(format!("{ENTRIES}?field=nothing&value=warm"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 2);

    app.get(format!("{ENTRIES}?date=created_at&from=2100-01-01T00:00:00Z"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("filter.date", "created_at")
        .equals("entries.total", 0);

    app.get(format!("{ENTRIES}?date=created_at&to=2100-01-01T00:00:00Z"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("entries.total", 2);

    Ok(())
}

#[laravel::test]
async fn several_files_are_moved_and_deleted_at_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = Asset::factory().create().await?;
    let second = Asset::factory().create().await?;

    AssetFolder::create().container("main").path("team").await?;

    app.put("/admin/selected-assets")
        .acting_as(&user)
        .json(json!({ "ids": [first.id, second.id], "folder": "nowhere" }))
        .await
        .assert_invalid(&["folder"]);

    app.put("/admin/selected-assets")
        .acting_as(&user)
        .json(json!({ "ids": [first.id, second.id], "folder": "team" }))
        .await
        .assert_session_has("status", "assets.selection.moved");

    assert_eq!(Asset::find(first.id).await?.unwrap().folder, "team");

    app.delete("/admin/selected-assets")
        .acting_as(&user)
        .json(json!({ "ids": [first.id] }))
        .await
        .assert_session_has("status", "assets.selection.deleted");

    assert!(Asset::find(first.id).await?.is_none());
    assert!(Asset::find(second.id).await?.is_some());

    Ok(())
}
