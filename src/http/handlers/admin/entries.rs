use std::collections::HashMap;

use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use laravel::validation::ValidRequest;
use serde::Serialize;
use serde_json::{Map, Value, json};

use crate::content::{Collection, FieldType};
use crate::jobs::PublishEntry;
use crate::locale;
use crate::models::{Content, Entry, User};
use crate::publishing::{self, Acting};
use crate::roles::Role;
use crate::settings::Settings;
use crate::site;
use crate::tree;
use crate::websites::{self, Website, Workspace};
use crate::workflows::Workflow;
use crate::{admin_search, api, search};

const PER_PAGE: u64 = 25;

/// How many entries of the default website the list offers to make for another website at once.
const OFFERED: u64 = 100;

/// Every field is optional here so that one submission reports all of its problems at once,
/// together with those of the collection's own fields.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveEntry {
    title: Option<String>,
    /// Left empty, the slug is made from the title.
    slug: Option<String>,
    /// In a collection that keeps versions, this asks to publish what's saved; without it, the
    /// changes are kept as a draft and what's live stays as it is.
    published: Option<bool>,
    /// The publication date. One in the future schedules the entry instead of publishing it now.
    publish_at: Option<Timestamp>,
    /// The template of the entry's page. Left empty, the collection's template is used.
    template: Option<String>,
    data: Option<HashMap<String, Value>>,
    /// Only read while creating, in a collection that's a tree: the page the new entry is below.
    parent: Option<i64>,
}

#[laravel::query]
pub struct NewEntry {
    /// The page a new entry is to be below, in a collection that's a tree.
    parent: Option<i64>,
}

/// The page a new entry may be below: one of the same collection and website that takes pages.
async fn parent_of_new(collection: &Collection, site: &str, wanted: Option<i64>) -> laravel::Result<Option<Entry>> {
    let Some(wanted) = wanted.filter(|_| collection.tree) else {
        return Ok(None);
    };

    Ok(Entry::query()
        .filter(Entry::id.eq(wanted))
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(site))
        .first()
        .await?
        .filter(|parent| tree::takes_children(collection, parent)))
}

impl SaveEntry {
    /// What a row of an imported file holds, as if it had been typed into the form.
    pub(super) fn imported(title: String, slug: Option<String>, published: bool, data: HashMap<String, Value>) -> Self {
        Self {
            title: Some(title),
            slug,
            published: Some(published),
            publish_at: None,
            template: None,
            data: Some(data),
            parent: None,
        }
    }
}

/// An entry's values once they passed the collection's rules.
pub(super) struct Checked {
    title: String,
    pub(super) slug: String,
    data: Value,
    published: bool,
    publish_at: Option<Timestamp>,
    template: Option<String>,
}

impl Checked {
    pub(super) fn content(&self) -> Content {
        Content {
            title: self.title.clone(),
            slug: self.slug.clone(),
            template: self.template.clone(),
            data: self.data.clone(),
        }
    }

