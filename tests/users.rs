use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_user_create_command_creates_a_user_who_can_log_in(app: Application) -> laravel::Result<()> {
    app.command("user:create")
        .expects_question("What is the user's name?", "Taylor")
        .expects_question("What is their email address?", "Taylor@Example.com")
        .expects_password("Choose a password", "secret-password")
        .await
        .assert_successful();

    let user = User::query().first().await?.expect("the user exists");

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
