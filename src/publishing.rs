//! What happens to an entry of a collection that keeps versions: its changes are kept next to
//! what's live, every step is written into its history, and a workflow may ask for approvals
//! before it's published.

use laravel::mail;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::content::Collection;
use crate::jobs::PublishEntry;
use crate::locale;
use crate::mail::{ReviewDecided, ReviewRequested};
use crate::models::{Content, Entry, EntryRevision, Review, User};
use crate::roles::Role;
use crate::workflows::Workflow;

/// How many versions of an entry are kept. Older ones make room for new ones.
pub const KEPT: u64 = 50;

/// What saving an entry led to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    /// The changes are kept, and nothing went live.
    Draft,
    Published,
    /// The entry waits for approval.
    Submitted,
}

impl Saved {
    /// The message the admin shows afterward.
    pub fn status(self) -> &'static str {
        match self {
            Self::Draft => "entries.draft_saved",
            Self::Published => "entries.published_now",
            Self::Submitted => "entries.submitted",
        }
    }
}

/// Who does something to an entry, and the language they use the admin in.
pub struct Acting<'a> {
    pub user: &'a User,
    pub role: &'a Role,
    pub locale: &'static str,
}

/// The approval an entry waits for, with the workflow that asks for it. An entry whose
/// collection has no workflow anymore waits for nothing.
pub async fn review_of(collection: &Collection, entry: &Entry) -> laravel::Result<Option<(Workflow, Review)>> {
    let Some(mut review) = entry.in_review() else {
        return Ok(None);
    };

    Ok(Workflow::of(collection).await?.map(|workflow| {
        // A workflow that lost steps in the meantime asks for its last one.
        review.step = review.step.min(workflow.steps.len() - 1);

        (workflow, review)
    }))
}

/// Saves what an editor wrote. With `publish`, the entry goes live, or waits for approval when
/// the collection's workflow asks the editor for one. While an entry waits, saving only changes
/// what the approvers see.
pub async fn save(
    collection: &Collection,
    entry: &mut Entry,
    content: Content,
    publish: bool,
    at: Option<Timestamp>,
    acting: &Acting<'_>,
) -> laravel::Result<Saved> {
    let waiting = review_of(collection, entry).await?.is_some();

    keep(entry, &content, waiting).await?;

    if waiting || !publish {
        record(entry, acting.user, "saved", None).await?;

        return Ok(Saved::Draft);
    }

    let workflow = Workflow::of(collection).await?;
    let step = workflow
        .as_ref()
        .and_then(|workflow| workflow.next_step(0, acting.user, acting.role));

    match (workflow, step) {
        (Some(workflow), Some(step)) => {
            let review = Review {
                step,
                by: acting.user.id,
                by_name: acting.user.name.clone(),
                at: laravel::now().into(),
                publish_at: at,
            };

            entry.update().review(Some(json!(review))).await?;
            record(entry, acting.user, "submitted", None).await?;
            ask(collection, entry, &workflow, step, acting).await?;

            Ok(Saved::Submitted)
        }
        _ => {
            publish_now(entry, at).await?;
            record(entry, acting.user, "published", None).await?;

            Ok(Saved::Published)
        }
    }
}

/// Keeps what an entry is to hold: next to what's live for a published entry, or as the draft
/// itself. A draft that was scheduled is a plain draft again, unless it waits for approval.
pub async fn keep(entry: &mut Entry, content: &Content, waiting: bool) -> laravel::Result<()> {
    if entry.published {
        return entry.update().working(Some(json!(content))).await;
    }

    let publish_at = entry.publish_at.filter(|_| waiting);

    entry
        .update()
        .title(&content.title)
        .slug(&content.slug)
        .template(content.template.clone())
        .data(content.data.clone())
        .publish_at(publish_at)
        .working(None::<Value>)
        .await
}