    /// Queues the entry's publication when it's scheduled for later.
    async fn schedule(&self, entry: &Entry) -> laravel::Result<()> {
        if let Some(at) = self.publish_at.filter(|_| !self.published) {
            PublishEntry { entry_id: entry.id }.dispatch().delay(at).await?;
        }

        Ok(())
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct EntryFilters {
    /// Text to look for in titles, slugs, and what the fields hold.
    search: Option<String>,
    /// Which entries to list: `published`, `draft`, `scheduled`, `changed`, or `review`.
    status: Option<String>,
    /// What the list is ordered by: `title`, `slug`, `updated_at`, or `created_at`. A `-` in
    /// front turns the order around. Without it, the entry changed last comes first.
    sort: Option<String>,
    /// A field of the collection, with what its value has to hold or be.
    field: Option<String>,
    value: Option<String>,
    /// The date the list is narrowed down by: `updated_at`, `created_at`, or `publish_at`, with
    /// the moments it lies between.
    date: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

/// What the list of entries can be ordered by.
const SORTS: [&str; 4] = ["title", "slug", "updated_at", "created_at"];
const NEWEST: &str = "-updated_at";

/// What the list of entries can be narrowed down to.
const STATUSES: [&str; 5] = ["published", "draft", "scheduled", "changed", "review"];

/// The dates the list of entries can be narrowed down by.
const DATES: [&str; 3] = ["updated_at", "created_at", "publish_at"];

/// How the list compares a field's value with what was asked for. Nothing for a kind of field
/// the list can't be narrowed down by, such as a picture or a group.
enum Comparison {
    /// The value holds the text, whatever its case.
    Holds,
    /// The value is what was asked for, or one of a field's several values is.
    Is,
}

impl Comparison {
    fn of(kind: FieldType) -> Option<Self> {
        match kind {
            FieldType::Text
            | FieldType::Textarea
            | FieldType::Email
            | FieldType::Phone
            | FieldType::Date
            | FieldType::Time
            | FieldType::Color => Some(Self::Holds),
            FieldType::Number
            | FieldType::Toggle
            | FieldType::Select
            | FieldType::Radio
            | FieldType::Checkboxes
            | FieldType::Rating => Some(Self::Is),
            _ => None,
        }
    }

    fn allows(&self, value: &Value, wanted: &str) -> bool {
        match (self, value) {
            // A switch nobody touched is off.
            (Self::Is, Value::Null) => wanted == "false",
            (_, Value::Null) => false,
            (Self::Is, Value::Array(values)) => values.iter().any(|value| self.allows(value, wanted)),
            (Self::Is, Value::String(text)) => text == wanted,
            (Self::Holds, Value::String(text)) => text.to_lowercase().contains(&wanted.to_lowercase()),
            (_, value) => value == wanted,
        }
    }
}

#[derive(Serialize)]
struct EntrySummary {
    id: i64,
    title: String,
    slug: String,
    published: bool,
    publish_at: Option<Timestamp>,
    /// Whether a published entry has changes that aren't live.
    changed: bool,
    /// Whether the entry waits for approval.
    in_review: bool,
    /// The part of the entry's fields that holds what was searched for.
    excerpt: Option<String>,
    updated_at: Timestamp,
    created_at: Timestamp,
}

/// Who is working on an entry: the user, their role, and the language they use the admin in.
pub(super) struct Worker {
    pub user: User,
    pub role: Role,
    pub locale: &'static str,
}

impl Worker {
    pub async fn of(auth: &Auth<User>, locale: &'static str) -> laravel::Result<Self> {
        let user = auth.user().await?.or_abort(403)?;
        let role = Role::of(&user).await?;

        Ok(Self { user, role, locale })
    }

    pub fn acting(&self) -> Acting<'_> {
        Acting {
            user: &self.user,
            role: &self.role,
            locale: self.locale,
        }
    }
}

/// An entry of a collection that keeps versions, for someone who works on the entry's website.
pub(super) async fn versioned(
    (collection, entry): (String, i64),
    auth: &Auth<User>,
    session: &Session,
) -> laravel::Result<(Collection, Entry)> {
    let collection = find_collection(&collection).await?;

    laravel::abort_unless(collection.revisions, 404)?;

    let entry = find_entry(&collection, entry).await?;

    Workspace::with(auth, session).await?.check(&entry.site)?;

    Ok((collection, entry))
}

pub async fn index(
    Params(collection): Params<String>,
    Query(filters): Query<EntryFilters>,
    request: Request,
) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;
    let search = filters
        .search
        .as_deref()
        .map(str::trim)
        .filter(|search| !search.is_empty());

    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let sort = filters
        .sort
        .as_deref()
        .filter(|sort| SORTS.contains(&sort.trim_start_matches('-')))
        .unwrap_or(NEWEST);

    let mut entries = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle));

    let status = filters.status.as_deref().filter(|status| STATUSES.contains(status));

    entries = match status {
        Some("published") => entries.filter(Entry::published.eq(true)),
        Some("draft") => entries.filter(Entry::published.eq(false) & Entry::publish_at.is_null()),
        Some("scheduled") => entries.filter(Entry::published.eq(false) & Entry::publish_at.is_not_null()),
        Some("changed") => entries.filter(Entry::working.is_not_null()),
        Some("review") => entries.filter(Entry::review.is_not_null()),
        _ => entries,
    };

    let narrowed = filters
        .field
        .as_deref()
        .and_then(|handle| collection.all_fields().find(|field| field.handle == handle))
        .and_then(|field| Some((field, Comparison::of(field.kind)?)))
        .zip(
            filters
                .value
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty()),
        );

    // The values live in one column as a whole, so they're compared here and not by the database.
    if let Some(((field, comparison), wanted)) = &narrowed {
        let all = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::site.eq(&website.handle))
            .get()
            .await?;
        let all = all.into_iter().map(Entry::with_candidate).collect();
        let holding: Vec<i64> = Entry::inherited(all)
            .await?
            .into_iter()
            .filter(|entry| comparison.allows(&entry.data[&field.handle], wanted))
            .map(|entry| entry.id)
            .collect();

        entries = entries.filter(Entry::id.is_in(holding));
    }

    let dated = filters.date.as_deref().filter(|date| DATES.contains(date));
    let moment = |text: &Option<String>| text.as_deref().and_then(|text| text.parse::<Timestamp>().ok());
    let (from, to) = (moment(&filters.from), moment(&filters.to));

    if let Some(from) = from {
        entries = match dated {
            Some("created_at") => entries.filter(Entry::created_at.ge(from)),
            Some("publish_at") => entries.filter(Entry::publish_at.ge(from)),
            Some(_) => entries.filter(Entry::updated_at.ge(from)),
            None => entries,
        };
    }

    if let Some(to) = to {
        entries = match dated {
            Some("created_at") => entries.filter(Entry::created_at.le(to)),
            Some("publish_at") => entries.filter(Entry::publish_at.le(to)),
            Some(_) => entries.filter(Entry::updated_at.le(to)),
            None => entries,
        };
    }

    let words = search.map(search::words_of).unwrap_or_default();
    // What the fields hold is found through the admin's search, which knows drafts too.
    let texts = match words.is_empty() {
        true => HashMap::new(),
        false => admin_search::entries_holding(&collection.handle, &website.handle, &words).await?,
    };

    if let Some(search) = search {
        let holding: Vec<i64> = texts.keys().copied().collect();

        entries =
            entries.filter(Entry::title.contains(search) | Entry::slug.contains(search) | Entry::id.is_in(holding));
    }

    let entries = match sort {
        "title" => entries.order_by(Entry::title.asc()),
        "-title" => entries.order_by(Entry::title.desc()),
        "slug" => entries.order_by(Entry::slug.asc()),
        "-slug" => entries.order_by(Entry::slug.desc()),
        "created_at" => entries.order_by(Entry::created_at.asc()),
        "-created_at" => entries.order_by(Entry::created_at.desc()),
        "updated_at" => entries.order_by(Entry::updated_at.asc()),
        _ => entries.order_by(Entry::updated_at.desc()),
    };

    let entries = entries
        .order_by(Entry::id.desc())
        .paginate(PER_PAGE)
        .await?
        .appends(&filters)
        .map(|entry| EntrySummary {
            // The text starts with the slug, which the list shows in a column of its own.
            excerpt: texts
                .get(&entry.id)
                .and_then(|text| text.split_once('\n'))
                .and_then(|(_, fields)| admin_search::excerpt(fields, &words)),
            changed: entry.working.is_some(),
            in_review: entry.review.is_some(),
            id: entry.id,
            title: entry.title,
            slug: entry.slug,
            published: entry.published,
            publish_at: entry.publish_at,
            updated_at: entry.updated_at,
            created_at: entry.created_at,
        });

    Ok(inertia::render(
        "Admin/Entries/Index",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            entries => entries,
            search => search,
            words => words,
            status => status,
            sort => sort,
            filter => json!({
                "field": narrowed.as_ref().map(|((field, _), _)| &field.handle),
                "value": narrowed.as_ref().map(|(_, wanted)| wanted),
                "date": dated.filter(|_| from.is_some() || to.is_some()),
                "from": from.filter(|_| dated.is_some()),
                "to": to.filter(|_| dated.is_some()),
            }),
            // The fields the list can be narrowed down by.
            filterable => collection
                .all_fields()
                .filter(|field| Comparison::of(field.kind).is_some())
                .map(|field| field.for_admin(locale::resolve(&request)))
                .collect::<Vec<Value>>(),
            missing => missing(&collection, website).await?,
        },
    ))
}

