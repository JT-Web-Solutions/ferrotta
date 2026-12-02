use app::models::{Entry, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_image_can_be_uploaded(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    let response = app
        .post("/admin/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::fake_image("photo.png", 64, 48))
        .await;

    response.assert_ok();

    let path = response.json()["path"].as_str().unwrap().to_owned();

    assert!(path.starts_with("uploads/") && path.ends_with(".png"), "{path}");
    disk.assert_exists(&path).await;

    Ok(())
}

#[laravel::test]
async fn only_images_from_signed_in_users_are_accepted(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let user = User::factory().create().await?;

    app.post("/admin/uploads")
        .attach("image", Attachment::fake_image("photo.png", 64, 48))
        .await
        .assert_redirect_to("/admin/login");

    app.post("/admin/uploads")
        .acting_as(&user)
        .header("accept", "application/json")
        .attach("image", Attachment::from_data("<script>alert(1)</script>", "photo.png"))
        .await
        .assert_unprocessable()
        .assert_json_path("errors.image.0", "validation.image");

    Ok(())
}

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
