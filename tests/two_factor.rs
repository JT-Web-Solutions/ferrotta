use app::models::{Activity, User};
use app::two_factor;
use laravel::testing::prelude::*;
use serde_json::json;

/// A user who has set up two-factor sign-in, with the secret their app holds.
async fn user_with_two_factor() -> laravel::Result<(User, String)> {
    let mut user = User::factory().create().await?;

    two_factor::begin(&mut user).await?;

    let secret = user.two_factor_secret.as_deref().cloned().unwrap();
    let code = two_factor::current_code(&user, &secret)?;

    assert!(two_factor::confirm(&mut user, &code).await?);

    // A code works once, so the tests behave as if the app had moved on to its next one.
    laravel::model::update!(user {
        two_factor_step: None::<i64>
    })
    .await?;

    Ok((user, secret))
}

#[laravel::test]
async fn a_user_sets_two_factor_sign_in_up_and_turns_it_off(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/two-factor")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Admin/TwoFactor")
        .equals("enabled", false)
        .equals("setup", json!(null));

    app.post("/admin/two-factor")
        .acting_as(&user)
        .await
        .assert_redirect_to("/admin/two-factor");

    let pending = user.fresh().await?.unwrap();
    let secret = pending.two_factor_secret.as_deref().cloned().unwrap();

    // Until a code proves the app has the secret, signing in stays as it was.
    assert!(!pending.has_two_factor());
    app.get("/admin/two-factor")
        .acting_as(&pending)
        .await
        .assert_inertia()
        .equals("enabled", false)
        .equals("setup.secret", secret.as_str());

    app.put("/admin/two-factor")
        .acting_as(&pending)
        .json(json!({ "code": "000 000" }))
        .await
        .assert_invalid(&["code"]);

    app.put("/admin/two-factor")
        .acting_as(&pending)
        .json(json!({ "code": two_factor::current_code(&pending, &secret)? }))
        .await
        .assert_redirect_to("/admin/two-factor");

    let protected = user.fresh().await?.unwrap();

    assert!(protected.has_two_factor());
    assert_eq!(two_factor::recovery_codes_of(&protected).len(), 8);

    // Starting over would drop the protection without the password, so it does nothing.
    app.post("/admin/two-factor").acting_as(&protected).await;
    assert!(user.fresh().await?.unwrap().has_two_factor());

    app.post("/admin/two-factor/recovery-codes")
        .acting_as(&protected)
        .await
        .assert_redirect_to("/admin/two-factor");
    assert_ne!(
        two_factor::recovery_codes_of(&user.fresh().await?.unwrap()),
        two_factor::recovery_codes_of(&protected)
    );

    app.delete("/admin/two-factor")
        .acting_as(&protected)
        .json(json!({ "current_password": "wrong" }))
        .await
        .assert_invalid(&["current_password"]);
    app.delete("/admin/two-factor")
        .acting_as(&protected)
        .json(json!({ "current_password": "password" }))
        .await
        .assert_redirect_to("/admin/two-factor");

    let open = user.fresh().await?.unwrap();

    assert!(!open.has_two_factor());
    assert!(open.two_factor_secret.is_none());

    Ok(())
}

#[laravel::test]
async fn signing_in_asks_for_a_code(app: Application) -> laravel::Result<()> {
    let (user, secret) = user_with_two_factor().await?;

    app.get("/admin/two-factor-challenge")
        .await
        .assert_redirect_to("/admin/login");

    let password = app
        .post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    password
        .assert_redirect_to("/admin/two-factor-challenge")
        .assert_guest();
    assert_eq!(Activity::query().count().await?, 0);

    app.get("/admin/two-factor-challenge")
        .with_cookies_from(&password)
        .await
        .assert_inertia()
        .component("Admin/TwoFactorChallenge");

    app.post("/admin/two-factor-challenge")
        .with_cookies_from(&password)
        .form([("code", "000000")])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    let code = two_factor::current_code(&user, &secret)?;

    app.post("/admin/two-factor-challenge")
        .with_cookies_from(&password)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&user);
    assert_eq!(Activity::query().count().await?, 1);

    // The same code doesn't sign anyone in a second time.
    let again = app
        .post("/admin/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    app.post("/admin/two-factor-challenge")
        .with_cookies_from(&again)
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"])
        .assert_guest();

    // Without the right password first, a code is worth nothing.
    app.post("/admin/two-factor-challenge")
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/admin/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_recovery_code_signs_in_once(app: Application) -> laravel::Result<()> {
    let (user, _) = user_with_two_factor().await?;
    let recovery_code = two_factor::recovery_codes_of(&user).remove(0);

    for accepted in [true, false] {
        let password = app
            .post("/admin/login")
            .form([("email", user.email.as_str()), ("password", "password")])
            .await;

        let response = app
            .post("/admin/two-factor-challenge")
            .with_cookies_from(&password)
            .form([("code", recovery_code.to_uppercase().as_str())])
            .await;

        if accepted {
            response.assert_redirect_to("/admin").assert_authenticated_as(&user);
        } else {
            response.assert_invalid(&["code"]).assert_guest();
        }
    }

    assert_eq!(two_factor::recovery_codes_of(&user.fresh().await?.unwrap()).len(), 7);

    Ok(())
}

#[laravel::test]
async fn whoever_manages_users_turns_it_off_for_someone_locked_out(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let editor = User::factory().editor().create().await?;
    let (locked_out, _) = user_with_two_factor().await?;
    let address = format!("/admin/users/{}/two-factor", locked_out.id);

    app.delete(&address).acting_as(&editor).await.assert_forbidden();
    assert!(locked_out.fresh().await?.unwrap().has_two_factor());

    app.get(format!("/admin/users/{}/edit", locked_out.id))
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("user.two_factor", true);

    app.delete(&address)
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/users/{}/edit", locked_out.id));

    assert!(!locked_out.fresh().await?.unwrap().has_two_factor());

    app.post("/admin/login")
        .form([("email", locked_out.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&locked_out);

    Ok(())
}