/// The entries of the default website that another website doesn't have yet, newest first.
async fn missing(collection: &Collection, website: &Website) -> laravel::Result<Vec<Value>> {
    if website.is_default() {
        return Ok(Vec::new());
    }

    let made: Vec<i64> = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(&website.handle))
        .filter(Entry::origin_id.is_not_null())
        .get()
        .await?
        .into_iter()
        .filter_map(|entry| entry.origin_id)
        .collect();

    let origins = Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::site.eq(websites::DEFAULT))
        .filter(Entry::id.is_not_in(made))
        .order_by(Entry::updated_at.desc())
        .limit(OFFERED)
        .get()
        .await?;

    Ok(origins
        .into_iter()
        .map(|entry| json!({ "id": entry.id, "title": entry.title, "published": entry.published }))
        .collect())
}

pub async fn create(
    Params(collection): Params<String>,
    Authenticated(user): Authenticated<User>,
    Query(wanted): Query<NewEntry>,
    request: Request,
) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;
    let site = Workspace::of(&request).await?.current()?.handle.clone();
    let parent = parent_of_new(&collection, &site, wanted.parent).await?;
    let role = Role::of(&user).await?;
    let needs_approval = Workflow::of(&collection)
        .await?
        .is_some_and(|workflow| workflow.next_step(0, &user, &role).is_some());

    Ok(inertia::render(
        "Admin/Entries/Create",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            needs_approval => needs_approval,
            parent => parent.map(|parent| json!({
                "id": parent.id,
                "title": parent.title,
                "path": parent.path.unwrap_or(parent.slug),
            })),
            search_result => site::search_result(Workspace::of(&request).await?.current()?).await?,
            templates => site::templates().await?,
        },
    ))
}

