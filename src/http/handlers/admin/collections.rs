use std::collections::BTreeMap;

use indexmap::IndexMap;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::content::{
    BLOCK_TYPE, BlockSet, Collection, Comparison, Condition, Field, FieldType, Label, Purpose, Tab, WIDTHS,
};
use crate::locale;
use crate::models::{Entry, User};
use crate::publishing;
use crate::roles::Role;
use crate::search;
use crate::taxonomies::Taxonomy;
use crate::tree;
use crate::workflows::Workflow;

/// One text per locale. A text left empty arrives as nothing.
pub(super) type Texts = BTreeMap<String, Option<String>>;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveCollection {
    /// Only read while creating; a collection keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    /// Where the entries' pages live on the site, such as `/blog/{slug}`. Empty for no pages.
    route: Option<String>,
    /// Whether the site lists the entries at the address's folder.
    list: Option<bool>,
    /// Whether the site offers the collection's newest entries as a feed.
    feed: Option<bool>,
    /// Whether the entries are arranged as a tree of pages.
    tree: Option<bool>,
    /// Whether the collection keeps the versions of its entries.
    revisions: Option<bool>,
    /// The handle of the workflow entries pass before they're published. Empty for none.
    workflow: Option<String>,
    tabs: Option<Vec<TabInput>>,
}

#[laravel::input]
pub struct TabInput {
    title: Option<Texts>,
    fields: Option<Vec<FieldInput>>,
}

#[laravel::input]
pub struct FieldInput {
    handle: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    label: Option<Texts>,
    instructions: Option<Texts>,
    required: Option<bool>,
    options: Option<Vec<OptionInput>>,
    width: Option<u8>,
    collection: Option<String>,
    taxonomy: Option<String>,
    max: Option<u32>,
    /// The fields of a group's rows.
    fields: Option<Vec<RowFieldInput>>,
    /// The kinds of block a blocks field offers.
    sets: Option<Vec<SetInput>>,
    /// When a form shows the field.
    show_if: Option<ConditionInput>,
}

#[laravel::input]
pub struct ConditionInput {
    field: Option<String>,
    is: Option<String>,
    value: Option<String>,
}

#[laravel::input]
pub struct SetInput {
    handle: Option<String>,
    label: Option<Texts>,
    fields: Option<Vec<RowFieldInput>>,
}

/// A field inside a group. It has every setting of a field except rows of its own.
#[laravel::input]
pub struct RowFieldInput {
    handle: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    label: Option<Texts>,
    instructions: Option<Texts>,
    required: Option<bool>,
    options: Option<Vec<OptionInput>>,
    width: Option<u8>,
    collection: Option<String>,
    taxonomy: Option<String>,
    max: Option<u32>,
}

#[laravel::input]
pub struct OptionInput {
    value: Option<String>,
    label: Option<Texts>,
}

/// What a form says about one field, whether it sits in a tab or in a group's rows.
struct Described<'a> {
    handle: &'a Option<String>,
    kind: &'a Option<String>,
    label: &'a Option<Texts>,
    instructions: &'a Option<Texts>,
    required: Option<bool>,
    options: &'a Option<Vec<OptionInput>>,
    width: Option<u8>,
    collection: &'a Option<String>,
    taxonomy: &'a Option<String>,
    max: Option<u32>,
    rows: &'a [RowFieldInput],
    sets: &'a [SetInput],
    show_if: Option<&'a ConditionInput>,
}

impl FieldInput {
    fn described(&self) -> Described<'_> {
        Described {
            handle: &self.handle,
            kind: &self.kind,
            label: &self.label,
            instructions: &self.instructions,
            required: self.required,
            options: &self.options,
            width: self.width,
            collection: &self.collection,
            taxonomy: &self.taxonomy,
            max: self.max,
            rows: self.fields.as_deref().unwrap_or_default(),
            sets: self.sets.as_deref().unwrap_or_default(),
            show_if: self.show_if.as_ref(),
        }
    }
}

impl RowFieldInput {
    fn described(&self) -> Described<'_> {
        Described {
            handle: &self.handle,
            kind: &self.kind,
            label: &self.label,
            instructions: &self.instructions,
            required: self.required,
            options: &self.options,
            width: self.width,
            collection: &self.collection,
            taxonomy: &self.taxonomy,
            max: self.max,
            rows: &[],
            sets: &[],
            show_if: None,
        }
    }
}

