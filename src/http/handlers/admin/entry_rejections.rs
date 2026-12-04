use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use laravel::validation::ValidRequest;

use super::entries::{Worker, versioned};
use crate::locale;
use crate::models::User;
use crate::publishing;

#[laravel::input]
#[validate(authenticated)]
pub struct Rejection {
    /// What has to change before the entry can be published.
    note: Option<String>,
}

/// Sends an entry back to whoever asked for its approval, with the reason.
pub async fn store(
    Params(target): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<Rejection>,
) -> laravel::Result<Redirect> {
    let (collection, mut entry) = versioned(target, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(form.request())).await?;
    let (workflow, review) = publishing::review_of(&collection, &entry).await?.or_abort(404)?;

    laravel::abort_unless(workflow.approves(review.step, &worker.user, &worker.role), 403)?;

    let Some(note) = form.note.as_deref().map(str::trim).filter(|note| !note.is_empty()) else {
        let mut errors = InvalidInput::new();
        errors.add("note", "validation.required");

        return Err(errors.into());
    };

    publishing::reject(&collection, &mut entry, &review, note, &worker.acting()).await?;

    Ok(Redirect::back().with("status", "entries.review.rejected"))
}
