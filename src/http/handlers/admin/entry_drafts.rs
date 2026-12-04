use laravel::auth::Auth;
use laravel::prelude::*;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::User;
use crate::publishing;

/// Throws away the changes of a published entry that aren't live yet.
pub async fn destroy(
    Params(target): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let (collection, mut entry) = versioned(target, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(&request)).await?;

    laravel::abort_unless(entry.working.is_some(), 404)?;

    // Changes that wait for approval are only thrown away by those who could also turn them down.
    if let Some((workflow, review)) = publishing::review_of(&collection, &entry).await? {
        let decides = workflow.approves(review.step, &worker.user, &worker.role);

        laravel::abort_unless(decides || review.by == worker.user.id, 403)?;
    }

    publishing::discard(&mut entry, &worker.user).await?;

    Ok(Redirect::back().with("status", "entries.draft_discarded"))
}
