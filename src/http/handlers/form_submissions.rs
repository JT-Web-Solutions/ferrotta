use std::collections::{BTreeMap, HashMap};

use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Map, Value};

use super::forms::{alone, asked_website};
use crate::content::FieldType;
use crate::form_pages::{self, CAPTCHA, Progress};
use crate::forms::Form;
use crate::websites::Website;
use crate::{captcha, form_uploads};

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
    /// The files of the page's upload fields, by field handle.
    files: Option<HashMap<String, UploadedFile>>,
    /// What the CAPTCHA handed the page once the visitor passed it.
    captcha: Option<String>,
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
        let mut answers: Map<String, Value> = sent.data.clone().unwrap_or_default().into_iter().collect();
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
            let refused = take_files(&form, step, sent.files.as_ref(), &progress, &mut answers).await?;
            let page = Page {
                step,
                answers: &answers,
                refused,
                captcha: sent.captcha.as_deref(),
            };

            progress = advance(&form, website, progress, page).await?;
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

/// One page of a form as a visitor sent it.
struct Page<'a> {
    step: usize,
    answers: &'a Map<String, Value>,
    /// Why files of the page weren't taken, by field handle.
    refused: BTreeMap<String, String>,
    captcha: Option<&'a str>,
}

/// Keeps the files that were sent for a page's upload fields and puts them among its answers.
/// Answers with the fields whose file wasn't taken, and why.
///
/// Whatever else was sent under an upload field's name is dropped: only a file the server
/// kept itself can be its answer. A field without a new file keeps the one sent before.
async fn take_files(
    form: &Form,
    step: usize,
    files: Option<&HashMap<String, UploadedFile>>,
    progress: &Progress,
    answers: &mut Map<String, Value>,
) -> laravel::Result<BTreeMap<String, String>> {
    let mut refused = BTreeMap::new();
    let steps = form.steps();
    let uploads = steps
        .get(step)
        .copied()
        .unwrap_or_default()
        .iter()
        .filter(|field| field.kind == FieldType::Upload);

    for field in uploads {
        let before = progress
            .answers
            .get(&field.handle)
            .filter(|answer| form_uploads::is_kept(answer));
        let file = files
            .and_then(|files| files.get(&field.handle))
            .filter(|file| !form_uploads::is_empty(file));

        answers.remove(&field.handle);

        let answer = match file {
            Some(file) => match form_uploads::keep(&form.handle, file).await? {
                Ok(kept) => {
                    if let Some(replaced) = before {
                        form_uploads::forget(replaced).await?;
                    }

                    Some(kept)
                }
                Err(message) => {
                    refused.insert(field.handle.clone(), message.to_owned());
                    before.cloned()
                }
            },
            None => before.cloned(),
        };

        answers.extend(answer.map(|answer| (field.handle.clone(), answer)));
    }

    Ok(refused)
}

/// Checks a page's answers and says where the visitor stands afterward.
async fn advance(form: &Form, website: &Website, mut progress: Progress, page: Page<'_>) -> laravel::Result<Progress> {
    let step = page.step;
    let errors = form.answer(step, page.answers, &mut progress.answers);

    progress.step = step;
    progress.errors = messages(&errors);
    progress.errors.extend(page.refused);

    if !progress.errors.is_empty() {
        return Ok(progress);
    }

    if let Some(next) = form.step_after(step) {
        progress.step = next;

        return Ok(progress);
    }

    // A service that can't be reached lets nobody through, rather than everybody.
    if form.captcha && !captcha::passes(page.captcha).await.unwrap_or(false) {
        progress
            .errors
            .insert(CAPTCHA.to_owned(), "forms.captcha_failed".to_owned());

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
