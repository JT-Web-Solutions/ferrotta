use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::activity::{self, Actor, Subject};
use crate::http::handlers::admin::two_factor_challenge::{self, Pending};
use crate::http::handlers::admin::{dashboard, first_user};
use crate::locale;
use crate::models::User;

// Messages are translation keys from `resources/lang`, which the frontend resolves.
#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required.message("validation.required"), email.message("validation.email"))]
    email: String,
    #[validate(required.message("validation.required"))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> laravel::Result<Response> {
    // Nobody can sign in to an installation without users, so it asks for its first one instead.
    if first_user::is_needed().await? {
        return Ok(redirect!(first_user::create).into_response());
    }

    Ok(inertia::render("Admin/Login", props! {}).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, login: Valid<Login>) -> laravel::Result<Redirect> {
    let user = match auth.validate(&login.email, &login.password).await {
        Ok(Some(user)) => user,
        Ok(None) => invalid!(email => "auth.failed"),
        // The framework limits the attempts, but its message isn't one of our translation keys.
        Err(error) if error.status() == 429 => invalid!(email => "auth.throttle"),
        Err(error) => return Err(error),
    };

    if user.has_two_factor() {
        session.put(
            two_factor_challenge::SESSION_KEY,
            Pending {
                user: user.id,
                remember: login.remember,
            },
        );

        return Ok(redirect!(two_factor_challenge::create));
    }

    sign_in(&auth, &user, login.remember).await
}

/// Signs a user in who proved who they are, and sends them where they were headed.
pub async fn sign_in(auth: &Auth<User>, user: &User, remember: bool) -> laravel::Result<Redirect> {
    auth.login(user).remember(remember).await?;
    activity::record_for(&Actor::new(user, None), "signed_in", Subject::new("user", &user.name)).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, session: Session, inertia: Inertia) -> laravel::Result<Redirect> {
    let chosen_locale = session.get::<String>(locale::SESSION_KEY);

    auth.logout().await?;

    // Logging out clears the session, which would reset the language on the login page.
    if let Some(chosen_locale) = chosen_locale {
        session.put(locale::SESSION_KEY, chosen_locale);
    }

    inertia.clear_history();

    Ok(redirect!(create))
}
