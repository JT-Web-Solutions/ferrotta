use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil;
use laravel::validation::InvalidInput;
use serde::Serialize;

use super::collections::{TabInput, Texts, build_tabs, filled, single_page_as_fields};
use crate::captcha;
use crate::content::{Label, Purpose, is_email};
use crate::forms::{Confirmation, Form, is_path, is_web_address};
use crate::locale;
use crate::models::FormSubmission;
use crate::websites::Workspace;

/// The most addresses a form tells about a submission.
const MAX_RECIPIENTS: usize = 10;

/// Every value is optional here so that one submission reports all of its problems at once.
#[laravel::input]
#[validate(authenticated)]
pub struct NewForm {
    handle: Option<String>,
    title: Option<Texts>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveForm {
    title: Option<Texts>,
    /// The form's pages, which the editor shares with the tabs of a collection.
    tabs: Option<Vec<TabInput>>,
    submit: Option<Texts>,
    success: Option<Texts>,
    redirect: Option<String>,
    store: Option<bool>,
    /// The addresses to tell, separated by commas or line breaks.
    notify: Option<String>,
    confirmation: Option<ConfirmationInput>,
    webhook: Option<String>,
    max_submissions: Option<u32>,
    closes_on: Option<String>,
    captcha: Option<bool>,
}

#[laravel::input]
pub struct ConfirmationInput {
    field: Option<String>,
    subject: Option<Texts>,
    text: Option<Texts>,
}

#[derive(Serialize)]
struct Summary {
    handle: String,
    title: String,
    fields: usize,
    pages: usize,
    submissions: u64,
}

pub async fn index(request: Request) -> laravel::Result<Page> {
    let locale = locale::resolve(&request);
    let workspace = Workspace::of(&request).await?;
    let website = workspace.current()?;
    let mut forms = Vec::new();

    for form in Form::all().await? {
        forms.push(Summary {
            title: form.title.in_locale(locale),
            fields: form.questions().count(),
            pages: form.steps().len(),
            submissions: FormSubmission::query()
                .filter(FormSubmission::form.eq(&form.handle))
                .filter(FormSubmission::site.eq(&website.handle))
                .count()
                .await?,
            handle: form.handle,
        });
    }

    Ok(inertia::render("Admin/Forms/Index", props! { forms => forms }))
}

pub async fn create() -> Page {
    inertia::render("Admin/Forms/Create", props! {})
}

pub async fn store(form: Valid<NewForm>) -> laravel::Result<Redirect> {
    let mut errors = InvalidInput::new();
    let handle = form.handle.as_deref().unwrap_or_default().trim().to_owned();

    if handle.is_empty() {
        errors.add("handle", "validation.required");
    } else if handle.len() > 64 || !Form::is_handle(&handle) {
        errors.add("handle", "validation.form_handle");
    } else if Form::find(&handle).await.is_ok_and(|found| found.is_some()) {
        errors.add("handle", "validation.form_taken");
    }

    let title = required_title(form.title.as_ref(), &mut errors);

    if !errors.is_empty() {
        return Err(errors.into());
    }

    let form = Form {
        handle,
        title,
        fields: Vec::new(),
        pages: Vec::new(),
        submit: None,
        success: None,
        redirect: None,
        store: true,
        notify: Vec::new(),
        confirmation: None,
        webhook: None,
        max_submissions: None,
        closes_on: None,
        captcha: false,
    };

    form.save().await?;

    Ok(redirect!(edit, form.handle).with("status", "forms.created"))
}

/// Shows a form's questions and what happens with the answers.
pub async fn edit(Params(form): Params<String>) -> laravel::Result<Page> {
    let form = Form::find(&form).await?.or_abort(404)?;

    Ok(inertia::render(
        "Admin/Forms/Edit",
        // Whether a CAPTCHA is set up in `.env`, so the editor can say when the switch does nothing.
        props! { form => form.for_editing(), captcha_ready => captcha::is_ready() },
    ))
}

pub async fn update(Params(form): Params<String>, sent: Valid<SaveForm>) -> laravel::Result<Redirect> {
    let mut form = Form::find(&form).await?.or_abort(404)?;
    let mut errors = InvalidInput::new();

    form.title = required_title(sent.title.as_ref(), &mut errors);
    (form.fields, form.pages) = single_page_as_fields(build_tabs(
        sent.tabs.as_deref().unwrap_or_default(),
        Purpose::Form,
        &mut errors,
    ));
    form.submit = sent.submit.as_ref().and_then(Label::from_texts);
    form.success = sent.success.as_ref().and_then(Label::from_texts);
    form.store = sent.store.unwrap_or(true);
    form.captcha = sent.captcha.unwrap_or(false);

    form.redirect = given(sent.redirect.as_deref());
    if form
        .redirect
        .as_deref()
        .is_some_and(|address| !is_path(address) && !is_web_address(address))
    {
        errors.add("redirect", "validation.form_redirect");
    }

    form.notify = sent
        .notify
        .as_deref()
        .unwrap_or_default()
        .split([',', ';', '\n', ' '])
        .map(str::trim)
        .filter(|address| !address.is_empty())
        .map(str::to_owned)
        .collect();
    if form.notify.len() > MAX_RECIPIENTS || form.notify.iter().any(|address| !is_email(address)) {
        errors.add("notify", "validation.form_notify");
    }

    form.webhook = given(sent.webhook.as_deref());
    if form.webhook.as_deref().is_some_and(|address| !is_web_address(address)) {
        errors.add("webhook", "validation.form_webhook");
    }

    form.confirmation = sent.confirmation.as_ref().and_then(|confirmation| {
        Some(Confirmation {
            field: given(confirmation.field.as_deref())?,
            subject: confirmation.subject.as_ref().and_then(Label::from_texts),
            text: confirmation.text.as_ref().and_then(Label::from_texts),
        })
    });
    if let Some(confirmation) = &form.confirmation
        && !form.is_email_field(&confirmation.field)
    {
        errors.add("confirmation.field", "validation.form_confirmation_field");
    }

    form.max_submissions = sent.max_submissions;
    if form.max_submissions == Some(0) {
        errors.add("max_submissions", "validation.invalid");
    }

    form.closes_on = None;
    if let Some(day) = given(sent.closes_on.as_deref()) {
        match day.parse::<civil::Date>() {
            Ok(day) => form.closes_on = Some(day),
            Err(_) => {
                errors.add("closes_on", "validation.date");
            }
        }
    }

    // A file has no other place than the submission it came with.
    if !form.store && form.has_uploads() {
        errors.add("store", "validation.form_upload_needs_store");
    } else if !form.store && form.notify.is_empty() && form.webhook.is_none() {
        // Answers that are neither kept nor passed on would be lost without anyone noticing.
        errors.add("store", "validation.form_keeps_nothing");
    }

    if !errors.is_empty() {
        return Err(errors.into());
    }

    form.save().await?;

    Ok(Redirect::back().with("status", "forms.updated"))
}

pub async fn destroy(Params(form): Params<String>) -> laravel::Result<Redirect> {
    Form::find(&form).await?.or_abort(404)?.delete().await?;

    Ok(redirect!(index).with("status", "forms.deleted"))
}

fn required_title(title: Option<&Texts>, errors: &mut InvalidInput) -> Label {
    if title.is_none_or(|title| filled(title, locale::DEFAULT).is_none()) {
        errors.add(format!("title.{}", locale::DEFAULT), "validation.required");
    }

    title
        .and_then(Label::from_texts)
        .unwrap_or_else(|| Label::Plain(String::new()))
}

/// A text that was filled in, without the space around it.
fn given(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}
