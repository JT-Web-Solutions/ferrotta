use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::content::Collection;
use app::forms::Form;
use app::mail::{FormConfirmation, FormNotification};
use app::models::Entry;
use app::models::{FormSubmission, User};
use app::websites::Website;
use laravel::http::client::{self, Attachment};
use laravel::testing::prelude::*;
use laravel::{mail, storage};
use serde_json::json;

const SIGNUP: &str = "
title:
  en: Workshop signup
  de: Workshop-Anmeldung
pages:
  - title:
      en: About you
      de: Über dich
    fields:
      - handle: name
        type: text
        required: true
      - handle: email
        type: email
        required: true
      - handle: phone
        type: phone
      - handle: topic
        type: radio
        required: true
        options:
          baking: Baking
          brewing: Brewing
      - handle: beer
        type: text
        required: true
        show_if:
          field: topic
          is: equal
          value: brewing
  - title:
      en: Your wishes
    fields:
      - handle: days
        type: checkboxes
        options:
          sat: Saturday
          sun: Sunday
      - handle: rating
        type: rating
      - handle: message
        type: textarea
      - handle: consent
        type: toggle
        required: true
success:
  en: See you there!
notify:
  - office@example.com
confirmation:
  field: email
  text:
    en: \"Hello {name}, you're in for {topic}.\"
webhook: https://hooks.example.com/signup
";

const CONTACT: &str = "
title: Contact
fields:
  - handle: message
    type: textarea
    required: true
max_submissions: 1
redirect: /thanks
captcha: true
";

const APPLICATION: &str = "
title: Application
pages:
  - title: You
    fields:
      - handle: name
        type: text
        required: true
      - handle: cv
        type: upload
        required: true
      - handle: photo
        type: upload
  - title: Note
    fields:
      - handle: note
        type: textarea
";

const LANDING_PAGES: &str = "
title: Landing pages
route: /landing/{slug}
fields:
  - handle: contact
    type: form
  - handle: content
    type: blocks
    sets:
      - handle: signup
        fields:
          - handle: which
            type: form
";

const OVER: &str = "
title: Raffle
fields:
  - handle: name
    type: text
closes_on: 2020-01-01
";

/// An application whose content folder belongs to one test and holds three forms: a signup in
/// two pages, a contact form that takes one submission, and a raffle that's over. A reader may
/// read what visitors sent, and nothing else.
fn app_with_forms() -> Application {
    configured().create()
}

/// The same application with a CAPTCHA service set up.
fn app_with_captcha() -> Application {
    configured()
        .with_envs([
            ("CAPTCHA_PROVIDER", "turnstile"),
            ("CAPTCHA_SITE_KEY", "site-key"),
            ("CAPTCHA_SECRET", "secret-key"),
        ])
        .create()
}

fn configured() -> laravel::foundation::ApplicationBuilder {
    static NEXT: AtomicU32 = AtomicU32::new(0);

    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "forms-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(folder.join("forms")).unwrap();
    std::fs::write(folder.join("forms/signup.yaml"), SIGNUP).unwrap();
    std::fs::write(folder.join("forms/contact.yaml"), CONTACT).unwrap();
    std::fs::write(folder.join("forms/raffle.yaml"), OVER).unwrap();
    std::fs::create_dir_all(folder.join("collections")).unwrap();
    std::fs::write(folder.join("collections/pages.yaml"), "title: Pages\n").unwrap();
    std::fs::write(folder.join("collections/landing.yaml"), LANDING_PAGES).unwrap();
    std::fs::write(folder.join("forms/application.yaml"), APPLICATION).unwrap();
    std::fs::create_dir_all(folder.join("roles")).unwrap();
    std::fs::write(
        folder.join("roles/reader.yaml"),
        "title: Reader\npermissions:\n  - forms.submissions\n",
    )
    .unwrap();

    app::testing::configure()
        .with_env("CONTENT_PATH", folder.to_str().unwrap())
        .with_views(|views, _| {
            views.namespace("tests", "tests/fixtures/views");
        })
}

