//! Forms that visitors of the site fill in, such as a contact form. Each one is defined in
//! `content/forms/{handle}.yaml`; what visitors send is kept in the database.

use std::path::PathBuf;

use laravel::time::civil;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::content::{self, Field, FieldType, Label, Purpose, Tab, is_email};
use crate::models::FormSubmission;

fn yes() -> bool {
    true
}

fn is_yes(value: &bool) -> bool {
    *value
}

/// A form with its questions and what happens with the answers.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Form {
    /// The file's name without `.yaml`, which is also the form's name in addresses and templates.
    #[serde(skip)]
    pub handle: String,
    pub title: Label,
    /// The questions of a form that asks everything on one page.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The pages of a form that asks its questions step by step. A form has either `fields` or `pages`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pages: Vec<Tab>,
    /// What the button that sends the form says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit: Option<Label>,
    /// What visitors read once their answers were sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<Label>,
    /// Where visitors are taken once their answers were sent, instead of reading a message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
    /// Whether what visitors send is kept for the admin to read.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub store: bool,
    /// The addresses that are told about every submission.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notify: Vec<String>,
    /// The email that the person who filled in the form gets.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confirmation: Option<Confirmation>,
    /// An address that every submission is posted to as JSON.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<String>,
    /// How many submissions the form takes before it closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_submissions: Option<u32>,
    /// The last day the form takes submissions, such as `2026-12-24`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closes_on: Option<civil::Date>,
    /// Whether visitors prove they're people before the form is sent, once a CAPTCHA is set up.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub captcha: bool,
}

/// The email that confirms a submission to the person who sent it.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Confirmation {
    /// The handle of the email field that holds the person's address.
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<Label>,
    /// The email's text. `{handle}` stands for the answer to that field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<Label>,
}

/// Why a form takes no submissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closed {
    /// Its last day has passed.
    Over,
    /// It has as many submissions as it takes.
    Full,
}

impl Form {
    /// Every form, ordered by handle.
    pub async fn all() -> laravel::Result<Vec<Self>> {
        let mut handles = Vec::new();

        // A site without a forms folder simply has no forms yet.
        if let Ok(mut files) = tokio::fs::read_dir(directory()).await {
            while let Some(file) = files.next_entry().await? {
                let path = file.path();

                if path.extension().is_some_and(|extension| extension == "yaml")
                    && let Some(handle) = path.file_stem().and_then(|stem| stem.to_str())
                {
                    handles.push(handle.to_owned());
                }
            }
        }

        handles.sort();

        let mut forms = Vec::with_capacity(handles.len());

        for handle in handles {
            forms.extend(Self::find(&handle).await?);
        }

        Ok(forms)
    }

    /// Whether a name can be a form's handle, which is part of its address.
    pub fn is_handle(handle: &str) -> bool {
        handle.starts_with(|c: char| c.is_ascii_lowercase())
            && handle
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    }

    pub async fn find(handle: &str) -> laravel::Result<Option<Self>> {
        // Handles come from URLs, so anything that could leave the forms folder is no form.
        if !Self::is_handle(handle) {
            return Ok(None);
        }

        let path = directory().join(format!("{handle}.yaml"));

        let Ok(yaml) = tokio::fs::read_to_string(&path).await else {
            return Ok(None);
        };

        Self::parse(handle, &yaml)
            .map(Some)
            .map_err(|problem| laravel::Error::msg(format!("`{}` isn't a valid form: {problem}", path.display())))
    }

    /// The form a template asks for while it's drawn, which can't wait for a file to be read.
    pub fn find_now(handle: &str) -> Option<Self> {
        if !Self::is_handle(handle) {
            return None;
        }

        let yaml = std::fs::read_to_string(directory().join(format!("{handle}.yaml"))).ok()?;

        Self::parse(handle, &yaml).ok()
    }

    /// The forms an editor can put on a page, each with its handle as `value` and its name as `label`.
    ///
    /// Read without waiting, because the entry form asks for them while it's described.
    pub fn choices(locale: &str) -> Vec<Value> {
        let mut handles: Vec<String> = std::fs::read_dir(directory())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|file| {
                let path = file.path();

                (path.extension()? == "yaml").then(|| path.file_stem()?.to_str().map(str::to_owned))?
            })
            .collect();

        handles.sort();

