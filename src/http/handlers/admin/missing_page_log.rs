use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::{MissingPage, User};
use crate::websites::Workspace;

/// Forgets every address visitors asked for in vain on the website being worked on.
pub async fn destroy(auth: Auth<User>, session: Session) -> laravel::Result<Redirect> {
    let site = Workspace::with(&auth, &session).await?.current()?.handle.clone();

    MissingPage::query()
        .filter(MissingPage::site.eq(&site))
        .delete()
        .await?;

    Ok(Redirect::back().with("status", "redirects.missing.cleared"))
}