#[derive(Serialize)]
struct CollectionSummary {
    handle: String,
    title: String,
    fields: usize,
    entries: u64,
}

/// Lists the collections whose entries the user may work on, or all of them for someone who
/// manages collections.
pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let role = Role::of(&user).await?;
    let mut collections = Vec::new();

    for collection in Collection::all().await? {
        if !role.allows("collections.manage") && !role.edits_entries_of(&collection.handle) {
            continue;
        }

        collections.push(CollectionSummary {
            title: collection.title.in_locale(locale),
            fields: collection.count_fields(),
            entries: count_entries(&collection.handle).await?,
            handle: collection.handle,
        });
    }

    Ok(inertia::render(
        "Admin/Collections/Index",
        props! { collections => collections },
    ))
}

pub async fn create() -> Page {
    inertia::render("Admin/Collections/Create", props! {})
}

pub async fn store(form: Valid<SaveCollection>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Collection::is_handle(&handle) || handle != handle.to_lowercase() {
        errors.add("handle", "validation.collection_handle");
    } else if Collection::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.collection_taken");
    }

    check_route(&handle, &form, &mut errors).await?;
    check_versions(None, &form, &mut errors).await?;

    let collection = blueprint(handle, &form, errors)?;

    collection.save().await?;

    Ok(redirect!(edit, collection.handle).with("status", "collections.created"))
}

pub async fn edit(Params(collection): Params<String>, request: Request) -> laravel::Result<Page> {
    let collection = Collection::find(&collection).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Collections/Edit",
        props! {
            collection => collection.for_editing(),
            entries => count_entries(&collection.handle).await?,
            // The collections an `entries` field can link to.
            collections => targets(locale::resolve(&request)).await?,
            taxonomies => taxonomy_targets(locale::resolve(&request)).await?,
            workflows => workflow_targets(locale::resolve(&request)).await?,
        },
    ))
}

pub async fn update(Params(collection): Params<String>, form: Valid<SaveCollection>) -> laravel::Result<Redirect> {
    let collection = Collection::find(&collection).await?.or_abort(404)?;

    let mut errors = InvalidInput::new();

    check_route(&collection.handle, &form, &mut errors).await?;
    check_versions(Some(&collection), &form, &mut errors).await?;

    let changed = blueprint(collection.handle.clone(), &form, errors)?;

    changed.save().await?;
    tree::follow_setting(&collection, &changed).await?;

    // The fields decide what the search knows of an entry, and the address whether it has a page.
    search::rebuild().await?;

    Ok(Redirect::back().with("status", "collections.updated"))
}

/// Deletes the collection together with its entries.
pub async fn destroy(Params(collection): Params<String>) -> laravel::Result<Redirect> {
    let collection = Collection::find(&collection).await?.or_abort(404)?;

    let entries = Entry::query().filter(Entry::collection.eq(&collection.handle));
    let ids: Vec<i64> = entries.clone().get().await?.iter().map(|entry| entry.id).collect();

    publishing::forget(ids).await?;
    entries.delete().await?;

    collection.delete().await?;
    search::rebuild().await?;

    Ok(redirect!(index).with("status", "collections.deleted"))
}

async fn count_entries(collection: &str) -> laravel::Result<u64> {
    Entry::query().filter(Entry::collection.eq(collection)).count().await
}

#[derive(Serialize)]
pub(super) struct Target {
    handle: String,
    title: String,
}

pub(super) async fn targets(locale: &str) -> laravel::Result<Vec<Target>> {
    let collections = Collection::all().await?;

    Ok(collections
        .into_iter()
        .map(|collection| Target {
            title: collection.title.in_locale(locale),
            handle: collection.handle,
        })
        .collect())
}

/// The taxonomies a `terms` field can take its terms from.
pub(super) async fn taxonomy_targets(locale: &str) -> laravel::Result<Vec<Target>> {
    let taxonomies = Taxonomy::all().await?;

    Ok(taxonomies
        .into_iter()
        .map(|taxonomy| Target {
            title: taxonomy.title.in_locale(locale),
            handle: taxonomy.handle,
        })
        .collect())
}

/// The workflows a collection's entries can pass.
async fn workflow_targets(locale: &str) -> laravel::Result<Vec<Target>> {
    let workflows = Workflow::all().await?;

    Ok(workflows
        .into_iter()
        .map(|workflow| Target {
            title: workflow.title.in_locale(locale),
            handle: workflow.handle,
        })
        .collect())
}

