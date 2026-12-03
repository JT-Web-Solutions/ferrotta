use app::mail::Invitation;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn the_user_create_command_creates_a_user_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("What is the user's name?", "Taylor")
        .expects_question("What is their email address?", "Taylor@Example.com")
        .expects_password("Choose a password", "secret-password")
        .await
        .assert_successful();

    let user = User::query().first().await?.expect("the user exists");

    assert_eq!(user.role, "admin");

    app.post("/admin/login")
        .form([("email", "taylor@example.com"), ("password", "secret-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_user_create_command_rejects_an_email_address_already_in_use(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command("user:create")
        .expects_question("What is the user's name?", "Taylor")
        .expects_question("What is their email address?", user.email.to_uppercase())
        .await
        .assert_failed()
        .assert_error_output_contains("already exists");

    assert_eq!(User::query().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_user_password_command_sets_a_new_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command("user:password")
        .expects_question("What is the user's email address?", user.email.as_str())
        .expects_password("Choose a new password", "brand-new-password")
        .await
        .assert_successful();

    app.post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "brand-new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn the_user_password_command_reports_an_unknown_email_address(app: Application) {
    app.command("user:password")
        .expects_question("What is the user's email address?", "nobody@example.com")
        .await
        .assert_failed()
        .assert_error_output_contains("No user has the email address");
}

#[laravel::test]
async fn an_administrator_invites_a_user_who_chooses_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().create().await?;

    app.get("/admin/users").await.assert_redirect_to("/admin/login");

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({ "name": "Ada Lovelace", "email": "Ada@Example.com", "role": "editor" }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.invited");

    let ada = User::query()
        .filter(User::email.eq("ada@example.com"))
        .first()
        .await?
        .expect("the user exists");

    assert_eq!(ada.role, "editor");

    app.get("/admin/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Users/Index")
        .equals("users.0.name", "Ada Lovelace")
        .equals("users.0.role", "editor")
        .missing("users.0.password");

    let invitations = mail.queued::<Invitation>();

    assert!(invitations[0].has_to("ada@example.com"));

    // The link leads to the page where a password is chosen: `/admin/reset-password/{token}?email=...`.
    let url = &invitations[0].mailable().url;
    let token = url.split('?').next().unwrap().rsplit('/').next().unwrap();

    app.post("/admin/reset-password")
        .form([
            ("token", token),
            ("email", "ada@example.com"),
            ("password", "a-password-of-her-own"),
            ("password_confirmation", "a-password-of-her-own"),
        ])
        .await
        .assert_redirect_to("/admin/login");

    app.post("/admin/login")
        .form([("email", "ada@example.com"), ("password", "a-password-of-her-own")])
        .await
        .assert_authenticated_as(&ada);

    Ok(())
}

#[laravel::test]
async fn a_user_needs_a_name_a_role_and_an_email_address_of_their_own(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().create().await?;

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({ "name": " ", "email": admin.email.to_uppercase() }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[
            ("name", "validation.required"),
            ("email", "validation.email_taken"),
            ("role", "validation.required"),
        ]);

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({ "name": "Ada", "email": "not an address", "role": "editor" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("email", "validation.email")]);

    app.post("/admin/users")
        .acting_as(&admin)
        .json(json!({ "name": "Ada", "email": "ada@example.com", "role": "owner" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("role", "validation.option")]);

    assert_eq!(User::query().count().await?, 1);
    assert!(mail.queued::<Invitation>().is_empty());

    Ok(())
}

#[laravel::test]
async fn an_administrator_changes_and_deletes_other_users_but_keeps_their_own_role(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;

    app.put(format!("/admin/users/{}", editor.id))
        .acting_as(&admin)
        .json(json!({ "name": "Grace Hopper", "email": "grace@example.com", "role": "admin" }))
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.updated");

    let grace = User::find(editor.id).await?.unwrap();

    assert_eq!(grace.name, "Grace Hopper");
    assert_eq!(grace.email, "grace@example.com");
    assert_eq!(grace.role, "admin");

    app.put(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .json(json!({ "name": admin.name, "email": admin.email, "role": "editor" }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("role", "users.own_role")]);

    app.delete(format!("/admin/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/admin/users/{}", grace.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/users")
        .assert_session_has("status", "users.deleted");

    assert_eq!(User::query().count().await?, 1);
    assert_eq!(User::find(admin.id).await?.unwrap().role, "admin");

    Ok(())
}

#[laravel::test]
async fn an_editor_works_on_content_but_not_on_what_shapes_the_site(app: Application) -> laravel::Result<()> {
    let editor = User::factory().editor().create().await?;

    for path in [
        "/admin/users",
        "/admin/users/create",
        "/admin/settings",
        "/admin/settings/cache",
        "/admin/collections/create",
        "/admin/collections/pages/edit",
        "/admin/globals/create",
        "/admin/navigation/create",
        "/admin/asset-containers/create",
    ] {
        let response = app.get(path).acting_as(&editor).await;

        assert_eq!(response.status(), 403, "{path}");
    }

    app.post("/admin/users")
        .acting_as(&editor)
        .json(json!({ "name": "Ada", "email": "ada@example.com", "role": "admin" }))
        .await
        .assert_forbidden();
    app.delete("/admin/collections/pages")
        .acting_as(&editor)
        .await
        .assert_forbidden();

    assert_eq!(User::query().count().await?, 1);

    for path in [
        "/admin",
        "/admin/collections",
        "/admin/collections/pages/entries",
        "/admin/collections/pages/entries/create",
        "/admin/navigation",
        "/admin/globals",
        "/admin/assets",
        "/admin/password",
    ] {
        let response = app.get(path).acting_as(&editor).await;

        assert_eq!(response.status(), 200, "{path}");
    }

    app.get("/admin")
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("auth.user.role", "editor")
        .equals(
            "auth.permissions",
            json!(["entries", "navigation.edit", "globals.edit", "assets.edit"]),
        );

    Ok(())
}
