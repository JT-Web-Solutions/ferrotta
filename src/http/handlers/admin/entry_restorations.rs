use laravel::auth::Auth;
use laravel::prelude::*;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::{EntryRevision, User};
use crate::publishing;

/// Brings back what an entry held at an earlier point of its history, as changes that aren't
/// live yet.
pub async fn store(
    Params((collection, entry, revision)): Params<(String, i64, i64)>,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let (collection, mut entry) = versioned((collection, entry), &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(&request)).await?;
    let revision = EntryRevision::query()
        .filter(EntryRevision::entry_id.eq(entry.id))
        .filter(EntryRevision::id.eq(revision))
        .first()
        .await?
        .or_abort(404)?;

    // While an entry waits for approval, only those who may give it change the entry.
    if let Some((workflow, review)) = publishing::review_of(&collection, &entry).await? {
        laravel::abort_unless(workflow.approves(review.step, &worker.user, &worker.role), 403)?;
    }

    publishing::restore(&collection, &mut entry, &revision, &worker.user).await?;

    Ok(Redirect::back().with("status", "entries.restored"))
}
