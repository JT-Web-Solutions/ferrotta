use app::models::User;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn an_installation_without_users_asks_for_its_first_one(app: Application) -> laravel::Result<()> {
    app.get("/admin/login").await.assert_redirect_to("/admin/setup");
    app.get("/admin/setup").await.assert_inertia().component("Admin/Setup");

    app.post("/admin/setup")
        .json(json!({
            "name": " Ada Lovelace ",
            "email": "Ada@Example.com",
            "password": "correct horse battery",
            "password_confirmation": "correct horse battery",
        }))
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated();

    let user = User::query().first().await?.expect("the first user");

    assert_eq!(user.name, "Ada Lovelace");
    assert_eq!(user.email, "ada@example.com");
    assert_eq!(user.role, app::roles::ADMIN);

    Ok(())
}

#[laravel::test]
async fn the_first_user_needs_a_name_an_address_and_a_confirmed_password(app: Application) -> laravel::Result<()> {
    app.post("/admin/setup")
        .json(json!({ "email": "nobody", "password": "correct horse battery", "password_confirmation": "other" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid(&["name", "email", "password"]);

    assert!(!User::query().exists().await?);

    Ok(())
}

#[laravel::test]
async fn an_installation_with_users_takes_no_first_user(app: Application) -> laravel::Result<()> {
    User::factory().create().await?;

    app.get("/admin/login").await.assert_inertia().component("Admin/Login");
    app.get("/admin/setup").await.assert_not_found();
    app.post("/admin/setup")
        .json(json!({
            "name": "Mallory",
            "email": "mallory@example.com",
            "password": "correct horse battery",
            "password_confirmation": "correct horse battery",
        }))
        .await
        .assert_not_found();

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}
