use laravel::auth::Auth;
use laravel::prelude::*;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::User;
use crate::publishing;

/// Takes a published entry off the site. What it held last stays as a draft.
pub async fn destroy(
    Params(target): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let (_, mut entry) = versioned(target, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(&request)).await?;

    laravel::abort_unless(entry.published || entry.is_scheduled(), 404)?;

    publishing::unpublish(&mut entry, &worker.user).await?;

    Ok(Redirect::back().with("status", "entries.unpublished"))
}