pub async fn store(
    Params(collection): Params<String>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<SaveEntry>,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let workspace = Workspace::with(&auth, &session).await?;
    let website = workspace.current()?;
    let checked = check(&collection, &form, &website.handle, None).await?;
    let worker = Worker::of(&auth, locale::resolve(form.request())).await?;
    let (entry, status) = create_checked(&collection, &website.handle, &checked, &form, &worker).await?;

    Ok(redirect!(edit, (collection.handle, entry.id)).with("status", status))
}

/// Creates an entry from values that passed [`check`], and says what became of it as the key of
/// the message to show.
pub(super) async fn create_checked(
    collection: &Collection,
    site: &str,
    checked: &Checked,
    form: &SaveEntry,
    worker: &Worker,
) -> laravel::Result<(Entry, &'static str)> {
    let parent = parent_of_new(collection, site, form.parent)
        .await?
        .map(|parent| parent.id);

    if collection.revisions {
        let content = checked.content();
        let mut entry = Entry::create()
            .collection(&collection.handle)
            .site(site)
            .parent_id(parent)
            .slug(&content.slug)
            .title(&content.title)
            .template(content.template.clone())
            .data(content.data.clone())
            .await?;

        let wanted = form.published.unwrap_or(false);
        let saved = publishing::save(
            collection,
            &mut entry,
            content,
            wanted,
            form.publish_at,
            &worker.acting(),
        )
        .await?;
        let status = if saved == publishing::Saved::Draft {
            "entries.created"
        } else {
            saved.status()
        };

        return Ok((entry, status));
    }

    let entry = Entry::create()
        .collection(&collection.handle)
        .site(site)
        .parent_id(parent)
        .slug(&checked.slug)
        .title(&checked.title)
        .published(checked.published)
        .publish_at(checked.publish_at)
        .template(checked.template.clone())
        .data(checked.data.clone())
        .await?;

    checked.schedule(&entry).await?;

    Ok((entry, "entries.created"))
}

