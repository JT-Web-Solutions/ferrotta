use app::models::{Entry, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn entries_can_be_looked_up_for_linking(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for (collection, title) in [
        ("articles", "Summer sale"),
        ("articles", "Winter sale"),
        ("pages", "Sale terms"),
    ] {
        Entry::factory()
            .state(move |entry, _| entry.collection(collection).title(title))
            .create()
            .await?;
    }

    let summer = Entry::query().order_by(Entry::id).first().await?.unwrap();

    app.get("/admin/collections/articles/entry-options?search=sale")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.title", "Summer sale")
        .assert_json_path("1.title", "Winter sale");

    app.get(format!(
        "/admin/collections/articles/entry-options?ids={},999",
        summer.id
    ))
    .acting_as(&user)
    .await
    .assert_json_count(1)
    .assert_json_path("0.id", summer.id);

    app.get("/admin/collections/missing/entry-options")
        .acting_as(&user)
        .await
        .assert_not_found();

    Ok(())
}