        handles
            .iter()
            .filter_map(|handle| Self::find_now(handle))
            .map(|form| serde_json::json!({ "value": form.handle, "label": form.title.in_locale(locale) }))
            .collect()
    }

    /// Writes the form to its YAML file, creating the forms folder if needed.
    pub async fn save(&self) -> laravel::Result<()> {
        self.check().map_err(laravel::Error::msg)?;

        let yaml = serde_norway::to_string(self).map_err(|error| laravel::Error::msg(error.to_string()))?;
        let directory = directory();
        let path = directory.join(format!("{}.yaml", self.handle));
        // Writing next to the file and renaming keeps a half-written file from ever being read.
        let draft = directory.join(format!(".{}.yaml.tmp", self.handle));

        tokio::fs::create_dir_all(&directory).await?;
        tokio::fs::write(&draft, yaml).await?;
        tokio::fs::rename(&draft, &path).await?;

        Ok(())
    }

    /// Removes the form's file and everything visitors sent through it.
    pub async fn delete(self) -> laravel::Result<()> {
        FormSubmission::query()
            .filter(FormSubmission::form.eq(&self.handle))
            .delete()
            .await?;

        crate::form_uploads::forget_form(&self.handle).await?;
        tokio::fs::remove_file(directory().join(format!("{}.yaml", self.handle))).await?;

        Ok(())
    }

    /// Reads a form from the contents of its YAML file, or says what's wrong with it.
    pub fn parse(handle: &str, yaml: &str) -> Result<Self, String> {
        let mut form: Self = serde_norway::from_str(yaml).map_err(|error| error.to_string())?;

        form.handle = handle.to_owned();
        form.check()?;

        Ok(form)
    }

    /// The form's pages in order, each with its questions. A form without pages has one.
    pub fn steps(&self) -> Vec<&[Field]> {
        if self.pages.is_empty() {
            vec![&self.fields]
        } else {
            self.pages.iter().map(|page| page.fields.as_slice()).collect()
        }
    }

    /// Every field of the form, across all pages, in the order visitors meet them.
    pub fn all_fields(&self) -> impl Iterator<Item = &Field> {
        self.fields
            .iter()
            .chain(self.pages.iter().flat_map(|page| page.fields.iter()))
    }

    /// The questions that are answered, which leaves out headings.
    pub fn questions(&self) -> impl Iterator<Item = &Field> {
        self.all_fields().filter(|field| field.kind != FieldType::Section)
    }

    fn check(&self) -> Result<(), String> {
        if !self.fields.is_empty() && !self.pages.is_empty() {
            return Err("a form has either `fields` or `pages`, not both".to_owned());
        }

        let fields: Vec<&Field> = self.all_fields().collect();

        content::check_fields(&fields, true, &[], Purpose::Form)?;

        if let Some(address) = self.notify.iter().find(|address| !is_email(address)) {
            return Err(format!("`{address}` under `notify` isn't an email address"));
        }

        if let Some(confirmation) = &self.confirmation
            && !self.is_email_field(&confirmation.field)
        {
            return Err(format!(
                "the confirmation needs an email field, which `{}` isn't",
                confirmation.field
            ));
        }

        if !self.store && self.has_uploads() {
            return Err("a form that takes files has to keep its submissions".to_owned());
        }

        if self.webhook.as_deref().is_some_and(|url| !is_web_address(url)) {
            return Err("`webhook` must be an address that starts with `https://` or `http://`".to_owned());
        }

        if self
            .redirect
            .as_deref()
            .is_some_and(|url| !is_web_address(url) && !is_path(url))
        {
            return Err("`redirect` must be a path such as `/thanks` or a full address".to_owned());
        }

        Ok(())
    }

    /// Whether the form asks for a file.
    pub fn has_uploads(&self) -> bool {
        self.all_fields().any(|field| field.kind == FieldType::Upload)
    }

    pub fn is_email_field(&self, handle: &str) -> bool {
        self.all_fields()
            .any(|field| field.handle == handle && field.kind == FieldType::Email)
    }

    /// Checks what a visitor sent for one page and adds it to the answers given so far.
    ///
    /// A field that the answers hide is left out, along with anything it was answered before.
    /// Errors are keyed by `data.{handle}` and carry translation keys.
    pub fn answer(&self, step: usize, sent: &Map<String, Value>, answers: &mut Map<String, Value>) -> InvalidInput {
        let mut errors = InvalidInput::new();
        let steps = self.steps();

        for field in steps.get(step).copied().unwrap_or_default() {
            if field.kind == FieldType::Section {
                continue;
            }

            if field
                .show_if
                .as_ref()
                .is_some_and(|condition| !condition.holds(answers))
            {
                answers.remove(&field.handle);
                continue;
            }

            match field.clean(sent.get(&field.handle)) {
                Ok(value) => {
                    answers.insert(field.handle.clone(), value);
                }
                Err(message) => {
                    // What was typed stays, so the page can show it again next to the message.
                    answers.extend(
                        sent.get(&field.handle)
                            .map(|value| (field.handle.clone(), value.clone())),
                    );
                    errors.add(format!("data.{}", field.handle), message);
                }
            }
        }

        errors
    }

    /// Checks the answers of every page once more and returns what a submission holds.
    pub fn complete(&self, answers: &Map<String, Value>) -> Result<Map<String, Value>, InvalidInput> {
        let mut data = Map::new();
        let mut errors = InvalidInput::new();

        for step in 0..self.steps().len() {
            for (path, messages) in self.answer(step, answers, &mut data).errors() {
                for message in messages {
                    errors.add(path, message);
                }
            }
        }

        if errors.is_empty() { Ok(data) } else { Err(errors) }
    }

    /// The first page a visitor still has to look at after `step`, if any is left.
    pub fn step_after(&self, step: usize) -> Option<usize> {
        (step + 1 < self.steps().len()).then_some(step + 1)
    }

    /// Why the form takes no submissions right now, if it doesn't.
    pub async fn closed(&self) -> laravel::Result<Option<Closed>> {
        if self.closes_on.is_some_and(|last| laravel::now().date() > last) {
            return Ok(Some(Closed::Over));
        }

        if let Some(max) = self.max_submissions {
            let count = FormSubmission::query()
                .filter(FormSubmission::form.eq(&self.handle))
                .count()
                .await?;

            if count >= u64::from(max) {
                return Ok(Some(Closed::Full));
            }
        }

        Ok(None)
    }

    /// An answer as people read it: an option's text instead of its stored value, and so on.
    pub fn readable(field: &Field, answer: Option<&Value>, locale: &str) -> String {
        let option = |value: &str| {
            field
                .options
                .get(value)
                .map_or_else(|| value.to_owned(), |label| label.in_locale(locale))
        };

        match answer {
            Some(Value::String(text)) if field.kind.has_options() => option(text),
            Some(Value::String(text)) => text.clone(),
            Some(Value::Array(values)) => values
                .iter()
                .filter_map(Value::as_str)
                .map(option)
                .collect::<Vec<_>>()
                .join(", "),
            Some(Value::Object(file)) => file.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
            Some(Value::Bool(on)) => crate::locale::translate(locale, if *on { "forms.yes" } else { "forms.no" }),
            Some(Value::Number(number)) if field.kind == FieldType::Rating => {
                format!("{number} / {}", content::STARS)
            }
            Some(Value::Number(number)) => number.to_string(),
            _ => String::new(),
        }
    }

    /// The questions with their answers as people read them, in the form's order.
    pub fn summary(&self, data: &Map<String, Value>, locale: &str) -> Vec<Answer> {
        self.questions()
            .filter(|field| data.contains_key(&field.handle))
            .map(|field| Answer {
                handle: field.handle.clone(),
                label: field.label_in(locale),
                value: Self::readable(field, data.get(&field.handle), locale),
                file: data.get(&field.handle).is_some_and(crate::form_uploads::is_kept),
            })
            .collect()
    }

    /// The form as its editor in the admin needs it, with every text in every locale.
    pub fn for_editing(&self) -> Value {
        let texts = |label: Option<&Label>| label.map_or_else(|| Label::Plain(String::new()).texts(), Label::texts);

        serde_json::json!({
            "handle": self.handle,
            "title": self.title.texts(),
            "tabs": content::tabs_for_editing(&self.fields, &self.pages),
            "submit": texts(self.submit.as_ref()),
            "success": texts(self.success.as_ref()),
            "redirect": self.redirect,
            "store": self.store,
            "notify": self.notify.join(", "),
            "confirmation": {
                "field": self.confirmation.as_ref().map(|confirmation| confirmation.field.clone()),
                "subject": texts(self.confirmation.as_ref().and_then(|confirmation| confirmation.subject.as_ref())),
                "text": texts(self.confirmation.as_ref().and_then(|confirmation| confirmation.text.as_ref())),
            },
            "webhook": self.webhook,
            "max_submissions": self.max_submissions,
            "closes_on": self.closes_on,
            "captcha": self.captcha,
        })
    }
}

/// One question of a submission with its answer, as people read it.
#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub handle: String,
    pub label: String,
    pub value: String,
    /// Whether the answer is a file, which the admin offers to download.
    pub file: bool,
}

/// Whether a text is an address on the web.
pub fn is_web_address(url: &str) -> bool {
    ["https://", "http://"]
        .iter()
        .any(|scheme| url.strip_prefix(scheme).is_some_and(|rest| !rest.is_empty()))
        && !url.contains(char::is_whitespace)
}

/// Whether a text is a path on the site, such as `/thanks`.
pub fn is_path(url: &str) -> bool {
    url.starts_with('/') && !url.starts_with("//") && !url.contains(char::is_whitespace)
}

fn directory() -> PathBuf {
    content::folder("forms")
}
