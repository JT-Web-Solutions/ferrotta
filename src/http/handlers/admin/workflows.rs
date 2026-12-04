use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::{Value, json};

use super::collections::{Texts, filled};
use crate::content::{Collection, Label};
use crate::locale;
use crate::models::{Entry, User};
use crate::roles::Role;
use crate::workflows::{Step, Workflow};

/// The most steps a workflow can have.
const MAX_STEPS: usize = 10;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct SaveWorkflow {
    /// Only read while creating; a workflow keeps its handle afterward.
    handle: Option<String>,
    title: Option<Texts>,
    steps: Option<Vec<StepInput>>,
    /// The handles of the roles that publish without asking anyone.
    bypass: Option<Vec<String>>,
}

#[laravel::input]
pub struct StepInput {
    title: Option<Texts>,
    roles: Option<Vec<String>>,
    users: Option<Vec<i64>>,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let collections = Collection::all().await?;
    let workflows: Vec<Value> = Workflow::all()
        .await?
        .into_iter()
        .map(|workflow| {
            let used: Vec<String> = using(&collections, &workflow.handle)
                .map(|collection| collection.title.in_locale(locale))
                .collect();

            json!({
                "title": workflow.title.in_locale(locale),
                "steps": workflow.steps.len(),
                "collections": used,
                "handle": workflow.handle,
            })
        })
        .collect();

    Ok(inertia::render(
        "Admin/Workflows/Index",
        props! { workflows => workflows },
    ))
}

pub async fn create(request: Request) -> laravel::Result<Page> {
    let (roles, users) = people(&request).await?;

    Ok(inertia::render(
        "Admin/Workflows/Create",
        props! { roles => roles, users => users },
    ))
}

pub async fn store(form: Valid<SaveWorkflow>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Workflow::is_handle(&handle) {
        errors.add("handle", "validation.workflow_handle");
    } else if Workflow::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.workflow_taken");
    }

    let workflow = build(handle, &form, errors).await?;

    workflow.save().await?;

    Ok(redirect!(edit, workflow.handle).with("status", "workflows.created"))
}

pub async fn edit(Params(workflow): Params<String>, request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let workflow = Workflow::find(&workflow).await?.or_abort(404)?;
    let collections = Collection::all().await?;
    let used: Vec<String> = using(&collections, &workflow.handle)
        .map(|collection| collection.title.in_locale(locale))
        .collect();
    let (roles, users) = people(&request).await?;

    Ok(inertia::render(
        "Admin/Workflows/Edit",
        props! {
            workflow => for_editing(&workflow),
            collections => used,
            roles => roles,
            users => users,
        },
    ))
}

pub async fn update(Params(workflow): Params<String>, form: Valid<SaveWorkflow>) -> laravel::Result<Redirect> {
    let workflow = Workflow::find(&workflow).await?.or_abort(404)?;

    build(workflow.handle, &form, InvalidInput::new()).await?.save().await?;

    Ok(Redirect::back().with("status", "workflows.updated"))
}

/// Deletes the workflow. The collections that used it publish without approvals again, and
/// entries that waited for one are plain drafts again.
pub async fn destroy(Params(workflow): Params<String>) -> laravel::Result<Redirect> {
    let workflow = Workflow::find(&workflow).await?.or_abort(404)?;
    let collections = Collection::all().await?;

    for collection in using(&collections, &workflow.handle) {
        let waiting = Entry::query()
            .filter(Entry::collection.eq(&collection.handle))
            .filter(Entry::review.is_not_null())
            .get()
            .await?;

        for mut entry in waiting {
            entry.update().review(None::<Value>).await?;
        }

        let mut freed = collection.clone();

        freed.workflow = None;
        freed.save().await?;
    }

    workflow.delete().await?;

    Ok(redirect!(index).with("status", "workflows.deleted"))
}

/// The collections whose entries pass a workflow.
fn using<'a>(collections: &'a [Collection], workflow: &'a str) -> impl Iterator<Item = &'a Collection> {
    collections
        .iter()
        .filter(move |collection| collection.workflow.as_deref() == Some(workflow))
}

/// The roles and users a step can name. The administrator isn't listed, since administrators
/// may approve everything anyway.
async fn people(request: &Request) -> laravel::Result<(Vec<Value>, Vec<Value>)> {
    let locale = locale::resolve(request);
    let roles = Role::all()
        .await?
        .into_iter()
        .filter(|role| !role.is_admin())
        .map(|role| json!({ "handle": role.handle, "title": role.title.in_locale(locale) }))
        .collect();
    let users = User::query()
        .order_by(User::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }))
        .collect();

    Ok((roles, users))
}

fn for_editing(workflow: &Workflow) -> Value {
    let steps: Vec<Value> = workflow
        .steps
        .iter()
        .map(|step| json!({ "title": step.title.texts(), "roles": step.roles, "users": step.users }))
        .collect();

    json!({
        "handle": workflow.handle,
        "title": workflow.title.texts(),
        "steps": steps,
        "bypass": workflow.bypass,
    })
}

/// Builds the workflow a form describes, or reports what's wrong with it.
async fn build(handle: String, form: &SaveWorkflow, mut errors: InvalidInput) -> laravel::Result<Workflow> {
    let title = form.title.as_ref().and_then(Label::from_texts);

    if form
        .title
        .as_ref()
        .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
    {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    let known_roles: Vec<String> = Role::all().await?.into_iter().map(|role| role.handle).collect();
    let known_users: Vec<i64> = User::query().get().await?.iter().map(|user| user.id).collect();
    let inputs = form.steps.as_deref().unwrap_or_default();
    let mut steps = Vec::new();

    if inputs.is_empty() {
        errors.add("steps", "validation.workflow_steps");
    } else if inputs.len() > MAX_STEPS {
        errors.add("steps", "validation.too_many");
    }

    for (position, input) in inputs.iter().enumerate() {
        let path = format!("steps.{position}");
        let title = input.title.as_ref().and_then(Label::from_texts);

        if input
            .title
            .as_ref()
            .is_none_or(|title| filled(title, locale::DEFAULT).is_none())
        {
            errors.add(format!("{path}.title.{}", locale::DEFAULT), "validation.required");
        }

        let mut roles: Vec<String> = input.roles.clone().unwrap_or_default();
        let mut users: Vec<i64> = input.users.clone().unwrap_or_default();

        roles.dedup();
        users.dedup();

        if roles.iter().any(|role| !known_roles.contains(role)) || users.iter().any(|user| !known_users.contains(user))
        {
            errors.add(format!("{path}.approvers"), "validation.invalid");
        } else if roles.is_empty() && users.is_empty() {
            errors.add(format!("{path}.approvers"), "validation.workflow_approvers");
        }

        steps.push(Step {
            title: title.unwrap_or_else(|| Label::Plain(String::new())),
            roles,
            users,
        });
    }

    let mut bypass: Vec<String> = form.bypass.clone().unwrap_or_default();

    bypass.dedup();

    if bypass.iter().any(|role| !known_roles.contains(role)) {
        errors.add("bypass", "validation.invalid");
    }

    let Some(title) = title.filter(|_| errors.is_empty()) else {
        return Err(errors.into());
    };

    Ok(Workflow {
        handle,
        title,
        steps,
        bypass,
    })
}
