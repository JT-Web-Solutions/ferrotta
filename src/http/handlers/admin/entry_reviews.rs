use laravel::auth::Auth;
use laravel::prelude::*;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::User;
use crate::publishing;

/// Takes back a request for approval, so the entry can be worked on again. Whoever asked may do
/// that, and so may those who could decide.
pub async fn destroy(
    Params(target): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let (collection, mut entry) = versioned(target, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(&request)).await?;
    let (workflow, review) = publishing::review_of(&collection, &entry).await?.or_abort(404)?;
    let decides = workflow.approves(review.step, &worker.user, &worker.role);

    laravel::abort_unless(decides || review.by == worker.user.id, 403)?;

    publishing::withdraw(&mut entry, &worker.user).await?;

    Ok(Redirect::back().with("status", "entries.review.withdrawn"))
}
