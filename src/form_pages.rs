//! A form as the site shows it: one page of questions at a time, with what the visitor has
//! answered so far. The template `site._form` draws it, on a page of its own at `/forms/{handle}`
//! or wherever a template calls `form("handle")`.

use std::collections::BTreeMap;

use laravel::mail;
use laravel::model::create;
use laravel::view::minijinja::value::Value as Shown;
use laravel::view::minijinja::{Error, ErrorKind, State};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::content::{Field, FieldType, STARS};
use crate::forms::{Closed, Form};
use crate::jobs::PostToWebhook;
use crate::locale;
use crate::mail::{FormConfirmation, FormNotification};
use crate::models::FormSubmission;
use crate::{captcha, form_uploads};

/// The name the message about a CAPTCHA that wasn't passed is kept under, next to the fields' messages.
pub const CAPTCHA: &str = "_captcha";

/// The template that draws a form.
pub const TEMPLATE: &str = "site._form";

/// How far a visitor has come with a form, kept in their session between its pages.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    /// The page the visitor is on, starting at 0.
    pub step: usize,
    pub answers: Map<String, Value>,
    /// What has to be corrected on the page, as translation keys by field handle.
    #[serde(default)]
    pub errors: BTreeMap<String, String>,
    /// Whether the answers were sent. The form then shows its message once.
    #[serde(default)]
    pub sent: bool,
}

impl Progress {
    /// Where a visitor's session keeps their progress with a form.
    pub fn key(form: &Form) -> String {
        format!("forms.{}", form.handle)
    }
}

/// Where a form is shown, which a template can't ask a request for.
pub struct Place<'a> {
    /// The handle of the website.
    pub site: &'a str,
    pub locale: &'a str,
    /// Whether the page is drawn for this visitor alone. A page that may be kept in the cache
    /// shows the same to everyone, so it holds nothing of a session.
    pub live: bool,
}

/// Everything the template is given to draw a form.
pub fn shown(form: &Form, place: &Place<'_>, progress: &Progress, closed: Option<Closed>) -> Value {
    let locale = place.locale;
    let steps = form.steps();
    let step = progress.step.min(steps.len() - 1);
    let address = format!("/forms/{}?site={}", form.handle, place.site);

    // A field that earlier pages' answers hide isn't drawn at all. One that depends on an answer
    // of this page is drawn with its condition, so the page can show and hide it as it's filled in.
    let on_this_page: Vec<&str> = steps[step].iter().map(|field| field.handle.as_str()).collect();
    let fields: Vec<Value> = steps[step]
        .iter()
        .filter(|field| {
            field.show_if.as_ref().is_none_or(|condition| {
                on_this_page.contains(&condition.field.as_str()) || condition.holds(&progress.answers)
            })
        })
        .map(|field| shown_field(form, field, progress, locale))
        .collect();

    let text = |label: Option<&crate::content::Label>, fallback: &str| {
        label.map_or_else(|| locale::translate(locale, fallback), |label| label.in_locale(locale))
    };

    json!({
        "handle": form.handle,
        "title": form.title.in_locale(locale),
        "url": address,
        "live": place.live,
        "closed": closed.map(|closed| match closed {
            Closed::Over => locale::translate(locale, "forms.closed.over"),
            Closed::Full => locale::translate(locale, "forms.closed.full"),
        }),
        "sent": progress.sent,
        "message": text(form.success.as_ref(), "forms.sent"),
        "has_errors": !progress.errors.is_empty(),
        "step": step + 1,
        "steps": steps.len(),
        "step_title": form.pages.get(step).map(|page| page.title.in_locale(locale)),
        // How much of the form lies behind the visitor, in percent.
        "progress": step * 100 / steps.len(),
        "first": step == 0,
        "last": step + 1 == steps.len(),
        "submit": text(form.submit.as_ref(), "forms.submit"),
        "fields": fields,
        // A form that takes files has to be sent in the way browsers send files.
        "uploads": form.has_uploads(),
        // The challenge stands on the last page, right before the form is sent.
        "captcha": captcha::widget()
            .filter(|_| form.captcha && step + 1 == steps.len())
            .map(|mut widget| {
                widget["error"] = json!(progress.errors.get(CAPTCHA).map(|key| locale::translate(locale, key)));
                widget
            }),
    })
}

