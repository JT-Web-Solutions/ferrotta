# Your website

ferrotta shows published entries as pages of your website. This page explains how an entry gets an address, what visitors can see, and how to change what a page looks like with templates.

> [!NOTE]
> The website is at an early stage. Every entry gets a page of its own, a collection can list its entries on an [overview page](#list-a-collections-entries), and pages share [menus](navigation.md) and [globals](globals.md). See [What isn't possible yet](#what-isnt-possible-yet).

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

ferrotta refuses an address with one of these messages:

| Message | What to do |
| --- | --- |
| **Write the address like /{slug} or /blog/{slug}: lowercase letters, digits, and hyphens, ending in {slug}.** | Start with `/` and end with `{slug}` |
| **This address belongs to the admin or the application itself.** | Don't start with `/admin`, `/api`, `/build`, `/storage`, or `/up` |
| **Another collection already uses this address.** | Give each collection its own address |

### The home page

A collection with the address `/{slug}` can hold your home page, which appears at `/`.

1. Open the entry that should be the home page.
2. Under **Settings**, turn on **Home page**. The entry's slug changes to `home` and can't be edited while the switch is on.
3. Select **Save**, and publish the entry if it isn't yet.

The home page is simply the entry with the slug `home`, so typing `home` into **Slug** does the same. In the collection's list of entries it carries the mark **Home page**.

- Only one entry can be the home page. If another entry already is, saving answers with **Another entry in this collection already uses this slug.** Turn the switch off on the other entry first.
- Turning the switch off gives the entry its earlier slug back, or one made from its title.
- The switch only appears in collections with the address `/{slug}`.

Until such an entry is published, `/` shows the welcome page ferrotta comes with.

## List a collection's entries

A collection can have an overview page that lists its published entries, such as a blog's front page. The page lives at the folder of the collection's address: with `/blog/{slug}`, it appears at `/blog`.

1. Select **Collections** in the sidebar, open the collection, and select **Edit blueprint**.
2. Turn on **Overview page**. The line below the switch shows the page's address.
3. Select **Save**.

The page shows the entries' titles as links, the newest first by publication date, each with the date it was published. It holds ten entries; more are split into further pages at `/blog?page=2` and so on, with arrows to move between them. A collection without published entries has an empty overview page.

Each entry's page then shows a link back to the overview above its title.

- The switch needs an address with a folder. With `/{slug}`, or without an address, it can't be turned on, and saving such a combination by other means answers with **An overview page needs an address with a folder, such as /blog/{slug}.**
- If an entry of another collection has the same address as the overview page, visitors get the overview page.
- To open the overview from the admin, select **Show overview in frontend** above the collection's list of entries.
- To put the overview into a menu, see [A link to a collection's overview page](navigation.md#a-link-to-a-collections-overview-page).

## What visitors can see

Only **published** entries have a page. A draft or a [scheduled entry](entries.md#scheduled-entries) answers with a "not found" page (404), also for you while you're signed in. To see one before it's published, use its [preview](entries.md#preview-an-entry-before-its-published) in the admin. A scheduled entry's page starts working when its publication date arrives.

Changes show up right away: as soon as you save a published entry, its page has the new content. That also holds with the [page cache](settings.md#page-cache) turned on, because saving in the admin empties it.

To open an entry's page from the admin, select **Show in frontend** next to the entry in the collection's list, or at the top right of the entry itself. The page opens in a new tab. The button is there once the entry is published and its collection has an address.

## Sitemap and robots.txt

ferrotta tells search engines which pages your site has. There is nothing to set up.

- `/sitemap.xml` lists the page of every published entry, every [overview page](#list-a-collections-entries), and the [pages of terms](taxonomies.md#pages-for-terms), each with the day it last changed. Drafts, scheduled entries, and entries of collections without an address are left out.
- `/robots.txt` asks search engines to stay out of the admin and tells them where the sitemap is.

Both use `APP_URL` from `.env` for the addresses they write, so set it to the address visitors use, such as `https://example.com`.

To keep a page out of the sitemap, turn on **Hide from search engines** on the entry's **SEO** tab; see [Set what search engines see for one entry](seo.md#set-what-search-engines-see-for-one-entry). With **Hide the site from search engines** turned on under [Globals](globals.md#set-what-search-engines-see), the site has no sitemap and `robots.txt` no longer mentions one.

## Search and feeds

Every website has a search at `/search`, and a collection can offer its newest entries as a feed. See [Search and feeds](search.md).

## Change what a page looks like

Pages are drawn by templates, which are HTML files in the `resources/views/site` folder of your ferrotta installation. ferrotta comes with three:

| File | What it is |
| --- | --- |
| `layout.html` | The frame around every page: the `<head>`, the site's name and the [menu](navigation.md) called `main` at the top, and the links to your [stylesheet and script](#colors-fonts-and-scripts) |
| `entry.html` | The page of an entry. It shows the title and then every field of the collection, in the order of the entry form |
| `list.html` | The [overview page](#list-a-collections-entries) of a collection: the entries' titles and publication dates, and the arrows between its pages |

`entry.html` and `list.html` work for any collection, so a new collection has pages without any template work. Edit the files as you like.

### A template for one collection

To give one collection its own page, add a file named after the collection's handle. A collection with the handle `articles` uses `resources/views/site/articles.html` when that file exists, and `entry.html` otherwise.

```html
{% extends "site.layout" %}

{% block title %}{{ entry.title }} | {{ site.name }}{% endblock %}

{% block content %}
    <article>
        <h1>{{ entry.title }}</h1>
        <p>{{ entry.subtitle }}</p>

        {{ entry.body|safe }}
    </article>
{% endblock %}
```

Templates use the Jinja template language: `{{ … }}` prints a value, and `{% … %}` holds logic such as `if` and `for`. While `APP_DEBUG=true` is set in `.env`, a changed template applies the next time the page loads; otherwise restart ferrotta.

### A template for one collection's overview page

To give one collection its own overview page, add a file named after the collection's handle followed by `-list`. A collection with the handle `articles` uses `resources/views/site/articles-list.html` when that file exists, and `list.html` otherwise.

```html
{% extends "site.layout" %}

{% block title %}{{ collection.title }} | {{ site.name }}{% endblock %}

{% block content %}
    <h1>{{ collection.title }}</h1>

    {% for entry in entries %}
        <article>
            <h2><a href="{{ entry.url }}">{{ entry.title }}</a></h2>
            <p>{{ entry.subtitle }}</p>
        </article>
    {% endfor %}

    {% if pagination.previous_url %}<a href="{{ pagination.previous_url }}">Newer</a>{% endif %}
    {% if pagination.next_url %}<a href="{{ pagination.next_url }}">Older</a>{% endif %}
{% endblock %}
```

An overview page is given:

| Name | What it holds |
| --- | --- |
| `entries` | The entries of this page of the list. Each has everything `entry` has on its own page: `title`, `url`, `published_at`, and the fields by handle |
| `pagination.page`, `pagination.pages` | The number of the page being shown, and how many there are |
| `pagination.total` | How many published entries the collection has |
| `pagination.previous_url`, `pagination.next_url` | The addresses of the neighboring pages, or nothing at either end |
| `collection`, `nav`, `site` | The same as on an entry's page; see [What a template can use](#what-a-template-can-use) |

### A template for one entry

An entry can use a different template than the rest of its collection, such as a landing page among ordinary pages.

1. Add the template as an HTML file in `resources/views/site`, for example `landing.html`. Use letters, digits, hyphens, and underscores in its name.
2. Open the entry in the admin.
3. Under **Settings**, choose the file's name in **Template**.
4. Select **Save**.

**Template** lists every HTML file in the folder, except `layout.html`, the overview templates (`list.html` and files whose name ends in `-list`), and files whose name starts with `_`. Start a file's name with `_` when it's a part that other templates include rather than a page of its own.

**The collection's template**, the first choice in the list, goes back to what the collection uses: `site/{handle}.html` if that file exists, and `entry.html` otherwise. The setting only appears for collections that have an [address on the site](#give-a-collection-an-address).

If a chosen template is deleted or renamed, the entry's page falls back to the collection's template. When you next save the entry, ferrotta asks you to pick another one with **This template doesn't exist anymore. Choose another one.**

### What a template can use

| Name | What it holds |
| --- | --- |
| `entry.title`, `entry.slug` | The entry's title and slug |
| `entry.url` | The entry's address, such as `/blog/about-us` |
| `entry.published_at` | When the entry was published. Format it with `{{ entry.published_at\|date }}` |
| `entry.` + a field's handle | The value of that field; see the next table |
| `fields` | Every field in the form's order, each with `handle`, `type`, `label`, and `value`. `entry.html` uses this list |
| `collection.handle`, `collection.title` | The entry's collection |
| `collection.url` | The address of the collection's [overview page](#list-a-collections-entries), or nothing when it has none |
| `nav.` + a menu's handle | The items of that [menu](navigation.md#show-a-menu-on-your-site) |
| `globals.` + a set's handle | The values of that [global set](globals.md#use-globals-in-templates), such as `globals.company.phone` |
| `taxonomies.` + a taxonomy's handle | Every term of that [taxonomy](#taxonomies-in-templates), by name |
| `seo.title`, `seo.description`, … | What the page tells search engines; see [Search engine settings in templates](globals.md#search-engine-settings-in-templates) |
| `preview` | `true` while the page is shown as a [preview](entries.md#preview-an-entry-before-its-published) in the admin, so a template can mark it or leave out tracking scripts |
| `site.name` | Your site's name, from `APP_NAME` in `.env` |
| `site.locale` | The language of the website being shown, such as `en` or `en-GB`; see [The site's language](#the-sites-language) |
| `site.handle`, `site.title`, `site.url` | The [website](websites.md#websites-in-templates) being shown: its handle, its name, and the address of its home page |
| `breadcrumbs`, `parent`, `children` | Where the page is in its collection's [tree of pages](tree.md#the-tree-in-templates), and the way to it from the top |
| `translations` | The same page on every [website](websites.md#link-the-versions-of-a-page) that has it, for a language switcher |
| `form("contact")` | The [form](forms.md#put-a-form-on-your-site) with that handle, ready to be filled in |
| `trackers()`, `privacy_url(site.handle)` | The services set up under [Tracking](tracking.md#in-your-own-layout) and the address of the website's privacy policy, for the consent notice |
| `year()` | The current year, as the footer of `layout.html` shows it: `&copy; {{ year() }} {{ site.name }}` |

What a field's value is depends on its type:

| Field type | Value | Example |
| --- | --- | --- |
| **Text**, **Text area** | The text | `{{ entry.subtitle }}` |
| **Markdown**, **Rich text** | Finished HTML. Add `\|safe`, or the HTML is shown as text | `{{ entry.body\|safe }}` |
| **Number** | The number, or nothing | `{{ entry.price }}` |
| **Toggle** | `true` or `false` | `{% if entry.featured %}…{% endif %}` |
| **Date** | The date as `2026-12-02`, or nothing | `{{ entry.published_on\|date }}` |
| **Select** | The option's stored `value` and its `label` | `{{ entry.category.label }}` |
| **Image** | The picture's `url`, its `alt` (the [description](assets.md#rename-a-file-and-describe-a-picture) it was given under **Assets**), and more, see [Pictures in templates](#pictures-in-templates); nothing when there is no picture | `{% if entry.photo %}<img src="{{ image(entry.photo, width=800) }}" alt="{{ entry.photo.alt }}">{% endif %}` |
| **Images** | A list of pictures, each with everything an **Image** field gives; see [Galleries and downloads](#galleries-and-downloads) | `{% for item in entry.gallery %}{{ picture(item, width=600) }}{% endfor %}` |
| **Files** | A list of files, each with `url`, `name`, `type`, `size`, and more | `{% for file in entry.downloads %}<a href="{{ file.url }}">{{ file.name }}</a>{% endfor %}` |
| **Entries** | A list of the linked entries, each with `title`, `slug`, and `url` | `{% for item in entry.related %}…{% endfor %}` |
| **Terms** | A list of the [terms](taxonomies.md) the entry holds, each with `title`, `slug`, and `url` | `{% for topic in entry.topics %}<a href="{{ topic.url }}">{{ topic.title }}</a>{% endfor %}` |
| **Link** | The `url` the link leads to and its `type`: `url`, `entry`, or `asset`. An entry or a file also brings its `title`. Nothing when the entry isn't published or the file is gone | `{% if entry.button %}<a href="{{ entry.button.url }}">More</a>{% endif %}` |
| **Video** | The `url`, the `provider` (`youtube`, `vimeo`, or `file`), and for the two services the video's `id` and the `embed_url` of its player. YouTube's player comes from the domain that sets no cookies before the video starts | `{% if entry.film.embed_url %}<iframe src="{{ entry.film.embed_url }}" allowfullscreen></iframe>{% endif %}` |
| **Color** | The color as `#rrggbb` | `<div style="background: {{ entry.accent }}">` |
| **Time** | The time as `18:30` | `{{ entry.opens }}` |
| **Users** | A list of the users, each with `id` and `name`. Nothing else of a user is given out | `{% for author in entry.authors %}{{ author.name }}{% endfor %}` |
| **List** | A list of the texts | `{% for step in entry.steps %}<li>{{ step }}</li>{% endfor %}` |
| **Table** | A list of rows, each a list of its cells' texts. Whether the first row is a heading is yours to decide | `{% for row in entry.prices %}<tr>{% for cell in row %}<td>{{ cell }}</td>{% endfor %}</tr>{% endfor %}` |
| **Code** | The text, with its line breaks | `<pre><code>{{ entry.snippet }}</code></pre>` |
| **Email**, **Phone** | The text | `<a href="mailto:{{ entry.contact }}">{{ entry.contact }}</a>` |
| **Radio buttons** | The option's stored `value` and its `label` | `{{ entry.size.label }}` |
| **Checkboxes** | A list of the chosen options, each with `value` and `label` | `{% for extra in entry.extras %}{{ extra.label }}{% endfor %}` |
| **Repeating group** | A list of rows; each row holds its fields by handle | `{% for step in entry.steps %}{{ step.name }}{% endfor %}` |
| **Form** | The handle of the chosen [form](forms.md#put-a-form-on-your-site), or nothing | `{{ form(entry.contact) }}` |
| **Content blocks** | A list of blocks; each block holds its kind as `type` and its fields by handle, see [Content blocks in templates](#content-blocks-in-templates) | `{% for block in entry.content %}…{% endfor %}` |

Linked entries that are drafts or scheduled are left out of the list. A linked entry's `url` is empty when its collection has no address.

> [!WARNING]
> Use `|safe` only on **Markdown** and **Rich text** fields. ferrotta cleans those before they're shown: HTML typed into Markdown appears as text, and rich text keeps only harmless formatting. On any other field, `|safe` would let whatever was typed into it run as HTML on your site.

A picture in a **Rich text** field arrives as a finished `<img>` tag with the asset's description and a choice of sizes up to 1600 pixels wide, like the ones [`picture()`](#the-right-size-for-every-screen) writes. It has no class; style it by its tag.

### Content blocks in templates

A **Content blocks** field arrives as the list of its blocks, in the editor's order. Each block says which kind it is in `block.type`, which is the handle of the [kind of block](collections.md#kinds-of-blocks), and holds the values of that kind's fields by their handles. The values are prepared like those of any other field: a **Markdown** field is HTML, an **Image** field is a picture, and so on.

Go through the blocks and decide by their kind what to draw:

```jinja
{% for block in entry.content %}
    {% if block.type == "text" %}
        <section>
            <h2>{{ block.heading }}</h2>
            {{ block.body|safe }}
        </section>
    {% elif block.type == "gallery" %}
        <div class="gallery">
            {% for item in block.pictures %}{{ picture(item, width=600) }}{% endfor %}
        </div>
    {% elif block.type == "divider" %}
        <hr>
    {% endif %}
{% endfor %}
```

Here `content` is the field's handle, and `text`, `gallery`, and `divider` are the handles of its kinds. Blocks of a kind that was removed from the blueprint are left out.

The stock template knows nothing about your kinds, so it shows the fields of each block one below the other. Give the collection [a template of its own](#a-template-for-one-collection) to draw each kind the way it should look.

## Lists of entries in templates

Any template can show entries of any collection: the latest news on the home page, related products below an article, the team on the contact page. Ask for them with `entries()` and the collection's handle:

```html
<h2>Latest news</h2>

<ul>
    {% for item in entries("news", limit=3) %}
        <li>
            <a href="{{ item.url }}">{{ item.title }}</a>
            <time datetime="{{ item.published_at }}">{{ item.published_at|date }}</time>
        </li>
    {% endfor %}
</ul>
```

The list holds published entries only. Each one has everything `entry` has on its own page: `title`, `slug`, `url`, `published_at`, and the value of every field, such as `item.photo` or `item.teaser`.

Without anything else, `entries("news")` gives all published entries of the collection, newest first. These options change that:

| Option | What it does | Example |
| --- | --- | --- |
| `limit` | How many entries the list holds at most | `entries("news", limit=3)` |
| `offset` | How many entries to skip from the start | `entries("news", limit=3, offset=1)` |
| `sort` | What the entries are ordered by: `title`, `slug`, `published_at`, `position` (the order of a [page tree](tree.md)), or a field's handle. A `-` in front turns the order around | `entries("team", sort="title")`, `entries("events", sort="-starts_on")` |
| a field's handle | Only entries whose field has this value | `entries("news", featured=true)`, `entries("products", category="shoes")` |
| the handle of a **Terms** field | Only entries that hold the term with this slug | `entries("blog", topics="rust")` |

A few details worth knowing:

- The default order is `sort="-published_at"`: newest first.
- Text is ordered without regard to capital letters, numbers by size, and dates by day. Entries whose field is empty come last.
- A field's value is compared with what the field stores: `true` or `false` for a **Toggle**, the option's stored value for a **Select**, the text or number otherwise. A toggle that was never switched on counts as `false`.
- A collection without an address can be listed too. Its entries have an empty `url`.
- To leave out the entry the page itself shows, compare the ids: `{% if item.id != entry.id %}`.
- The lists work with the [page cache](settings.md#page-cache): every change saved in the admin empties it, so a list never shows outdated entries.

If the collection doesn't exist, or `sort` or a filter names a field the collection doesn't have, the page answers with an error, and the log under `storage/logs` says which `entries()` was wrong.

### The home page with the latest news

A common case: the [home page](#the-home-page) is an entry of the `pages` collection, and should show the three newest entries of `news` below its own content.

1. Create `resources/views/site/home.html`:

    ```html
    {% extends "site.layout" %}

    {% block content %}
        <h1>{{ entry.title }}</h1>
        {{ entry.body|safe }}

        <h2>Latest news</h2>
        {% for item in entries("news", limit=3) %}
            <article>
                <h3><a href="{{ item.url }}">{{ item.title }}</a></h3>
                <time datetime="{{ item.published_at }}">{{ item.published_at|date }}</time>
            </article>
        {% endfor %}
    {% endblock %}
    ```

2. Open the home page's entry, choose **home** under **Template**, and save; see [A template for one entry](#a-template-for-one-entry).

## Taxonomies in templates

A **Terms** field gives a template the [terms](taxonomies.md) an entry holds. Each term has a `title`, a `slug`, the `taxonomy` it belongs to, and a `url`, which is empty when the taxonomy has no address:

```html
{% for topic in entry.topics %}
    <a href="{{ topic.url }}">{{ topic.title }}</a>
{% endfor %}
```

Every page also knows all terms of every taxonomy, by name, as `taxonomies.` plus the taxonomy's handle. A list of all topics in a sidebar:

```html
<ul>
    {% for topic in taxonomies.topics %}
        <li><a href="{{ topic.url }}">{{ topic.title }}</a></li>
    {% endfor %}
</ul>
```

To list the entries that hold a term anywhere, hand [`entries()`](#lists-of-entries-in-templates) the term's slug, or the term itself, under the field's handle. More posts on the first topic of the one being shown:

```html
{% for item in entries("blog", topics=entry.topics[0], limit=3) %}
    <a href="{{ item.url }}">{{ item.title }}</a>
{% endfor %}
```

### Templates for a taxonomy's pages

The [pages of terms](taxonomies.md#pages-for-terms) are drawn by two stock templates in `resources/views/site`. To give a taxonomy pages of its own, add a file named after its handle:

| Page | Stock template | A taxonomy's own, for `topics` | What it can use |
| --- | --- | --- | --- |
| One term, such as `/topics/rust` | `term.html` | `topics-term.html` | `term`, `entries` with everything [`entries()`](#lists-of-entries-in-templates) gives, and `pagination` as on an [overview page](#a-template-for-one-collections-overview-page) |
| All terms, at `/topics` | `terms.html` | `topics-terms.html` | `terms`, the list of all terms |

Both also have `taxonomy.title`, `taxonomy.handle`, and `taxonomy.url`, the address of the list of all terms, along with `site`, `nav`, `globals`, `taxonomies`, and `seo`. Copy the stock template to start from it.

Files named `term.html` or `terms.html`, or ending in `-term.html` or `-terms.html`, aren't offered as templates for entries.

## Pictures in templates

An **Image** field gives a template the picture with these values:

| Value | What it is |
| --- | --- |
| `url` | The address of the file as it was uploaded, without its [crop](assets.md#crop-a-picture) |
| `alt` | The [description](assets.md#rename-a-file-and-describe-a-picture) the picture was given under **Assets** |
| `width`, `height` | The size in pixels of what's shown of the picture: its crop if it has one, the whole picture otherwise. Nothing for an SVG |
| `focus` | The [focal point](assets.md#set-a-pictures-focal-point) within what's shown, ready for CSS, such as `30% 75%` |
| `focus_x`, `focus_y` | The focal point as two numbers, in percent from the left and from the top |
| `name`, `type`, `id` | The name under **Assets**, the file type such as `image/png`, and the asset's number |

### Smaller and cropped pictures

A photo from a camera is far larger than a page needs. The `image` function gives you the address of a copy in the size you ask for:

```html
<img src="{{ image(entry.photo, width=800) }}" alt="{{ entry.photo.alt }}">
```

| Option | What it does |
| --- | --- |
| `width` | The copy's width in pixels, up to 4000. The height follows the picture's shape |
| `height` | The copy's height in pixels, up to 4000. The width follows the picture's shape |
| `width` and `height` | The picture is cropped to exactly this shape, around its [focal point](assets.md#set-a-pictures-focal-point) |
| `format` | `"jpg"`, `"png"`, `"webp"`, or `"avif"`. Without it, a JPEG stays a JPEG, a WebP stays a WebP, and everything else becomes a PNG. AVIF files are the smallest, but making one takes several times as long as a WebP, so the first visitor waits longer for it |
| `quality` | How much detail a JPEG or WebP copy keeps, from 1 to 100. The default is 82 |

A picture that was [cropped under **Assets**](assets.md#crop-a-picture) is cropped in every copy, and `width` and `height` then size that crop. Without any option, `image(entry.photo)` gives the crop at its full size, or the file's own address when the picture isn't cropped. So use `image(…)` rather than `url` wherever a crop should show.

A square teaser cropped around the focal point, as a JPEG:

```html
<img src="{{ image(entry.photo, width=400, height=400, format="jpg") }}" alt="{{ entry.photo.alt }}">
```

### The right size for every screen

A phone needs a far smaller picture than a large monitor. The `picture` function writes a whole `<img>` tag that offers the picture in several widths, and each visitor's browser loads the smallest one that still looks sharp on its screen:

```html
{{ picture(entry.photo, sizes="(min-width: 60rem) 50vw, 100vw") }}
```

The tag carries the picture's description as `alt`, its `width` and `height` so the page doesn't jump while it loads, and `loading="lazy"`, so pictures further down the page are only loaded when the visitor scrolls to them. The copies are WebP files, which are much smaller than JPEG or PNG files and shown by every current browser.

| Option | What it does |
| --- | --- |
| `sizes` | How wide the picture is shown on the page, in the words of HTML's `sizes` attribute. Without it, `100vw`: the full width of the screen. The closer this is to the truth, the less is loaded |
| `width` | The widest copy in pixels, up to 4000. Without it, the picture's own width |
| `ratio` | A shape every copy is cropped to, around the [focal point](assets.md#set-a-pictures-focal-point), such as `"16:9"` or `"1:1"` |
| `widths` | Your own list of widths in pixels, such as `[400, 800, 1200]`. Without it: 320, 480, 640, 800, 1024, 1280, 1600, 1920, and 2560 |
| `format` | `"webp"` unless you ask for `"jpg"`, `"png"`, or `"avif"` |
| `quality` | How much detail a copy keeps, from 1 to 100. The default is 82 |
| `class` | The tag's `class` attribute |
| `loading` | `"lazy"` unless you set `"eager"`. Use `"eager"` for the large picture at the top of a page; the tag then also gets `fetchpriority="high"`, so the browser fetches it first |
| `alt` | Another description than the one from **Assets** |

A wide teaser at the top of a page, cropped to 16:9:

```html
{{ picture(entry.photo, ratio="16:9", sizes="100vw", loading="eager", class="teaser") }}
```

When you'd rather write the tag yourself, `srcset` gives you just the list of copies. It takes `width`, `widths`, `ratio`, `format`, and `quality`:

```html
<img
    src="{{ image(entry.photo, width=800, format="webp") }}"
    srcset="{{ srcset(entry.photo) }}"
    sizes="(min-width: 60rem) 50vw, 100vw"
    alt="{{ entry.photo.alt }}">
```

No copy is wider than the picture itself, and the picture's own width closes the list. An SVG or a GIF gets a plain tag with the file itself, and a field without a picture gets no tag at all, so `picture` needs no `if` around it.

Good to know:

- A copy is made the first time a visitor's browser asks for it, and kept in `storage/app/private/asset-variants` from then on. That folder can be emptied at any time; the copies are made again when needed.
- A picture is never made larger than it is. Asking for 1600 pixels of a picture 1000 pixels wide gives 1000.
- SVG files and GIFs get no copies. `image` answers with the file's own address, so one template works for every picture.
- WebP copies give up some detail for a much smaller file, like JPEG files do, and keep transparency. Raise `quality` if a drawing or a screenshot looks smudged, or ask for `"png"`.
- The addresses are signed with `APP_KEY`. Changing that key changes every address; the pages pick up the new ones on their own.
- When you crop with CSS instead, `object-position: {{ entry.photo.focus }}` keeps the focal point in view.

The stock template `site/entry.html` uses `picture` with copies up to 1600 pixels wide.

### Galleries and downloads

An **Images** field gives a template a list of pictures in the order they have in the entry. Each one works with `image()`, `srcset()`, and `picture()` like the picture of an **Image** field:

```html
<div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
    {% for item in entry.gallery %}
        <a href="{{ image(item, width=1600) }}">{{ picture(item, width=600, ratio="1:1") }}</a>
    {% endfor %}
</div>
```

A **Files** field gives a list of files of any kind. Besides what a picture has, each file has these values:

| Name | What it holds |
| --- | --- |
| `file.url` | The file's address |
| `file.name` | Its name in the assets, such as `Price list.pdf` |
| `file.type` | Its type, such as `application/pdf` |
| `file.size` | Its size in bytes. `{{ file.size\|filesize }}` writes it as `340 KB` or `1.4 MB` |
| `file.is_image`, `file.is_video` | `true` for a picture or a video |

```html
<ul class="list-none pl-0">
    {% for file in entry.downloads %}
        <li><a href="{{ file.url }}" download>{{ file.name }}</a> ({{ file.size|filesize }})</li>
    {% endfor %}
</ul>
```

Files that were deleted from the assets are left out of both lists, and an **Images** field leaves out anything that isn't a picture. The stock `entry.html` shows an **Images** field as a grid of square pictures and a **Files** field as a list of links.

## Colors, fonts, and scripts

The stock pages are styled with [Tailwind CSS](https://tailwindcss.com) 4: the templates carry classes such as `text-sm` or `grid grid-cols-2`, and the stylesheet `resources/css/site.css` turns them into styles. At its top that file names the colors, fonts, and the width of the page once:

```css
@theme {
    --color-page: light-dark(#ffffff, #0c0a09);
    --color-ink: light-dark(#1c1917, #f5f5f4);
    --color-accent: light-dark(#c2410c, #fb923c);
    --font-sans: system-ui, sans-serif;
    --container-page: 64rem;
}
```

Change a value there and every page follows. Of a color's two values, the first is for light mode and the second for visitors whose device is set to dark mode.

Each name also gives you classes for your templates:

| Name | Classes it gives |
| --- | --- |
| `--color-page`, `--color-ink`, `--color-muted`, `--color-line`, `--color-accent` | `bg-accent`, `text-accent`, `border-accent`, and so on for each color |
| `--font-sans`, `--font-heading` | `font-sans`, `font-heading` |
| `--container-page` | `max-w-page`, the width of the header, the content, and the footer |

Add a name of your own to the block, such as `--color-brand`, and `bg-brand` and `text-brand` work right away.

The rest of the file styles the text that is written in the admin. Markdown and rich text arrive without classes, so headings, paragraphs, lists, links, and tables inside `main` are styled by their tags. Any class in a template wins over these rules.

Two things to know when you write templates:

- Only the templates in `resources/views/site` are searched for classes. A class that stands anywhere else, such as in an entry's text, has no effect.
- A class must stand in the template in full. `text-{{ color }}` isn't found; write the whole names out and choose between them with `{% if %}`.

You don't have to use Tailwind. Ordinary CSS rules written into `site.css` work as well.

JavaScript for your pages goes into `resources/js/site.ts`. It comes with the script that lets [forms](forms.md#put-a-form-on-your-site) send their answers without leaving the page; add your own below it.

`layout.html` loads both files with this line:

```html
{{ vite("resources/css/site.css", "resources/js/site.ts") }}
```

The files are processed by Vite, the tool that also builds the admin. What you have to do after a change depends on how ferrotta runs:

| How ferrotta runs | After changing the stylesheet or script |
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

The setting also fills the `lang` attribute of the page. Restart ferrotta after changing it.

Once you set a language for the default website under **Settings**, then **Websites**, that one counts instead. To run your site in several languages, add a website per language; see [Websites](websites.md).

## What isn't possible yet

- Lists spread over several pages other than a collection's overview page and the [search](search.md). Changing how many entries an overview page holds, or their order, isn't possible either; a template of your own with [`entries()`](#lists-of-entries-in-templates) can show them differently.
- Filtering a list by more than exact values: by a date range, by part of a text, or by linked entries.
- Rules of your own in `robots.txt`, and more than 50,000 addresses in the sitemap.
- Editing templates, the stylesheet, or the script in the admin. They are files on the server.
- Fields named `id` or `url`: like `title`, `slug`, and `published`, these handles are taken by what every entry already has.
