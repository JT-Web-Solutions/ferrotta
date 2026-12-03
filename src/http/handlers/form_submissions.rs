use std::collections::HashMap;

use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Map, Value};

use super::forms::{alone, asked_website};
use crate::content::FieldType;
use crate::form_pages::{self, Progress};
use crate::forms::Form;
use crate::websites::Website;

/// What a visitor sends from one page of a form.
#[laravel::input]
#[validate(anyone)]
pub struct Sent {
    /// The answers, by field handle.
    data: Option<HashMap<String, Value>>,
    /// The page the answers belong to, starting at 0.
    step: Option<usize>,
    /// Set by the button that goes back a page.
    back: Option<String>,
    /// A field people don't see. Whatever fills it in isn't a person.
    fax: Option<String>,
}

#[laravel::query]
pub struct Asked {
    site: Option<String>,
}

/// Takes one page of a form: checks its answers and moves on, or keeps the submission once the
/// last page is done.
pub async fn store(
    Params(form): Params<String>,
    Query(asked): Query<Asked>,
    session: Session,
    sent: ValidRequest<Sent>,
) -> laravel::Result<Response> {
    let request = sent.request();
    let form = Form::find(&form).await?.or_abort(404)?;
    let websites = Website::all().await?;
    let website = asked_website(&websites, request.header("host"), asked.site.as_deref());
    let key = Progress::key(&form);
    let mut progress: Progress = session.get(&key).unwrap_or_default();

    // Sending again after the form was sent starts it anew.
    if progress.sent {
        progress = Progress::default();
    }

    if form.closed().await?.is_none() {
        let answers: Map<String, Value> = sent.data.clone().unwrap_or_default().into_iter().collect();
        // A page can be sent again, but none can be skipped.
        let step = sent.step.unwrap_or(progress.step).min(progress.step);

        if sent.fax.as_deref().is_some_and(|fax| !fax.is_empty()) {
            // A bot is told what a person would be told, and nothing is kept.
            progress = Progress {
                sent: true,
                ..Progress::default()
            };
        } else if sent.back.is_some() {
            progress.step = step.saturating_sub(1);
            progress.errors.clear();
        } else {
            progress = advance(&form, website, progress, step, &answers).await?;
        }

        session.put(&key, &progress);
    }

    if request.header("x-form").is_some() {
        return alone(&form, website, &session, progress).await;
    }

    Ok(match form.redirect.as_deref().filter(|_| progress.sent) {
        Some(address) => {
            session.forget(&key);

            Redirect::to(address).into_response()
        }
        None => Redirect::to(format!("/forms/{}?site={}", form.handle, website.handle)).into_response(),
    })
}

/// Checks a page's answers and says where the visitor stands afterward.
async fn advance(
    form: &Form,
    website: &Website,
    mut progress: Progress,
    step: usize,
    answers: &Map<String, Value>,
) -> laravel::Result<Progress> {
    let errors = form.answer(step, answers, &mut progress.answers);

    progress.step = step;
    progress.errors = messages(&errors);

    if !errors.is_empty() {
        return Ok(progress);
    }

    if let Some(next) = form.step_after(step) {
        progress.step = next;

        return Ok(progress);
    }

    match form.complete(&progress.answers) {
        Ok(data) => {
            form_pages::accept(form, &website.handle, website.locale(), data).await?;

            Ok(Progress {
                sent: true,
                ..Progress::default()
            })
        }
        // An answer of an earlier page no longer holds, so the visitor goes back to it.
        Err(errors) => {
            progress.errors = messages(&errors);
            progress.step = form
                .steps()
                .iter()
                .position(|fields| {
                    fields
                        .iter()
                        .any(|field| field.kind != FieldType::Section && progress.errors.contains_key(&field.handle))
                })
                .unwrap_or_default();

            Ok(progress)
        }
    }
}

/// The first message of each field, by the field's handle.
fn messages(errors: &laravel::validation::InvalidInput) -> std::collections::BTreeMap<String, String> {
    errors
        .errors()
        .iter()
        .filter_map(|(path, messages)| Some((path.strip_prefix("data.")?.to_owned(), messages.first()?.clone())))
        .collect()
}
