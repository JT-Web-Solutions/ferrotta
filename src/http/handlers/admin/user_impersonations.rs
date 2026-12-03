use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::admin::{dashboard, users};
use crate::models::User;
use crate::roles::Role;

/// Where the session keeps the id of the user who signed in as someone else.
pub const SESSION_KEY: &str = "impersonator";

/// Signs the user in as someone else, remembering who they are so they can switch back.
pub async fn store(
    auth: Auth<User>,
    session: Session,
    Authenticated(me): Authenticated<User>,
    Params(user): Params<i64>,
) -> laravel::Result<Redirect> {
    let user = User::find(user).await?.or_abort(404)?;

    // Switching back leads to the user who started, so nobody signs in as a third user from here.
    laravel::abort_unless(user.id != me.id && !session.has(SESSION_KEY), 403)?;
    laravel::abort_unless(Role::of(&me).await?.covers(&Role::of(&user).await?), 403)?;

    auth.login(&user).await?;
    session.put(SESSION_KEY, me.id);

    Ok(redirect!(dashboard::show))
}

/// Signs the user back in as themselves.
pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let impersonator: i64 = session.pull(SESSION_KEY).or_abort(404)?;

    // Someone who was deleted in the meantime has nobody to switch back to.
    let Some(me) = User::find(impersonator).await? else {
        auth.logout().await?;

        return Ok(redirect!(dashboard::show));
    };

    auth.login(&me).await?;

    if Role::of(&me).await?.allows("users") {
        return Ok(redirect!(users::index).with("status", "users.impersonation.ended"));
    }

    Ok(redirect!(dashboard::show).with("status", "users.impersonation.ended"))
}