/// The workflow a form asks for, by its handle. An empty choice is none.
fn wanted_workflow(form: &SaveCollection) -> Option<&str> {
    form.workflow
        .as_deref()
        .map(str::trim)
        .filter(|handle| !handle.is_empty())
}

/// Reports a workflow that doesn't exist, and versions that are switched off while entries
/// still have changes that only the versions hold.
async fn check_versions(
    existing: Option<&Collection>,
    form: &SaveCollection,
    errors: &mut InvalidInput,
) -> laravel::Result<()> {
    let workflow = wanted_workflow(form);

    if let Some(handle) = workflow
        && Workflow::find(handle).await?.is_none()
    {
        errors.add("workflow", "validation.invalid");
    }

    let keeps = form.revisions.unwrap_or(false) || workflow.is_some();

    if let Some(collection) = existing.filter(|collection| collection.revisions && !keeps) {
        let unfinished = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::working.is_not_null() | Entry::review.is_not_null())
            .exists()
            .await?;

        if unfinished {
            errors.add("revisions", "validation.revisions_in_use");
        }
    }

    Ok(())
}

/// Reports a route that isn't one, or that would hide or be hidden by another collection's pages.
async fn check_route(handle: &str, form: &SaveCollection, errors: &mut InvalidInput) -> laravel::Result<()> {
    let Some(route) = form.route.as_deref().map(str::trim) else {
        if form.list == Some(true) {
            errors.add("list", "validation.list_route");
        }

        if form.feed == Some(true) {
            errors.add("feed", "validation.feed_route");
        }

        if form.tree == Some(true) {
            errors.add("tree", "validation.tree_route");
        }

        return Ok(());
    };

    if form.list == Some(true) && Collection::is_route(route) && Collection::folder_of(route).is_none() {
        errors.add("list", "validation.list_route");
    }

    if !Collection::is_route(route) {
        errors.add("route", "validation.route");
    } else if Collection::is_reserved_route(route) {
        errors.add("route", "validation.route_reserved");
    } else if Collection::all()
        .await?
        .iter()
        .any(|other| other.handle != handle && other.route.as_deref() == Some(route))
        || Taxonomy::all()
            .await?
            .iter()
            .any(|taxonomy| taxonomy.route.as_deref() == Some(route))
    {
        errors.add("route", "validation.route_taken");
    }

    // Two collections whose pages share a folder would share the feed's address too.
    if form.feed == Some(true)
        && Collection::is_route(route)
        && Collection::all().await?.iter().any(|other| {
            other.handle != handle
                && other.feed
                && other.route.as_deref().map(Collection::folder_of) == Some(Collection::folder_of(route))
        })
    {
        errors.add("feed", "validation.feed_taken");
    }

    Ok(())
}

/// Builds the collection a form describes, or reports what's wrong with it under the form's own field names.
fn blueprint(handle: String, form: &SaveCollection, mut errors: InvalidInput) -> laravel::Result<Collection> {
    let title = form.title.as_ref().and_then(Label::from_texts);

    if form
        .title
        .as_ref()
        .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let tabs = build_tabs(form.tabs.as_deref().unwrap_or_default(), Purpose::Entries, &mut errors);

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let (fields, tabs) = single_page_as_fields(tabs);

    Ok(Collection {
        handle,
        title: title.unwrap_or_else(|| Label::Plain(String::new())),
        route: form.route.as_deref().map(|route| route.trim().to_owned()),
        list: form.list.unwrap_or_default(),
        feed: form.feed.unwrap_or_default(),
        tree: form.tree.unwrap_or_default(),
        // A workflow keeps what waits for approval in the versions, so it switches them on.
        revisions: form.revisions.unwrap_or(false) || wanted_workflow(form).is_some(),
        workflow: wanted_workflow(form).map(str::to_owned),
        fields,
        tabs,
        seo: Vec::new(),
    }
    .with_seo())
}