pub async fn edit(
    Params((collection, entry)): Params<(String, i64)>,
    Authenticated(user): Authenticated<User>,
    request: Request,
) -> laravel::Result<Page> {
    let collection = find_collection(&collection).await?;
    let entry = find_entry(&collection, entry).await?;
    let origin = origin_of(&entry).await?;
    let workspace = Workspace::of(&request).await?;
    let versions = versions(&collection, &entry, &user, locale::resolve(&request)).await?;
    // The form shows what the entry is to hold, which may not be live yet.
    let entry = entry.with_candidate();

    workspace.check(&entry.site)?;

    let previews_elsewhere = Settings::load().await?.api.preview_url.is_some();

    // Opening an entry switches to its website, so the admin never shows one website's entry
    // under another website's name.
    if let Ok(session) = request.session() {
        session.put(websites::SESSION_KEY, &entry.site);
    }

    Ok(inertia::render(
        "Admin/Entries/Edit",
        props! {
            collection => collection.for_admin(locale::resolve(&request)),
            previews_elsewhere => previews_elsewhere,
            // A link that shows the entry as it is saved to someone without an account.
            shared_preview => match collection.route.is_some() || previews_elsewhere {
                true => Some(json!({ "url": api::shared_preview_url(entry.id)?, "days": api::SHARED_PREVIEW_DAYS })),
                false => None,
            },
            counterparts => counterparts(&entry, &workspace).await?,
            // The values the entry takes over wherever it has none of its own.
            origin => origin.map(|origin| json!({ "id": origin.id, "title": origin.title, "data": origin.data })),
            search_result => match Website::find(&entry.site).await? {
                Some(website) => site::search_result(&website).await?,
                None => Value::Null,
            },
            entry => entry,
            versions => versions,
            templates => site::templates().await?,
        },
    ))
}

/// What the admin shows of an entry's versions: whether it has changes that aren't live, the
/// approval it waits for, and its history. Nothing for a collection that keeps no versions.
async fn versions(collection: &Collection, entry: &Entry, user: &User, locale: &str) -> laravel::Result<Value> {
    if !collection.revisions {
        return Ok(Value::Null);
    }

    let role = Role::of(user).await?;
    let workflow = Workflow::of(collection).await?;
    let review = publishing::review_of(collection, entry).await?;
    let history: Vec<Value> = publishing::history(entry)
        .await?
        .into_iter()
        .map(|revision| {
            json!({
                "id": revision.id,
                "event": revision.event,
                "note": revision.note,
                "by": revision.user_name,
                "at": revision.created_at,
                "title": revision.title,
            })
        })
        .collect();

    Ok(json!({
        "changed": entry.working.is_some(),
        // The form shows the slug the entry is to have, while its page still lives at this one.
        "live_slug": entry.slug,
        // Whether publishing asks this person for someone else's approval first.
        "needs_approval": workflow
            .as_ref()
            .is_some_and(|workflow| workflow.next_step(0, user, &role).is_some()),
        "review": review.map(|(workflow, review)| {
            let decides = workflow.approves(review.step, user, &role);
            let steps: Vec<String> = workflow.steps.iter().map(|step| step.title.in_locale(locale)).collect();

            json!({
                "step": review.step,
                "steps": steps,
                "by": review.by_name,
                "at": review.at,
                "publish_at": review.publish_at,
                "may_decide": decides,
                "may_withdraw": decides || review.by == user.id,
            })
        }),
        "history": history,
    }))
}