#[laravel::test(app = app_with_forms)]
async fn a_form_in_pages_is_filled_in_step_by_step(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let http = client::fake();

    let first = app.get("/forms/signup").await;

    first
        .assert_ok()
        .assert_see("Workshop signup")
        .assert_see("Step 1 of 2")
        .assert_see("About you")
        .assert_see("name=\"data[name]\"")
        .assert_see("data-show-if-field=\"topic\"")
        .assert_dont_see("data[consent]");

    // The page comes back with what was typed and what's wrong with it.
    let wrong = app
        .post("/forms/signup")
        .with_cookies_from(&first)
        .form([
            ("step", "0"),
            ("data[name]", "Ada"),
            ("data[email]", "ada"),
            ("data[phone]", "call me"),
            ("data[topic]", "brewing"),
        ])
        .follow_redirects()
        .await;

    wrong
        .assert_ok()
        .assert_see("Step 1 of 2")
        .assert_see("value=\"Ada\"")
        .assert_see("Enter a valid email address.")
        .assert_see("Enter a valid phone number.")
        .assert_see("This field is required.");

    // A later page can't be sent before the ones in front of it.
    let skipped = app
        .post("/forms/signup")
        .with_cookies_from(&wrong)
        .form([("step", "1"), ("data[consent]", "1")])
        .follow_redirects()
        .await;

    skipped.assert_see("Step 1 of 2");
    assert_eq!(FormSubmission::query().count().await?, 0);

    // The field that a condition hides isn't asked for, and what's sent for it isn't kept.
    let second = app
        .post("/forms/signup")
        .with_cookies_from(&skipped)
        .form([
            ("step", "0"),
            ("data[name]", "Ada"),
            ("data[email]", "ada@example.com"),
            ("data[topic]", "baking"),
            ("data[beer]", "Stout"),
        ])
        .follow_redirects()
        .await;

    second
        .assert_see("Step 2 of 2")
        .assert_see("Your wishes")
        .assert_see("name=\"data[days][]\"");

    let back = app
        .post("/forms/signup")
        .with_cookies_from(&second)
        .form([("step", "1"), ("back", "1")])
        .follow_redirects()
        .await;

    back.assert_see("Step 1 of 2").assert_see("value=\"ada@example.com\"");

    let again = app
        .post("/forms/signup")
        .with_cookies_from(&back)
        .form([
            ("step", "0"),
            ("data[name]", "Ada"),
            ("data[email]", "ada@example.com"),
            ("data[topic]", "baking"),
        ])
        .follow_redirects()
        .await;

    let unticked = app
        .post("/forms/signup")
        .with_cookies_from(&again)
        .form([("step", "1"), ("data[rating]", "9")])
        .follow_redirects()
        .await;

    unticked.assert_see("Please tick this box.");

    let sent = app
        .post("/forms/signup")
        .with_cookies_from(&unticked)
        .form([
            ("step", "1"),
            ("data[days][]", "sat"),
            ("data[days][]", "sun"),
            ("data[rating]", "4"),
            ("data[consent]", "1"),
        ])
        .follow_redirects()
        .await;

    sent.assert_ok()
        .assert_see("See you there!")
        .assert_dont_see("method=\"post\"");

    let submission = FormSubmission::query().first().await?.unwrap();

    assert_eq!(submission.form, "signup");
    assert_eq!(
        submission.data,
        json!({
            "name": "Ada",
            "email": "ada@example.com",
            "phone": "",
            "topic": "baking",
            "days": ["sat", "sun"],
            "rating": 4,
            "message": "",
            "consent": true,
        })
    );

    mail.assert_queued_where::<FormNotification>(|sent| {
        sent.has_to("office@example.com")
            && sent.mailable().reply_to.as_deref() == Some("ada@example.com")
            && sent
                .mailable()
                .answers
                .iter()
                .any(|answer| answer.value == "Saturday, Sunday")
    });
    mail.assert_queued_where::<FormConfirmation>(|sent| {
        sent.has_to("ada@example.com") && sent.mailable().paragraphs == ["Hello Ada, you're in for Baking."]
    });
    http.assert_sent(|request| {
        request.url() == "https://hooks.example.com/signup" && request.data()["data"]["name"] == "Ada"
    });

    // The message shows once; afterward the form starts anew.
    app.get("/forms/signup")
        .with_cookies_from(&sent)
        .await
        .assert_see("Step 1 of 2")
        .assert_dont_see("value=\"Ada\"");

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_bot_that_fills_in_the_hidden_field_is_thanked_and_ignored(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/forms/contact")
        .header("x-form", "fragment")
        .form([("data[message]", "Buy now"), ("fax", "555")])
        .await
        .assert_ok()
        .assert_see("data-form-sent")
        .assert_dont_see("<html");

    assert_eq!(FormSubmission::query().count().await?, 0);
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_form_that_was_open_for_too_long_says_that_it_expired(app: Application) -> laravel::Result<()> {
    app.post("/forms/contact")
        .header("sec-fetch-site", "cross-site")
        .form([("data[name]", "Ada")])
        .await
        .assert_forbidden()
        .assert_see("This page has expired")
        .assert_dont_see("You don't have access");

    assert_eq!(FormSubmission::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_form_closes_after_its_last_day_or_when_it_is_full(app: Application) -> laravel::Result<()> {
    app.get("/forms/raffle")
        .await
        .assert_ok()
        .assert_see("This form is closed.")
        .assert_dont_see("method=\"post\"");

    app.post("/forms/raffle").form([("data[name]", "Ada")]).await;
    assert_eq!(FormSubmission::query().count().await?, 0);

    // Once sent, the visitor is taken to the address the form names.
    app.post("/forms/contact")
        .form([("data[message]", "Hello")])
        .await
        .assert_redirect_to("/thanks");

    app.post("/forms/contact")
        .form([("data[message]", "Hello again")])
        .follow_redirects()
        .await
        .assert_see("take any more submissions");

    assert_eq!(FormSubmission::query().count().await?, 1);

    app.get("/forms/missing").await.assert_not_found();

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_form_is_created_and_its_questions_and_settings_are_checked(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let create = |form: serde_json::Value| {
        app.post("/admin/forms")
            .acting_as(&user)
            .json(form)
            .header("x-inertia", "true")
    };

    create(json!({ "handle": "Not a handle", "title": { "en": "" } }))
        .await
        .assert_invalid_messages(&[
            ("handle", "validation.form_handle"),
            ("title.en", "validation.required"),
        ]);
    create(json!({ "handle": "contact", "title": { "en": "Contact" } }))
        .await
        .assert_invalid_messages(&[("handle", "validation.form_taken")]);
    create(json!({ "handle": "callback", "title": { "en": "Callback", "de": "Rückruf" } }))
        .await
        .assert_session_has("status", "forms.created");

    let save = |form: serde_json::Value| {
        app.put("/admin/forms/callback")
            .acting_as(&user)
            .json(form)
            .header("x-inertia", "true")
    };

    save(json!({
        "title": { "en": "Callback" },
        "tabs": [{ "fields": [
            // A form asks questions; it doesn't hold content.
            { "handle": "text", "type": "richtext" },
            { "handle": "when", "type": "radio", "options": [] },
            // A field can only wait for an answer that comes before it.
            { "handle": "phone", "type": "phone", "show_if": { "field": "later", "is": "equal", "value": "x" } },
            { "handle": "later", "type": "text", "show_if": { "field": "when", "is": "equal" } },
        ] }],
        "store": false,
        "redirect": "thanks",
        "notify": "office@example.com, nobody",
        "webhook": "ftp://example.com",
        "confirmation": { "field": "phone" },
        "max_submissions": 0,
        "closes_on": "tomorrow",
    }))
    .await
    .assert_invalid_messages(&[
        ("tabs.0.fields.0.type", "validation.invalid"),
        ("tabs.0.fields.1.options", "validation.options_required"),
        ("tabs.0.fields.2.show_if.field", "validation.condition_field"),
        ("tabs.0.fields.3.show_if.value", "validation.required"),
        ("redirect", "validation.form_redirect"),
        ("notify", "validation.form_notify"),
        ("webhook", "validation.form_webhook"),
        ("confirmation.field", "validation.form_confirmation_field"),
        ("max_submissions", "validation.invalid"),
        ("closes_on", "validation.date"),
    ]);

    // Answers that are neither kept nor passed on would be lost.
    save(json!({ "title": { "en": "Callback" }, "store": false }))
        .await
        .assert_invalid_messages(&[("store", "validation.form_keeps_nothing")]);

    save(json!({
        "title": { "en": "Callback", "de": "Rückruf" },
        "tabs": [
            { "title": { "en": "You" }, "fields": [
                { "handle": "email", "type": "email", "required": true },
                { "handle": "call", "type": "toggle", "required": true },
            ] },
            { "title": { "en": "When" }, "fields": [
                { "handle": "time", "type": "radio", "options": [
                    { "value": "am", "label": { "en": "Morning" } },
                    { "value": "pm", "label": { "en": "Afternoon" } },
                ], "show_if": { "field": "call", "is": "filled", "value": "ignored" } },
            ] },
        ],
        "submit": { "en": "Call me" },
        "success": { "en": "We'll call." },
        "redirect": " /thanks ",
        "store": false,
        "notify": "office@example.com\nsales@example.com",
        "confirmation": { "field": "email", "text": { "en": "Hello" } },
        "webhook": "https://hooks.example.com/callback",
        "max_submissions": 50,
        "closes_on": "2030-06-30",
    }))
    .await
    .assert_session_has("status", "forms.updated");

    let form = Form::find("callback").await?.unwrap();

    assert_eq!(form.pages.len(), 2);
    assert!(form.pages[0].fields[1].required);
    assert_eq!(form.pages[1].fields[0].show_if.as_ref().unwrap().value, "");
    assert_eq!(form.redirect.as_deref(), Some("/thanks"));
    assert_eq!(form.notify, ["office@example.com", "sales@example.com"]);
    assert_eq!(form.max_submissions, Some(50));
    assert!(!form.store);

    app.get("/admin/forms/callback/edit")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("form.title.de", "Rückruf")
        .equals("form.tabs.1.fields.0.show_if.field", "call")
        .equals("form.confirmation.field", "email")
        .equals("form.closes_on", "2030-06-30")
        .equals("form.notify", "office@example.com, sales@example.com");

    app.get("/admin/forms")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("forms.1.handle", "callback")
        .equals("forms.1.pages", 2)
        .equals("forms.1.fields", 3);

    // Collections and global sets don't get the kinds of field only forms have.
    app.put("/admin/collections/pages")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Pages" },
            "tabs": [{ "fields": [{ "handle": "stars", "type": "rating" }] }],
        }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("tabs.0.fields.0.type", "validation.invalid")]);

    FormSubmission::factory()
        .state(|submission, _| submission.form("callback"))
        .create()
        .await?;

    app.delete("/admin/forms/callback")
        .acting_as(&user)
        .await
        .assert_session_has("status", "forms.deleted");

    assert!(Form::find("callback").await?.is_none());
    assert_eq!(FormSubmission::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn submissions_are_listed_read_exported_and_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let answers = json!({
        "name": "Ada",
        "email": "ada@example.com",
        "topic": "brewing",
        "days": ["sat"],
        "rating": 5,
        "message": "=1+1 said \"hello\"",
        "consent": true,
        "old_question": "Still here",
    });

    let submission = FormSubmission::factory()
        .state(move |submission, _| submission.form("signup").data(answers.clone()))
        .create()
        .await?;

    // What was sent on another website or through another form isn't in this list.
    FormSubmission::factory()
        .state(|submission, _| submission.form("signup").site("english"))
        .create()
        .await?;
    let other = FormSubmission::factory().create().await?;

    app.get("/admin/forms/signup/submissions")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("form.title", "Workshop signup")
        .equals("columns.0", "Name")
        .equals("submissions.total", 1)
        .equals("submissions.data.0.values.1", "ada@example.com");

    app.get(format!("/admin/forms/signup/submissions/{}", submission.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("submission.answers.2.label", "Topic")
        .equals("submission.answers.2.value", "Brewing")
        .equals("submission.answers.4.value", "5 / 5")
        .equals("submission.answers.6.value", "Yes")
        .equals("submission.answers.7.label", "old_question");

    app.get(format!("/admin/forms/signup/submissions/{}", other.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    let export = app.get("/admin/forms/signup/export").acting_as(&user).await;

    export
        .assert_ok()
        .assert_header_contains("content-disposition", "signup.csv")
        .assert_see("\"Sent\",\"Name\",\"Email\"")
        .assert_see("\"Ada\",\"ada@example.com\",\"\",\"Brewing\"")
        // A spreadsheet must not run what a visitor typed.
        .assert_see("\"'=1+1 said \"\"hello\"\"\"");

    app.delete(format!("/admin/forms/signup/submissions/{}", submission.id))
        .acting_as(&user)
        .await
        .assert_session_has("status", "forms.submission_deleted");

    assert_eq!(FormSubmission::query().count().await?, 2);

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_role_needs_permission_to_read_submissions_or_manage_forms(app: Application) -> laravel::Result<()> {
    let reader = User::factory().state(|user, _| user.role("reader")).create().await?;

    app.get("/admin/forms").acting_as(&reader).await.assert_ok();
    app.get("/admin/forms/signup/submissions")
        .acting_as(&reader)
        .await
        .assert_ok();
    app.get("/admin/forms/signup/edit")
        .acting_as(&reader)
        .await
        .assert_forbidden();
    app.delete("/admin/forms/signup")
        .acting_as(&reader)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn a_template_shows_a_form_that_starts_empty_for_everyone(_app: Application) -> laravel::Result<()> {
    let collections = Collection::all().await?;
    let websites = Website::all().await?;
    let page = json!({ "site": { "locale": "de", "handle": "default" } });
    let html = app::lists::draw(&collections, "tests::form", page, &websites[0])
        .await?
        .html;

    assert!(html.contains("data-form=\"signup\""));
    assert!(html.contains("Schritt 1 von 2"));
    assert!(html.contains("Über dich"));
    assert!(html.contains("action=\"/forms/signup?site=default\""));
    // The page may be kept in the cache, so it holds nothing of one visitor's session.
    assert!(!html.contains("_token"));
    // A form that doesn't exist leaves nothing behind.
    assert!(html.contains("<p>after::</p>"));

    Ok(())
}

#[laravel::test(app = app_with_forms)]
async fn an_editor_puts_a_form_on_an_entry_or_into_a_block(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let save = |data: serde_json::Value| {
        app.post("/admin/collections/landing/entries")
            .acting_as(&user)
            .json(json!({ "title": "Workshop", "slug": "workshop", "published": true, "data": data }))
            .header("x-inertia", "true")
    };

    // The entry form offers the forms the site has.
    app.get("/admin/collections/landing/entries/create")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("collection.tabs.0.fields.0.type", "form")
        .equals("collection.tabs.0.fields.0.options.0.value", "application")
        .equals("collection.tabs.0.fields.0.options.3.label", "Workshop signup");

    save(json!({ "contact": "gone", "content": [{ "type": "signup", "which": "../signup" }] }))
        .await
        .assert_invalid_messages(&[
            ("data.contact", "validation.form_missing"),
            ("data.content.0.which", "validation.form_missing"),
        ]);

    save(json!({ "contact": "raffle", "content": [{ "type": "signup", "which": "signup" }] }))
        .await
        .assert_session_has("status", "entries.created");

    // The stock page draws both forms where the fields stand.
    app.get("/landing/workshop")
        .await
        .assert_ok()
        .assert_see("data-form=\"raffle\"")
        .assert_see("data-form=\"signup\"")
        .assert_see("Step 1 of 2");

    let entry = Entry::query().first().await?.unwrap();
    assert_eq!(entry.data["contact"], "raffle");

    // A form can't hold another form.
    app.put("/admin/forms/raffle")
        .acting_as(&user)
        .json(json!({ "title": { "en": "Raffle" }, "tabs": [{ "fields": [{ "handle": "more", "type": "form" }] }] }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("tabs.0.fields.0.type", "validation.invalid")]);

    Ok(())
}

/// How many files visitors sent that are still kept.
async fn kept_files(disk: &storage::Disk) -> laravel::Result<usize> {
    use laravel::stream::TryStreamExt;

    let files: Vec<String> = disk.all_files("form-uploads").try_collect().await?;

    Ok(files.len())
}

#[laravel::test(app = app_with_forms)]
async fn a_visitor_sends_files_that_only_the_admin_reaches(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let user = User::factory().create().await?;
    let pdf = || Attachment::from_data(b"%PDF-1.4 a short one".to_vec(), "../My CV.pdf");

    app.get("/forms/application")
        .await
        .assert_see("enctype=\"multipart/form-data\"")
        .assert_see("name=\"files[cv]\"");

    // A kind of file that isn't taken, and a record of a file that the visitor made up.
    let refused = app
        .post("/forms/application")
        .form([
            ("data[name]", "Ada"),
            ("data[photo][name]", "x.png"),
            ("data[photo][path]", "form-uploads/application/x.png"),
            ("data[photo][size]", "3"),
        ])
        .attach("files[cv]", Attachment::from_data(b"MZ".to_vec(), "setup.exe"))
        .follow_redirects()
        .await;

    refused
        .assert_see("Step 1 of 2")
        .assert_see("This kind of file can't be sent.");
    assert_eq!(kept_files(&disk).await?, 0);

    // The file is kept while another field of the page still has to be corrected.
    let kept = app
        .post("/forms/application")
        .with_cookies_from(&refused)
        .attach("files[cv]", pdf())
        .follow_redirects()
        .await;

    kept.assert_see("Step 1 of 2")
        .assert_see("This field is required.")
        .assert_see("Sent: My CV.pdf.");
    assert_eq!(kept_files(&disk).await?, 1);

    // Sending another file replaces the one before.
    let second = app
        .post("/forms/application")
        .with_cookies_from(&kept)
        .form([("data[name]", "Ada")])
        .attach("files[cv]", pdf())
        .follow_redirects()
        .await;

    second.assert_see("Step 2 of 2");
    assert_eq!(kept_files(&disk).await?, 1);

    app.post("/forms/application")
        .with_cookies_from(&second)
        .form([("step", "1"), ("data[note]", "Hello")])
        .follow_redirects()
        .await
        .assert_see("data-form-sent");

    let submission = FormSubmission::query().first().await?.unwrap();
    let path = submission.data["cv"]["path"].as_str().unwrap().to_owned();

    assert_eq!(submission.data["cv"]["name"], "My CV.pdf");
    assert_eq!(submission.data["photo"], json!(null));
    assert!(path.starts_with("form-uploads/application/"));
    disk.assert_exists(&path).await;

    let page = format!("/admin/forms/application/submissions/{}", submission.id);

    app.get(&page)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("submission.answers.1.value", "My CV.pdf")
        .equals("submission.answers.1.file", true);

    app.get(format!("{page}/files/cv"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header_contains("content-disposition", "My CV.pdf")
        .assert_see("%PDF-1.4");
    app.get(format!("{page}/files/name"))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.get(format!("{page}/files/cv")).await.assert_redirect();

    // A form that takes files has nowhere to put them without its submissions.
    app.put("/admin/forms/application")
        .acting_as(&user)
        .json(json!({
            "title": { "en": "Application" },
            "tabs": [{ "fields": [{ "handle": "cv", "type": "upload" }] }],
            "store": false,
            "notify": "office@example.com",
        }))
        .header("x-inertia", "true")
        .await
        .assert_invalid_messages(&[("store", "validation.form_upload_needs_store")]);

    // The file goes with its submission.
    app.delete(&page).acting_as(&user).await;
    disk.assert_missing(&path).await;

    Ok(())
}

#[laravel::test(app = app_with_captcha)]
async fn a_form_with_a_captcha_is_only_sent_once_the_visitor_passed_it(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("challenges.cloudflare.com/*", |request: &client::Request| {
        json!({ "success": request.data()["secret"] == "secret-key" && request.data()["response"] == "passed" })
    });

    app.get("/forms/contact")
        .await
        .assert_see("data-captcha=\"turnstile\"")
        .assert_see("data-sitekey=\"site-key\"")
        .assert_dont_see("secret-key");

    // The raffle doesn't ask for one.
    app.get("/forms/signup").await.assert_dont_see("data-captcha");

    for token in [None, Some("made-up")] {
        let mut fields = vec![("data[message]", "Hello")];
        fields.extend(token.map(|token| ("captcha", token)));

        app.post("/forms/contact")
            .form(fields)
            .follow_redirects()
            .await
            .assert_see("Please confirm that you're not a robot.")
            .assert_see("Hello");
    }

    assert_eq!(FormSubmission::query().count().await?, 0);

    app.post("/forms/contact")
        .form([("data[message]", "Hello"), ("captcha", "passed")])
        .await
        .assert_redirect_to("/thanks");

    assert_eq!(FormSubmission::query().count().await?, 1);
    http.assert_sent_count(2);

    Ok(())
}