/// Builds the pages of a form, reporting problems under `tabs.{position}`. What the fields are
/// for decides the types and handles they may have.
pub(super) fn build_tabs(inputs: &[TabInput], purpose: Purpose, errors: &mut InvalidInput) -> Vec<Tab> {
    let mut taken: Vec<String> = Vec::new();
    let mut tabs: Vec<Tab> = Vec::new();

    for (position, input) in inputs.iter().enumerate() {
        let path = format!("tabs.{position}");
        let tab_title = input.title.as_ref().and_then(Label::from_texts);

        // A form with a single page shows no tabs, so only several tabs need names.
        if inputs.len() > 1
            && input
                .title
                .as_ref()
                .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
        {
            errors.add(format!("{path}.title.{}", locale::DEFAULT), "validation.required");
        }

        let mut fields = Vec::new();

        for (index, field) in input.fields.iter().flatten().enumerate() {
            let path = format!("{path}.fields.{index}");

            fields.extend(build_field(
                &field.described(),
                &path,
                &mut taken,
                true,
                purpose,
                errors,
            ));
        }

        tabs.push(Tab {
            title: tab_title.unwrap_or_else(|| Label::Plain(String::new())),
            fields,
        });
    }

    tabs
}

/// A single page is written as plain `fields`, which keeps simple files simple to read.
pub(super) fn single_page_as_fields(mut tabs: Vec<Tab>) -> (Vec<Field>, Vec<Tab>) {
    match tabs.len() {
        0 => (Vec::new(), Vec::new()),
        1 => (tabs.remove(0).fields, Vec::new()),
        _ => (Vec::new(), tabs),
    }
}

/// Builds one field, reporting its problems under `path`. Handles are unique among `taken`.
fn build_field(
    input: &Described<'_>,
    path: &str,
    taken: &mut Vec<String>,
    top_level: bool,
    purpose: Purpose,
    errors: &mut InvalidInput,
) -> Option<Field> {
    let at = |name: &str| format!("{path}.{name}");
    let handle = input.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add(at("handle"), "validation.required");
    } else if handle.len() > 64 || !Collection::is_field_handle(&handle) {
        errors.add(at("handle"), "validation.field_handle");
    } else if purpose == Purpose::Entries && top_level && Collection::is_reserved(&handle) {
        errors.add(at("handle"), "validation.field_handle_reserved");
    } else if taken.contains(&handle) {
        errors.add(at("handle"), "validation.field_handle_taken");
    }

    let show_if = input
        .show_if
        .filter(|_| purpose == Purpose::Form)
        .and_then(|condition| build_condition(condition, taken, &at("show_if"), errors));

    taken.push(handle.clone());

    let kind = input
        .kind
        .as_deref()
        .and_then(field_type)
        .filter(|kind| purpose.allows(*kind) && (top_level || kind.fits_in_group()));

    let Some(kind) = kind else {
        errors.add(at("type"), "validation.invalid");
        return None;
    };

    let width = input.width.unwrap_or(100);

    if !WIDTHS.contains(&width) {
        errors.add(at("width"), "validation.invalid");
    }

    let mut options = IndexMap::new();

    if kind.has_options() {
        for (position, option) in input.options.iter().flatten().enumerate() {
            let at = |name: &str| format!("{path}.options.{position}.{name}");
            let value = option.value.as_deref().unwrap_or_default().trim().to_owned();

            if value.is_empty() {
                errors.add(at("value"), "validation.required");
            } else if options.contains_key(&value) {
                errors.add(at("value"), "validation.option_taken");
            }

            // An option without a text of its own shows its value.
            let label = option
                .label
                .as_ref()
                .and_then(Label::from_texts)
                .unwrap_or_else(|| Label::Plain(value.clone()));

            options.insert(value, label);
        }

        if options.is_empty() {
            errors.add(at("options"), "validation.options_required");
        }
    }

    let collection = input
        .collection
        .as_deref()
        .map(str::trim)
        .filter(|collection| kind == FieldType::Entries || (kind == FieldType::Link && !collection.is_empty()))
        .map(str::to_owned);

    // A link may lead to entries of one collection, or to addresses and files only.
    let needs_collection = kind == FieldType::Entries || (kind == FieldType::Link && collection.is_some());

    if needs_collection && !collection.as_deref().is_some_and(Collection::is_handle) {
        errors.add(at("collection"), "validation.required");
    }

    let taxonomy = input
        .taxonomy
        .as_deref()
        .map(str::trim)
        .filter(|_| kind == FieldType::Terms)
        .map(str::to_owned);

    if kind == FieldType::Terms && !taxonomy.as_deref().is_some_and(Taxonomy::is_handle) {
        errors.add(at("taxonomy"), "validation.required");
    }

    let mut rows = Vec::new();

    if kind == FieldType::Group {
        let mut taken_in_rows = Vec::new();

        for (index, row) in input.rows.iter().enumerate() {
            let path = format!("{path}.fields.{index}");

            rows.extend(build_field(
                &row.described(),
                &path,
                &mut taken_in_rows,
                false,
                purpose,
                errors,
            ));
        }

        if input.rows.is_empty() {
            errors.add(at("fields"), "validation.fields_required");
        }
    }

    let mut sets = Vec::new();

    if kind == FieldType::Blocks {
        for (position, set) in input.sets.iter().enumerate() {
            let path = format!("{path}.sets.{position}");
            let handle = set.handle.as_deref().unwrap_or_default().trim().to_owned();

            if handle.is_empty() {
                errors.add(format!("{path}.handle"), "validation.required");
            } else if handle.len() > 64 || !Collection::is_field_handle(&handle) {
                errors.add(format!("{path}.handle"), "validation.field_handle");
            } else if sets.iter().any(|earlier: &BlockSet| earlier.handle == handle) {
                errors.add(format!("{path}.handle"), "validation.set_handle_taken");
            }

            // A block stores its kind next to its values, so no field may take that name.
            let mut taken_in_set = vec![BLOCK_TYPE.to_owned()];
            let mut fields = Vec::new();

            for (index, field) in set.fields.iter().flatten().enumerate() {
                fields.extend(build_field(
                    &field.described(),
                    &format!("{path}.fields.{index}"),
                    &mut taken_in_set,
                    false,
                    purpose,
                    errors,
                ));
            }

            sets.push(BlockSet {
                handle,
                label: set.label.as_ref().and_then(Label::from_texts),
                fields,
            });
        }

        if sets.is_empty() {
            errors.add(at("sets"), "validation.sets_required");
        }
    }

    let counts = matches!(
        kind,
        FieldType::Entries
            | FieldType::Terms
            | FieldType::Users
            | FieldType::List
            | FieldType::Group
            | FieldType::Blocks
    ) || kind.lists_assets();

    if counts && input.max == Some(0) {
        errors.add(at("max"), "validation.invalid");
    }

    Some(Field {
        handle,
        kind,
        label: input.label.as_ref().and_then(Label::from_texts),
        instructions: input.instructions.as_ref().and_then(Label::from_texts),
        // A section holds nothing. A toggle is always on or off, except in a form, where a
        // required one has to be ticked.
        required: input.required.unwrap_or(false)
            && kind != FieldType::Section
            && (kind != FieldType::Toggle || purpose == Purpose::Form),
        options,
        width,
        collection,
        taxonomy,
        max: input.max.filter(|_| counts),
        fields: rows,
        sets,
        show_if,
    })
}