fn shown_field(form: &Form, field: &Field, progress: &Progress, locale: &str) -> Value {
    let answer = progress.answers.get(&field.handle);
    let chosen = |value: &str| match answer {
        Some(Value::String(one)) => one == value,
        Some(Value::Array(several)) => several.iter().any(|choice| choice == value),
        _ => false,
    };
    let options: Vec<Value> = field
        .options
        .iter()
        .map(|(value, label)| json!({ "value": value, "label": label.in_locale(locale), "chosen": chosen(value) }))
        .collect();
    let stars: Vec<Value> = (1..=STARS)
        .filter(|_| field.kind == FieldType::Rating)
        .map(|star| json!({ "value": star, "chosen": answer.and_then(Value::as_u64) == Some(star) }))
        .collect();

    json!({
        "handle": field.handle,
        "id": format!("{}-{}", form.handle, field.handle),
        "name": format!("data[{}]", field.handle),
        "type": field.kind,
        "label": field.label_in(locale),
        "instructions": field.instructions.as_ref().map(|text| text.in_locale(locale)),
        "required": field.required,
        "width": field.width,
        "options": options,
        "stars": stars,
        "value": match answer {
            Some(Value::String(text)) => json!(text),
            Some(Value::Number(number)) => json!(number.to_string()),
            Some(Value::Bool(on)) => json!(on),
            _ => json!(""),
        },
        // A file that was sent on an earlier try is kept, since a browser can't fill the input in again.
        "file": answer.filter(|answer| form_uploads::is_kept(answer)).map(form_uploads::described),
        "accept": (field.kind == FieldType::Upload)
            .then(|| form_uploads::EXTENSIONS.map(|extension| format!(".{extension}")).join(",")),
        "max_megabytes": form_uploads::max_megabytes(),
        "error": progress.errors.get(&field.handle).map(|key| locale::translate(locale, key)),
        "show_if": field.show_if,
    })
}

/// The `form()` function of templates: the form with this handle, ready to be filled in.
///
/// The page it's on may be kept in the cache, so the form starts empty for everyone; the
/// site's script and the form's own page take it from there.
pub fn for_template(state: &State, handle: String) -> Result<Shown, Error> {
    let Some(form) = Form::find_now(&handle) else {
        return Ok(Shown::from_safe_string(String::new()));
    };

    let site = state.lookup("site");
    let about_site = |name: &str| {
        site.as_ref()
            .and_then(|site| site.get_attr(name).ok())
            .and_then(|value| value.as_str().map(str::to_owned))
    };
    let lang = about_site("locale").unwrap_or_default();
    let place = Place {
        site: &about_site("handle").unwrap_or_else(|| crate::websites::DEFAULT.to_owned()),
        locale: locale::supported(&lang).unwrap_or(locale::DEFAULT),
        live: false,
    };

    // Whether the form is still open is asked when someone sends it, since a page in the cache
    // would go on saying what was true when it was drawn.
    let data = json!({ "form": shown(&form, &place, &Progress::default(), None), "site": site });

    let html = laravel::view::view(TEMPLATE, &data)
        .render()
        .map_err(|problem| Error::new(ErrorKind::InvalidOperation, problem.to_string()))?
        .into_string();

    Ok(Shown::from_safe_string(html))
}

/// Takes a finished submission: keeps it, and tells whoever the form says should know.
pub async fn accept(form: &Form, site: &str, locale: &str, data: Map<String, Value>) -> laravel::Result<()> {
    let answers = form.summary(&data, locale);
    let title = form.title.in_locale(locale);
    let own_address = |handle: &str| {
        data.get(handle)
            .and_then(Value::as_str)
            .filter(|address| !address.is_empty())
            .map(str::to_owned)
    };

    if form.store {
        create!(FormSubmission {
            form: &form.handle,
            site: site,
            data: Value::Object(data.clone()),
        })
        .await?;
    }

    if !form.notify.is_empty() {
        // A reply goes to the visitor, when the form asks for their address.
        let reply_to = form
            .questions()
            .filter(|field| field.kind == FieldType::Email)
            .find_map(|field| own_address(&field.handle));

        mail::to(form.notify.clone())
            .queue(FormNotification {
                subject: locale::translate(locale, "mail.form.subject").replace(":form", &title),
                locale: locale.to_owned(),
                form: title.clone(),
                answers: answers.clone(),
                reply_to,
            })
            .await?;
    }

    if let Some(confirmation) = &form.confirmation
        && let Some(address) = own_address(&confirmation.field)
    {
        let subject = confirmation.subject.as_ref().map_or_else(
            || locale::translate(locale, "mail.form.confirmation.subject").replace(":form", &title),
            |subject| subject.in_locale(locale),
        );
        let mut text = confirmation.text.as_ref().map_or_else(
            || locale::translate(locale, "mail.form.confirmation.text"),
            |text| text.in_locale(locale),
        );

        for answer in &answers {
            text = text.replace(&format!("{{{}}}", answer.handle), &answer.value);
        }

        mail::to(address)
            .queue(FormConfirmation {
                subject,
                locale: locale.to_owned(),
                paragraphs: text
                    .split("\n\n")
                    .map(str::trim)
                    .filter(|paragraph| !paragraph.is_empty())
                    .map(str::to_owned)
                    .collect(),
            })
            .await?;
    }

    if let Some(url) = &form.webhook {
        PostToWebhook {
            url: url.clone(),
            submission: json!({
                "form": form.handle,
                "site": site,
                "submitted_at": laravel::now().timestamp().to_string(),
                "data": data
                    .iter()
                    .map(|(handle, answer)| (handle.clone(), form_uploads::described(answer)))
                    .collect::<Map<String, Value>>(),
            }),
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