/// The entry of the default website that an entry was made from.
async fn origin_of(entry: &Entry) -> laravel::Result<Option<Entry>> {
    match entry.origin_id {
        Some(id) => Entry::find(id).await,
        None => Ok(None),
    }
}

/// Where the same entry stands on each website: its id there, or nothing where it wasn't made yet.
///
/// An entry that was started on another website than the default one exists there only.
/// Only the websites the person works on are named.
async fn counterparts(entry: &Entry, workspace: &Workspace) -> laravel::Result<Vec<Value>> {
    let websites = &workspace.websites;

    if entry.origin_id.is_none() && entry.site != websites::DEFAULT {
        return Ok(Vec::new());
    }

    let origin = entry.origin_id.unwrap_or(entry.id);
    let made = Entry::query()
        .filter(Entry::id.eq(origin) | Entry::origin_id.eq(origin))
        .get()
        .await?;

    Ok(websites
        .iter()
        .map(|website| {
            json!({
                "website": website.handle,
                "name": website.name,
                "entry": made.iter().find(|made| made.site == website.handle).map(|made| made.id),
                // The entry of the default website, which the others are made from.
                "origin": origin,
            })
        })
        .collect())
}

pub async fn update(
    Params((collection, entry)): Params<(String, i64)>,
    auth: Auth<User>,
    session: Session,
    form: ValidRequest<SaveEntry>,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let mut entry = find_entry(&collection, entry).await?;

    Workspace::with(&auth, &session).await?.check(&entry.site)?;
    let site = entry.site.clone();
    let checked = check(&collection, &form, &site, Some(&entry)).await?;

    if collection.revisions {
        let worker = Worker::of(&auth, locale::resolve(form.request())).await?;

        // While an entry waits for approval, only those who may give it change the entry.
        if let Some((workflow, review)) = publishing::review_of(&collection, &entry).await?
            && !workflow.approves(review.step, &worker.user, &worker.role)
        {
            let mut locked = InvalidInput::new();
            locked.add("review", "entries.review.locked");

            return Err(locked.into());
        }

        let wanted = form.published.unwrap_or(false);
        let saved = publishing::save(
            &collection,
            &mut entry,
            checked.content(),
            wanted,
            form.publish_at,
            &worker.acting(),
        )
        .await?;

        return Ok(Redirect::back().with("status", saved.status()));
    }

    entry
        .update()
        .slug(&checked.slug)
        .title(&checked.title)
        .published(checked.published)
        .publish_at(checked.publish_at)
        .template(checked.template.clone())
        .data(checked.data.clone())
        .await?;

    checked.schedule(&entry).await?;

    Ok(Redirect::back().with("status", "entries.updated"))
}

pub async fn destroy(
    Params((collection, entry)): Params<(String, i64)>,
    request: Request,
) -> laravel::Result<Redirect> {
    let collection = find_collection(&collection).await?;
    let entry = find_entry(&collection, entry).await?;

    Workspace::of(&request).await?.check(&entry.site)?;

    remove(entry).await?;

    Ok(redirect!(index, collection.handle).with("status", "entries.deleted"))
}

/// Deletes an entry with its history.
pub(super) async fn remove(entry: Entry) -> laravel::Result<()> {
    // What other websites took over from this entry stays with them.
    for mut counterpart in Entry::query().filter(Entry::origin_id.eq(entry.id)).get().await? {
        let mut whole = counterpart.clone();

        whole.inherit(&entry);
        counterpart.update().origin_id(None::<i64>).data(whole.data).await?;
    }

    publishing::forget(vec![entry.id]).await?;
    entry.delete().await
}