/// Builds the condition under which a form shows a field. A condition without a field is none.
fn build_condition(
    input: &ConditionInput,
    earlier: &[String],
    path: &str,
    errors: &mut InvalidInput,
) -> Option<Condition> {
    let field = input.field.as_deref().unwrap_or_default().trim();

    if field.is_empty() {
        return None;
    }

    // A field can only depend on an answer that was given before it.
    if !earlier.iter().any(|handle| handle == field) {
        errors.add(format!("{path}.field"), "validation.condition_field");
    }

    let comparison = input
        .is
        .as_deref()
        .and_then(|name| serde_json::from_value::<Comparison>(serde_json::Value::String(name.to_owned())).ok());

    let Some(is) = comparison else {
        errors.add(format!("{path}.is"), "validation.invalid");
        return None;
    };

    let compares = matches!(is, Comparison::Equal | Comparison::Different);
    let value = input.value.as_deref().unwrap_or_default().trim();

    if compares && value.is_empty() {
        errors.add(format!("{path}.value"), "validation.required");
    }

    Some(Condition {
        field: field.to_owned(),
        is,
        value: if compares { value.to_owned() } else { String::new() },
    })
}

pub(super) fn filled<'a>(texts: &'a Texts, locale: &str) -> Option<&'a str> {
    texts
        .get(locale)?
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

fn field_type(name: &str) -> Option<FieldType> {
    serde_json::from_value(serde_json::Value::String(name.to_owned())).ok()
}