/// Makes an entry's changes live: now, or on a date that's still to come.
async fn publish_now(entry: &mut Entry, at: Option<Timestamp>) -> laravel::Result<()> {
    let content = entry.candidate();
    let now: Timestamp = laravel::now().into();
    let scheduled = at.is_some_and(|at| at > now);
    // Publishing without a date keeps the date an entry went live at, or starts now.
    let publish_at = at.or(entry.publish_at.filter(|_| entry.published)).unwrap_or(now);

    entry
        .update()
        .title(&content.title)
        .slug(&content.slug)
        .template(content.template)
        .data(content.data)
        .published(!scheduled)
        .publish_at(Some(publish_at))
        .working(None::<Value>)
        .review(None::<Value>)
        .await?;

    if scheduled {
        PublishEntry { entry_id: entry.id }.dispatch().delay(publish_at).await?;
    }

    Ok(())
}

/// Takes a published entry off the site. What it held last, changes included, stays as a draft.
pub async fn unpublish(entry: &mut Entry, user: &User) -> laravel::Result<()> {
    let content = entry.candidate();

    entry
        .update()
        .title(&content.title)
        .slug(&content.slug)
        .template(content.template)
        .data(content.data)
        .published(false)
        .publish_at(None::<Timestamp>)
        .working(None::<Value>)
        .review(None::<Value>)
        .await?;

    record(entry, user, "unpublished", None).await
}

/// Throws away the changes of a published entry that aren't live, along with any wait for approval.
pub async fn discard(entry: &mut Entry, user: &User) -> laravel::Result<()> {
    entry.update().working(None::<Value>).review(None::<Value>).await?;

    record(entry, user, "discarded", None).await
}

/// Brings back what an entry held at an earlier point, as changes that aren't live yet.
pub async fn restore(
    collection: &Collection,
    entry: &mut Entry,
    revision: &EntryRevision,
    user: &User,
) -> laravel::Result<()> {
    let waiting = review_of(collection, entry).await?.is_some();
    let content = Content {
        title: revision.title.clone(),
        // The slug may belong to another entry by now, so the entry keeps the one it has.
        slug: entry.candidate().slug,
        template: revision.template.clone(),
        data: revision.data.clone(),
    };

    keep(entry, &content, waiting).await?;
    record(entry, user, "restored", None).await
}

/// Gives a step's approval. The entry moves on to the next step the approver can't give
/// themselves, or goes live after the last one.
pub async fn approve(
    collection: &Collection,
    entry: &mut Entry,
    workflow: &Workflow,
    review: Review,
    note: Option<&str>,
    acting: &Acting<'_>,
) -> laravel::Result<()> {
    match workflow.next_step(review.step + 1, acting.user, acting.role) {
        Some(step) => {
            entry.update().review(Some(json!(Review { step, ..review }))).await?;
            record(entry, acting.user, "approved", note).await?;
            ask(collection, entry, workflow, step, acting).await
        }
        None => {
            publish_now(entry, review.publish_at).await?;
            record(entry, acting.user, "published", note).await?;
            tell(collection, entry, &review, true, note, acting).await
        }
    }
}

/// Sends an entry back to whoever asked for the approval, with the reason.
pub async fn reject(
    collection: &Collection,
    entry: &mut Entry,
    review: &Review,
    note: &str,
    acting: &Acting<'_>,
) -> laravel::Result<()> {
    entry.update().review(None::<Value>).await?;
    record(entry, acting.user, "rejected", Some(note)).await?;
    tell(collection, entry, review, false, Some(note), acting).await
}

/// Takes back a request for approval, so the entry can be worked on again.
pub async fn withdraw(entry: &mut Entry, user: &User) -> laravel::Result<()> {
    entry.update().review(None::<Value>).await?;
    record(entry, user, "withdrawn", None).await
}

/// Writes what an entry is to hold right now into its history, and drops versions beyond [`KEPT`].
pub async fn record(entry: &Entry, user: &User, event: &str, note: Option<&str>) -> laravel::Result<()> {
    let content = entry.candidate();

    EntryRevision::create()
        .entry_id(entry.id)
        .user_id(Some(user.id))
        .user_name(&user.name)
        .event(event)
        .note(note.map(str::to_owned))
        .title(&content.title)
        .slug(&content.slug)
        .template(content.template)
        .data(content.data)
        .await?;

    let outdated: Vec<i64> = EntryRevision::query()
        .filter(EntryRevision::entry_id.eq(entry.id))
        .order_by(EntryRevision::id.desc())
        .offset(KEPT)
        .limit(KEPT)
        .get()
        .await?
        .into_iter()
        .map(|revision| revision.id)
        .collect();

    if !outdated.is_empty() {
        EntryRevision::query()
            .filter(EntryRevision::id.is_in(outdated))
            .delete()
            .await?;
    }

    Ok(())
}

