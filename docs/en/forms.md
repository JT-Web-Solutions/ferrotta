# Forms

Forms let visitors of your site write to you: a contact form, a signup for an event, a survey. You build a form in the admin from questions, put it on a page, and read what visitors sent under **Forms**.

A form can ask its questions on several pages, show a question only after a certain answer, take files, ask for a CAPTCHA, send emails, and pass every submission on to another service.

> [!NOTE]
> What you can do here depends on your role. Reading, exporting, and deleting submissions needs the right **Read submissions**; creating, changing, and deleting forms needs **Manage forms**. The editor role that comes with ferrotta has the first; see [Roles](users.md#roles).

## Create a form

1. Select **Forms** in the sidebar, then **New form**.
2. Enter a **Name** in English, and in German if your site has German pages. Visitors see the name as the heading of the form's own page.
3. Check the **Handle**. ferrotta suggests one from the English name. It's the form's name in templates and in its address, as in `/forms/contact`, so it may only hold lowercase letters, digits, hyphens, and underscores, and starts with a letter. It can't be changed later.
4. Select **Create form**. The form opens with its questions, which you add next.

## Add the questions

1. Select **Forms**, then **Edit form** next to the form.
2. Under **Add a field**, select the kind of question you want.
3. The new field appears at the end of the list with its settings open. Fill them in; see [Field settings](#field-settings).
4. Drag the fields into the order visitors should answer them in.
5. Select **Save**.

Visitors see the changed form as soon as you save.

### Field types

| Type | What visitors see | What is kept |
| --- | --- | --- |
| **Text** | A single-line text box | Text without line breaks |
| **Textarea** | A box for several lines | Text |
| **Email** | A box for an email address. An address that can't be one is turned down | The address |
| **Phone** | A box for a phone number: digits, spaces, and the signs `+ - / ( ) .` | The number, as typed |
| **Number** | A box for a whole or decimal number | A number |
| **Date** | A date picker | A date such as `2026-10-05` |
| **Select** | A dropdown with the options you define | The stored value of the chosen option |
| **Radio buttons** | The same options, all in view, of which one can be chosen | The stored value of the chosen option |
| **Checkboxes** | The same options, of which any number can be chosen | The stored values of the chosen options |
| **Toggle** | A single box to tick, with the label next to it, such as a consent | Yes or no |
| **Rating** | Five stars, of which visitors choose one to five | A number from 1 to 5 |
| **File upload** | A button to choose one file; see [Let visitors send files](#let-visitors-send-files) | The file, where only the admin reaches it |
| **Section** | A heading, with optional text below it, that divides the form | Nothing |

Fields that hold content rather than an answer, such as **Rich text**, **Image**, or **Content blocks**, belong to [collections](collections.md#field-types) and can't be added to a form.

### Field settings

| Setting | What it does |
| --- | --- |
| **Label** | The question, as visitors read it. Enter it in English, and in German for German pages |
| **Handle** | The name the answer is kept under. ferrotta suggests one from the English label. It can't be changed once the form is saved |
| **Instructions** | A hint below the field |
| **Options** | The choices of a **Select**, **Radio buttons**, or **Checkboxes** field, each with a stored value and a label |
| **Width** | Fields narrower than the full width sit side by side on screens that are wide enough |
| **Required** | Visitors can't go on while the field is empty. A required **Toggle** has to be ticked, which is how you ask for a consent |
| **Show this field** | Shows the field only after a certain answer; see [Show a question only after a certain answer](#show-a-question-only-after-a-certain-answer) |

> [!WARNING]
> Removing a field doesn't remove what visitors already answered, but the list and the export no longer show those answers. A single submission still shows them, under the field's handle.

### Ask the questions on several pages

A long form is easier to fill in step by step. Each tab of the form's fields is one page:

1. Select **Add tab**, and give the tab a name. Visitors see it above the page's questions.
2. Add fields to the tab, or move a field there with its **Tab** setting.
3. Use the arrows next to the tab's name to put the pages in order.

Visitors answer one page after the other. Above the questions they see which step they're on and a bar that fills up. **Next** checks the answers of the page before it goes on, **Back** returns to the page before without losing anything, and the button on the last page sends the form.

What a visitor answered so far is remembered for as long as their browser session lasts, so a page that's reloaded shows the form where they left it. Nothing is kept under **Forms** until the last page is sent.

### Show a question only after a certain answer

A field can wait for the answer to a question that comes before it, on the same page or an earlier one:

1. Open the field's settings and choose the question under **Show this field**.
2. Choose the **Condition**:

    | Condition | The field shows when |
    | --- | --- |
    | **is** | The answer is the one you enter. For checkboxes: the option is among those chosen |
    | **is not** | The answer is another one, or none |
    | **is answered** | The question has any answer. For a **Toggle**: the box is ticked |
    | **is not answered** | The question was left empty. For a **Toggle**: the box isn't ticked |

3. For **is** and **is not**, choose or enter the **Answer** to compare with. For a field with options, that's one of its options.

While a field is hidden, it isn't asked for, even when it's required, and nothing is kept for it.

A field has one condition. Combining several, or skipping a whole page, isn't possible yet.

### Let visitors send files

A **File upload** field takes one file, such as a CV or a photo of a damaged parcel:

- Visitors can send pictures (JPEG, PNG, GIF, WebP, HEIC), PDFs, text and CSV files, office documents (Word, Excel, PowerPoint, OpenDocument, RTF), and ZIP archives. Other files are turned down.
- A file may have up to 10 MB. `FORMS_MAX_UPLOAD_MB` in `.env` changes that; everything a visitor sends with one page can't be more than 16 MB.
- When another field of the page has to be corrected, the file stays, and the form says which file it has.

Files aren't part of your [assets](assets.md) and have no address on the site. They lie in `storage/app/private/form-uploads`, and only someone who may read submissions can download them; see [Read what visitors sent](#read-what-visitors-sent). Emails and the webhook name a file and its size, but don't carry it.

A form with a **File upload** field has to keep its submissions, because the files have no other place.

A file that was sent with a form nobody finished stays behind. This command removes such files once they're older than a day; run it now and then, for example every night:

```shell
laravel forms:prune-uploads
```

## Decide what happens with the answers

The cards below the questions set what the form says and where the answers go. Select **Save** after changing them.

### Texts

| Setting | What it does |
| --- | --- |
| **Button text** | What the button that sends the form says. Left empty, it says **Send** |
| **Message after sending** | What visitors read in place of the form once they sent it. Left empty, the form thanks them |
| **Go on to** | A page of your site such as `/thanks`, or a full address. Visitors are taken there instead of reading the message |

### Submissions

| Setting | What it does |
| --- | --- |
| **Keep submissions** | Keeps what visitors send under **Forms**, to read and to export. It's on for a new form |
| **Notify by email** | Up to ten addresses, separated by commas, that get an email with every submission. If the form has an **Email** field, a reply to that email goes to the visitor |
| **Webhook** | An address that gets every submission; see [Pass submissions on to another service](#pass-submissions-on-to-another-service) |

A form that neither keeps its submissions nor passes them on would lose them, so ferrotta doesn't save it that way.

Emails are only sent once email is set up; see [Email](email.md).

### Confirmation email

A form with an **Email** field can write to the person who filled it in:

1. Save the form once after adding the **Email** field.
2. Under **Send to**, choose that field.
3. Enter a **Subject** and a **Text**, or leave them empty for the usual ones.

In the text, a field's handle in braces stands for the visitor's answer: `Hello {name}` becomes "Hello Ada". An empty line starts a new paragraph.

### Closing

| Setting | What it does |
| --- | --- |
| **Most submissions** | The form closes once it has this many submissions that were kept, across all websites |
| **Last day** | The form takes submissions up to the end of this day |

A closed form says so in place of its questions. Leave both empty to keep the form open.

## Put a form on your site

There are three ways, and a form can be shown in all of them at once.

### On an entry's page

Editors choose a form in an entry, like they choose a picture:

1. Open the collection's blueprint and add a field of the type **Form**; see [Collections](collections.md#field-types). To let editors place forms freely among other content, add the field to a [kind of block](collections.md#kinds-of-blocks) instead, such as a block named "Form".
2. Save the blueprint, open an entry, and choose the form in the new field.

The pages ferrotta comes with show the form where the field stands. A template of your own hands the field to `form()`, as in `{{ form(entry.contact) }}`, or `{{ form(block.which) }}` for a block. A field that was left empty shows nothing.

### On a page of its own

Every form has a page at `/forms/` followed by its handle, such as `/forms/contact`. **Open form** at the top of the form's page in the admin takes you there. Link to it from a [menu](navigation.md) or from any text.

### In a template

To show the same form on every page a [template](site.md#change-what-a-page-looks-like) draws, call `form()` with the form's handle:

```html
{{ form("contact") }}
```

A handle that no form has shows nothing.

### How a form works on the page

The form sends its answers without leaving the page. In a browser without JavaScript, sending the first page leads to the form's own page, where the form works the same way with page loads.

How a form looks is set by `resources/views/site/_form.html`, which you can change like every other template. `resources/views/site/_form-page.html` draws the form's own page.

With more than one [website](websites.md), a form shows the labels of the website's language and is available on every website. Each submission remembers the website it was sent on.

## Read what visitors sent

1. Select **Forms**, then the form's name.
2. The list shows the submissions of the website chosen at the top of the admin, newest first, with the answers to the first three questions.
3. Select a submission's date to read all of its answers. A file a visitor sent is a link that downloads it.

**Export as CSV** downloads every submission of the list as a file that spreadsheet programs open, with one column per question.

To remove a submission, open it, select **Delete submission**, and confirm. It's gone for good, and so are its files.

## Pass submissions on to another service

A form with a **Webhook** sends every submission to that address as a `POST` request with a JSON body:

```json
{
    "form": "contact",
    "site": "default",
    "submitted_at": "2026-12-03T14:05:00Z",
    "data": { "name": "Ada", "email": "ada@example.com", "message": "Hello" }
}
```

`data` holds the answers under their fields' handles. A file is given as its `name` and `size`. If the address doesn't answer with success within ten seconds, ferrotta tries again after ten seconds and once more after a minute, and then gives up. The submission itself is kept either way.

## Protection against spam

Every form has a field that people can't see. A program that fills it in is thanked like a visitor, and what it sent is thrown away. One address can also send at most 30 pages of forms per minute.

### Ask for a CAPTCHA

A CAPTCHA has visitors pass a short check before the form is sent. ferrotta works with three services; each gives you a site key and a secret key once you registered your site there:

| `CAPTCHA_PROVIDER` | Service |
| --- | --- |
| `turnstile` | Cloudflare Turnstile |
| `hcaptcha` | hCaptcha |
| `recaptcha` | Google reCAPTCHA v2 ("I'm not a robot") |

1. Add the service and its keys to `.env` and restart ferrotta:

    ```ini
    CAPTCHA_PROVIDER=turnstile
    CAPTCHA_SITE_KEY=your-site-key
    CAPTCHA_SECRET=your-secret-key
    ```

2. Open the form, turn on **Ask for a CAPTCHA** under **Protection against spam**, and select **Save**.

The check appears above the button that sends the form, on the last page. A form that's sent without passing it comes back with the answers and a request to confirm. Until a service is set up, the switch does nothing, and the form says so in the admin.

Things to know:

- The check is drawn by the service's script, so visitors need JavaScript for a form with a CAPTCHA, and their browser talks to the service. Mention the service in your privacy policy.
- If the service can't be reached, the form isn't sent, rather than letting everything through.

## Where forms are stored

Each form is a file in `content/forms`, named after its handle: `content/forms/contact.yaml`. The file holds the form's name, its questions, and its settings, so you can keep it under version control with the rest of `content`. Submissions are kept in the database.

## Delete a form

1. Select **Forms**, then **Edit form** next to the form.
2. Select **Delete form** and confirm.

The form and everything visitors sent through it are gone for good. Pages that show the form show nothing in its place.

## What isn't possible yet

- More than one file per upload field, and files attached to the emails.
- Fields for an address, a signature, or a ranking, and choosing among pictures.
- More than one condition per field, and skipping pages depending on an answer.
- CAPTCHA services other than the three above, and limiting a form to visitors who are signed in.
- Charts of the answers. The export holds everything for a spreadsheet.
- Passing submissions on to a newsletter or CRM service directly. A webhook reaches services that accept one.
- Renaming a form's handle.
