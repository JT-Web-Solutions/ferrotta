# Your website

CRUST shows published entries as pages of your website. This page explains how an entry gets an address, what visitors can see, and how to change what a page looks like with templates.

> [!NOTE]
> The website is at an early stage. Every entry gets a page of its own and pages share [menus](navigation.md), but lists of entries (such as a blog overview), a preview of drafts, and a page cache are not built yet. See [What isn't possible yet](#what-isnt-possible-yet).

## Give a collection an address

Entries only have pages when their collection has an address.

1. Select **Collections** in the sidebar, find the collection, and select **Edit fields**.
2. Under **Settings**, fill in **Address on the site**.
3. Select **Save**.

The address is a pattern that ends in `{slug}`, which stands for the [slug](entries.md#the-slug) of each entry:

| Address on the site | An entry with the slug `about-us` appears at |
| --- | --- |
| `/{slug}` | `/about-us` |
| `/blog/{slug}` | `/blog/about-us` |
| `/news/2026/{slug}` | `/news/2026/about-us` |

The part before `{slug}` may use lowercase letters, digits, and hyphens. Leave the field empty to take the pages away again; the entries themselves stay.

CRUST refuses an address with one of these messages:

| Message | What to do |
| --- | --- |
| **Write the address like /{slug} or /blog/{slug}: lowercase letters, digits, and hyphens, ending in {slug}.** | Start with `/` and end with `{slug}` |
| **This address belongs to the admin or the application itself.** | Don't start with `/admin`, `/api`, `/build`, `/storage`, or `/up` |
| **Another collection already uses this address.** | Give each collection its own address |

### The home page

In a collection with the address `/{slug}`, the entry with the slug `home` is your home page: it appears at `/` instead of `/home`.

Until such an entry is published, `/` shows the welcome page CRUST comes with.

## What visitors can see

Only **published** entries have a page. A draft or a [scheduled entry](entries.md#scheduled-entries) answers with a "not found" page (404), also for you while you're signed in. A scheduled entry's page starts working when its publication date arrives.

Changes show up right away: as soon as you save a published entry, its page has the new content.

To open an entry's page from the admin, select **Show in frontend** next to the entry in the collection's list, or at the top right of the entry itself. The page opens in a new tab. The button is there once the entry is published and its collection has an address.

## Change what a page looks like

Pages are drawn by templates, which are HTML files in the `resources/views/site` folder of your CRUST installation. CRUST comes with two:

| File | What it is |
| --- | --- |
| `layout.html` | The frame around every page: the `<head>`, the site's name and the [menu](navigation.md) called `main` at the top, and the links to your [stylesheet and script](#colors-fonts-and-scripts) |
| `entry.html` | The page of an entry. It shows the title and then every field of the collection, in the order of the entry form |

`entry.html` works for any collection, so a new collection has pages without any template work. Edit both files as you like.

### A template for one collection

To give one collection its own page, add a file named after the collection's handle. A collection with the handle `articles` uses `resources/views/site/articles.html` when that file exists, and `entry.html` otherwise.

```html
{% extends "site.layout" %}

{% block title %}{{ entry.title }} – {{ site.name }}{% endblock %}

{% block content %}
    <article>
        <h1>{{ entry.title }}</h1>
        <p>{{ entry.subtitle }}</p>

        {{ entry.body|safe }}
    </article>
{% endblock %}
```

Templates use the Jinja template language: `{{ … }}` prints a value, and `{% … %}` holds logic such as `if` and `for`. While `APP_DEBUG=true` is set in `.env`, a changed template applies the next time the page loads; otherwise restart CRUST.

### A template for one entry

An entry can use a different template than the rest of its collection, such as a landing page among ordinary pages.

1. Add the template as an HTML file in `resources/views/site`, for example `landing.html`. Use letters, digits, hyphens, and underscores in its name.
2. Open the entry in the admin.
3. Under **Settings**, choose the file's name in **Template**.
4. Select **Save**.

**Template** lists every HTML file in the folder, except `layout.html` and files whose name starts with `_`. Start a file's name with `_` when it's a part that other templates include rather than a page of its own.

**The collection's template**, the first choice in the list, goes back to what the collection uses: `site/{handle}.html` if that file exists, and `entry.html` otherwise. The setting only appears for collections that have an [address on the site](#give-a-collection-an-address).

If a chosen template is deleted or renamed, the entry's page falls back to the collection's template. When you next save the entry, CRUST asks you to pick another one with **This template doesn't exist anymore. Choose another one.**

### What a template can use

| Name | What it holds |
| --- | --- |
| `entry.title`, `entry.slug` | The entry's title and slug |
| `entry.url` | The entry's address, such as `/blog/about-us` |
| `entry.published_at` | When the entry was published. Format it with `{{ entry.published_at\|date }}` |
| `entry.` + a field's handle | The value of that field; see the next table |
| `fields` | Every field in the form's order, each with `handle`, `type`, `label`, and `value`. `entry.html` uses this list |
| `collection.handle`, `collection.title` | The entry's collection |
| `nav.` + a menu's handle | The items of that [menu](navigation.md#show-a-menu-on-your-site) |
| `site.name` | Your site's name, from `APP_NAME` in `.env` |
| `site.locale` | The site's language, from `SITE_LOCALE` in `.env` |

What a field's value is depends on its type:

| Field type | Value | Example |
| --- | --- | --- |
| **Text**, **Text area** | The text | `{{ entry.subtitle }}` |
| **Markdown**, **Rich text** | Finished HTML. Add `\|safe`, or the HTML is shown as text | `{{ entry.body\|safe }}` |
| **Number** | The number, or nothing | `{{ entry.price }}` |
| **Toggle** | `true` or `false` | `{% if entry.featured %}…{% endif %}` |
| **Date** | The date as `2026-12-02`, or nothing | `{{ entry.published_on\|date }}` |
| **Select** | The option's stored `value` and its `label` | `{{ entry.category.label }}` |
| **Image** | The picture's `url`, or nothing when there is none | `{% if entry.photo %}<img src="{{ entry.photo.url }}" alt="">{% endif %}` |
| **Entries** | A list of the linked entries, each with `title`, `slug`, and `url` | `{% for item in entry.related %}…{% endfor %}` |
| **Repeating group** | A list of rows; each row holds its fields by handle | `{% for step in entry.steps %}{{ step.name }}{% endfor %}` |

Linked entries that are drafts or scheduled are left out of the list. A linked entry's `url` is empty when its collection has no address.

> [!WARNING]
> Use `|safe` only on **Markdown** and **Rich text** fields. CRUST cleans those before they're shown: HTML typed into Markdown appears as text, and rich text keeps only harmless formatting. On any other field, `|safe` would let whatever was typed into it run as HTML on your site.

## Colors, fonts, and scripts

Your site's look is kept in one stylesheet, `resources/css/site.css`. At its top it names the colors, fonts, the width of the content, and the roundness of corners once:

```css
:root {
    --color-background: #ffffff;
    --color-text: #1c1917;
    --color-accent: #c2410c;
    --font-body: system-ui, sans-serif;
    --width-content: 44rem;
}
```

Change a value there and every page follows. The block below it, under `prefers-color-scheme: dark`, holds the colors for visitors whose device is set to dark mode. The rest of the file styles the stock pages; add your own rules to it.

JavaScript for your pages goes into `resources/js/site.ts`. It starts empty, because the stock pages need none.

`layout.html` loads both files with this line:

```html
{{ vite("resources/css/site.css", "resources/js/site.ts") }}
```

The files are processed by Vite, the tool that also builds the admin. What you have to do after a change depends on how CRUST runs:

| How CRUST runs | After changing the stylesheet or script |
| --- | --- |
| With `npm run dev` | Nothing. The open page updates by itself |
| With `cargo run` or on a server | Run the command below, then reload the page |

```sh
npm run build
```

To split your styles or scripts into several files, import them from `site.css` or `site.ts`. A file you want to load on its own with `vite(...)` must also be listed under `input` in `vite.config.ts`.

### The site's language

Labels of select options and the collection's name can have an English and a German text. The site shows the English ones unless you set the language in `.env`:

```ini
SITE_LOCALE=de
```

The setting also fills the `lang` attribute of the page. Restart CRUST after changing it.

## What isn't possible yet

- Pages that list entries, such as a blog overview or an archive. A template only knows the entry it shows and the entries linked from it.
- A preview of drafts and scheduled entries.
- Saving finished pages (a static cache). Each page is built when it's requested.
- A site in several languages, and separate titles or descriptions for search engines.
- Editing templates, the stylesheet, or the script in the admin. They are files on the server.
- Fields named `id` or `url`: like `title`, `slug`, and `published`, these handles are taken by what every entry already has.