/// An entry's history, newest first.
pub async fn history(entry: &Entry) -> laravel::Result<Vec<EntryRevision>> {
    EntryRevision::query()
        .filter(EntryRevision::entry_id.eq(entry.id))
        .order_by(EntryRevision::id.desc())
        .limit(KEPT)
        .get()
        .await
}

/// Forgets the history of entries that are gone.
pub async fn forget(entries: Vec<i64>) -> laravel::Result<()> {
    EntryRevision::query()
        .filter(EntryRevision::entry_id.is_in(entries))
        .delete()
        .await?;

    Ok(())
}

/// The entries that wait for an approval this person may give, oldest request first.
pub async fn waiting_for(user: &User, role: &Role) -> laravel::Result<Vec<(Collection, Entry, Workflow, Review)>> {
    let mut waiting = Vec::new();

    for collection in Collection::all().await? {
        if !role.edits_entries_of(&collection.handle) || Workflow::of(&collection).await?.is_none() {
            continue;
        }

        let entries = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::review.is_not_null())
            .get()
            .await?;

        for entry in entries {
            if !role.works_on(&entry.site) {
                continue;
            }

            if let Some((workflow, review)) = review_of(&collection, &entry).await?
                && workflow.approves(review.step, user, role)
            {
                waiting.push((collection.clone(), entry, workflow, review));
            }
        }
    }

    waiting.sort_by_key(|(_, _, _, review)| review.at);

    Ok(waiting)
}

/// Where an entry is edited in the admin, as a whole address for emails.
fn address_of(collection: &Collection, entry: &Entry) -> String {
    format!(
        "{}/admin/collections/{}/entries/{}/edit",
        laravel::config().app.url.trim_end_matches('/'),
        collection.handle,
        entry.id
    )
}

/// Emails the people who may give a step's approval that an entry waits for them.
async fn ask(
    collection: &Collection,
    entry: &Entry,
    workflow: &Workflow,
    step: usize,
    acting: &Acting<'_>,
) -> laravel::Result<()> {
    let title = entry.candidate().title;

    for approver in workflow.approvers_of(step).await? {
        if approver.id == acting.user.id {
            continue;
        }

        let email = ReviewRequested {
            subject: locale::translate(acting.locale, "mail.review.requested.subject").replace(":title", &title),
            locale: acting.locale,
            title: title.clone(),
            collection: collection.title.in_locale(acting.locale),
            step: workflow.steps[step].title.in_locale(acting.locale),
            by: acting.user.name.clone(),
            url: address_of(collection, entry),
        };

        // An approver who can't be reached still finds the entry on the dashboard.
        if let Err(error) = mail::to(&approver).queue(email).await {
            tracing::warn!(%error, "An approver couldn't be told about an entry that waits");
        }
    }

    Ok(())
}

/// Emails whoever asked for an approval what became of it.
async fn tell(
    collection: &Collection,
    entry: &Entry,
    review: &Review,
    approved: bool,
    note: Option<&str>,
    acting: &Acting<'_>,
) -> laravel::Result<()> {
    let Some(author) = User::find(review.by)
        .await?
        .filter(|author| author.id != acting.user.id)
    else {
        return Ok(());
    };

    let title = entry.candidate().title;
    let subject = if approved {
        "mail.review.approved.subject"
    } else {
        "mail.review.rejected.subject"
    };

    let email = ReviewDecided {
        subject: locale::translate(acting.locale, subject).replace(":title", &title),
        locale: acting.locale,
        title,
        approved,
        by: acting.user.name.clone(),
        note: note.map(str::to_owned),
        url: address_of(collection, entry),
    };

    if let Err(error) = mail::to(&author).queue(email).await {
        tracing::warn!(%error, "An author couldn't be told what became of their entry");
    }

    Ok(())
}