pub(super) async fn find_collection(handle: &str) -> laravel::Result<Collection> {
    Collection::find(handle).await?.or_abort(404)
}

pub(super) async fn find_entry(collection: &Collection, id: i64) -> laravel::Result<Entry> {
    Entry::query()
        .filter(Entry::collection.eq(&collection.handle))
        .filter(Entry::id.eq(id))
        .first()
        .await?
        .or_abort(404)
}

pub(super) async fn check(
    collection: &Collection,
    form: &SaveEntry,
    site: &str,
    editing: Option<&Entry>,
) -> laravel::Result<Checked> {
    Ok(examine(collection, form, site, editing).await??)
}

/// Checks an entry's values against the collection's rules, and gives back either the values to
/// store or what's wrong with them.
pub(super) async fn examine(
    collection: &Collection,
    form: &SaveEntry,
    site: &str,
    editing: Option<&Entry>,
) -> laravel::Result<Result<Checked, InvalidInput>> {
    const MAX_LENGTH: usize = 255;

    let own: Map<String, Value> = form.data.clone().unwrap_or_default().into_iter().collect();
    let origin = match editing {
        Some(entry) => origin_of(entry).await?,
        None => None,
    };

    // An entry made from another one is checked with the values it takes over, so a required
    // field may be left to the origin. Only the values it was given itself are stored.
    let mut submitted = origin
        .as_ref()
        .and_then(|origin| origin.data.as_object().cloned())
        .unwrap_or_default();
    submitted.extend(own.clone());

    let (data, mut errors) = match collection.validate(&submitted) {
        Ok(mut data) => {
            if origin.is_some() {
                data.retain(|handle, _| own.contains_key(handle));
            }

            (data, InvalidInput::new())
        }
        Err(errors) => (Map::new(), errors),
    };

    let title = form.title.as_deref().unwrap_or_default().trim();

    if title.is_empty() {
        errors.add("title", "validation.required");
    } else if title.chars().count() > MAX_LENGTH {
        errors.add("title", "validation.too_long");
    }

    let slug = match form.slug.as_deref().map(str::trim).filter(|slug| !slug.is_empty()) {
        Some(slug) => slug.to_owned(),
        None => title.ascii().slug().to_string(),
    };

    if slug.chars().count() > MAX_LENGTH {
        errors.add("slug", "validation.too_long");
    } else if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        errors.add("slug", "validation.slug");
    } else if slug.is_empty() {
        // A missing title already has its own message; a title without letters or digits needs a slug by hand.
        if !title.is_empty() {
            errors.add("slug", "validation.required");
        }
    } else {
        let taken = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::site.eq(site))
            .filter(Entry::slug.eq(&slug))
            .first()
            .await?
            .is_some_and(|other| Some(other.id) != editing.map(|entry| entry.id));

        if taken {
            errors.add("slug", "validation.slug_taken");
        }
    }

    let template = form.template.clone();

    if let Some(template) = &template
        && !site::templates().await?.contains(template)
    {
        errors.add("template", "validation.template");
    }

    if !errors.is_empty() {
        return Ok(Err(errors));
    }

    let now: Timestamp = laravel::now().into();
    let wanted = form.published.unwrap_or(false);
    let scheduled = wanted && form.publish_at.is_some_and(|at| at > now);

    let publish_at = match (wanted, form.publish_at) {
        (false, _) => None,
        (true, Some(at)) => Some(at),
        // Publishing without a date keeps the date an entry went live at, or starts now.
        (true, None) => editing
            .filter(|entry| entry.published)
            .and_then(|entry| entry.publish_at)
            .or(Some(now)),
    };

    Ok(Ok(Checked {
        title: title.to_owned(),
        slug,
        data: Value::Object(data),
        published: wanted && !scheduled,
        publish_at,
        template,
    }))
}
