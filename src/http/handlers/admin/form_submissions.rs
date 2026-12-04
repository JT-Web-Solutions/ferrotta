use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

use crate::form_uploads;
use crate::forms::{Answer, Form};
use crate::locale;
use crate::models::FormSubmission;
use crate::websites::Workspace;

const PER_PAGE: u64 = 25;

/// The answers the list shows next to each submission's date.
const COLUMNS: usize = 3;

#[derive(Serialize)]
struct Row {
    id: i64,
    created_at: laravel::time::Timestamp,
    /// The answers to the list's columns, as people read them.
    values: Vec<String>,
}

/// Lists what visitors of the chosen website sent through a form, newest first.
pub async fn index(Params(form): Params<String>, request: Request) -> laravel::Result<Page> {
    let form = Form::find(&form).await?.or_abort(404)?;
    let locale = locale::resolve(&request);
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let columns: Vec<_> = form.questions().take(COLUMNS).collect();

    let submissions = FormSubmission::query()
        .filter(FormSubmission::form.eq(&form.handle))
        .filter(FormSubmission::site.eq(&website.handle))
        .order_by(FormSubmission::id.desc())
        .paginate(PER_PAGE)
        .await?
        .map(|submission| Row {
            id: submission.id,
            created_at: submission.created_at,
            values: columns
                .iter()
                .map(|field| Form::readable(field, submission.data.get(&field.handle), locale))
                .collect(),
        });

    Ok(inertia::render(
        "Admin/Forms/Submissions/Index",
        props! {
            form => described(&form, locale),
            columns => columns.iter().map(|field| field.label_in(locale)).collect::<Vec<_>>(),
            submissions => submissions,
        },
    ))
}

pub async fn show(Params((form, submission)): Params<(String, i64)>, request: Request) -> laravel::Result<Page> {
    let form = Form::find(&form).await?.or_abort(404)?;
    let submission = found(&form, submission, &request).await?;
    let locale = locale::resolve(&request);
    let data = submission.data.as_object().cloned().unwrap_or_default();
    let mut answers = form.summary(&data, locale);

    // Answers to questions the form no longer asks are shown under the name they were kept by.
    for (handle, value) in &data {
        if !answers.iter().any(|answer| &answer.handle == handle) {
            answers.push(Answer {
                handle: handle.clone(),
                label: handle.clone(),
                file: false,
                value: match value {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                },
            });
        }
    }

    Ok(inertia::render(
        "Admin/Forms/Submissions/Show",
        props! {
            form => described(&form, locale),
            submission => json!({ "id": submission.id, "created_at": submission.created_at, "answers": answers }),
        },
    ))
}

pub async fn destroy(Params((form, submission)): Params<(String, i64)>, request: Request) -> laravel::Result<Redirect> {
    let form = Form::find(&form).await?.or_abort(404)?;

    let submission = found(&form, submission, &request).await?;

    form_uploads::forget_submission(&submission).await?;
    submission.delete().await?;

    Ok(redirect!(index, form.handle).with("status", "forms.submission_deleted"))
}

/// A submission of this form that was sent on the website the user works on.
pub(super) async fn found(form: &Form, id: i64, request: &Request) -> laravel::Result<FormSubmission> {
    let workspace = Workspace::of(request).await?;
    let website = workspace.current()?;

    FormSubmission::query()
        .filter(FormSubmission::id.eq(id))
        .filter(FormSubmission::form.eq(&form.handle))
        .filter(FormSubmission::site.eq(&website.handle))
        .first()
        .await?
        .or_abort(404)
}

fn described(form: &Form, locale: &str) -> Value {
    json!({ "handle": form.handle, "title": form.title.in_locale(locale) })
}
