use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;

use super::entries::{self, Worker, find_collection};
use crate::content::Collection;
use crate::locale;
use crate::models::{Entry, User};
use crate::publishing::{self, Saved};
use crate::websites::Workspace;

/// How many entries one request may change. A page of the list holds far fewer.
const AT_ONCE: usize = 200;

#[laravel::input]
#[validate(authenticated)]
pub struct SelectedEntries {
    ids: Option<Vec<i64>>,
    /// While updating: whether the entries are to be on the site.
    published: Option<bool>,
}

/// The chosen entries of the collection on the website being worked on.
async fn chosen(
    collection: &Collection,
    form: &SelectedEntries,
    auth: &Auth<User>,
    session: &Session,
) -> laravel::Result<Vec<Entry>> {
    let ids: Vec<i64> = form.ids.iter().flatten().copied().take(AT_ONCE).collect();
    let workspace = Workspace::with(auth, session).await?;

    Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&workspace.current()?.handle))
        .filter(Entry::id.is_in(ids))
        .order_by(Entry::id)
        .get()
        .await
}

/// Publishes the chosen entries, or takes them off the site.
pub async fn update(
    Params(collection): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<SelectedEntries>,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let entries = chosen(&collection, &form, &auth, &session).await?;
    let worker = Worker::of(&auth, locale::resolve(form.request())).await?;
    let publish = form.published.unwrap_or(false);
    // Whether an entry was left as it is, or waits for approval instead of being live.
    let mut partly = false;

    for mut entry in entries {
        if !collection.revisions {
            let now: Timestamp = laravel::now().into();

            if publish && !entry.published {
                entry.update().published(true).publish_at(Some(now)).await?;
            } else if !publish && (entry.published || entry.is_scheduled()) {
                entry.update().published(false).publish_at(None::<Timestamp>).await?;
            }

            continue;
        }

        // While an entry waits for approval, only those who may give it decide about it.
        if let Some((workflow, review)) = publishing::review_of(&collection, &entry).await?
            && (publish || !workflow.approves(review.step, &worker.user, &worker.role))
        {
            partly = true;

            continue;
        }

        if publish && (!entry.published || entry.working.is_some()) {
            let content = entry.candidate();
            let saved = publishing::save(&collection, &mut entry, content, true, None, &worker.acting()).await?;

            partly |= saved != Saved::Published;
        } else if !publish && (entry.published || entry.is_scheduled()) {
            publishing::unpublish(&mut entry, &worker.user).await?;
        }
    }

    let status = match (publish, partly) {
        (true, false) => "entries.selection.published",
        (true, true) => "entries.selection.partly_published",
        (false, false) => "entries.selection.unpublished",
        (false, true) => "entries.selection.partly_unpublished",
    };

    Ok(Redirect::back().with("status", status))
}

/// Deletes the chosen entries.
pub async fn destroy(
    Params(collection): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<SelectedEntries>,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;

    for entry in chosen(&collection, &form, &auth, &session).await? {
        entries::remove(entry).await?;
    }

    Ok(Redirect::back().with("status", "entries.selection.deleted"))
}
