use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::User;
use crate::publishing;

#[laravel::input]
#[validate(authenticated)]
pub struct Approval {
    /// A few words for the entry's history and for whoever asked.
    note: Option<String>,
}

/// Gives the approval an entry waits for. After the last one, the entry is published.
pub async fn store(
    Params(target): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<Approval>,
) -> laravel::Result<Redirect> {
    let (collection, mut entry) = versioned(target, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(form.request())).await?;
    let (workflow, review) = publishing::review_of(&collection, &entry).await?.or_abort(404)?;

    laravel::abort_unless(workflow.approves(review.step, &worker.user, &worker.role), 403)?;

    let note = form.note.as_deref().map(str::trim).filter(|note| !note.is_empty());

    publishing::approve(&collection, &mut entry, &workflow, review, note, &worker.acting()).await?;

    let status = if entry.review.is_some() {
        "entries.review.approved"
    } else {
        "entries.review.published"
    };

    Ok(Redirect::back().with("status", status))
}
