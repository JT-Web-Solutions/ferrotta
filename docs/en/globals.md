# Globals

Globals hold values that belong to your whole site rather than to one entry: what search engines are told about it, a company's address, the text in the footer. You fill them in once in the admin, and every page of the site can show them.

Values are grouped into **global sets**. ferrotta comes with one set, **Search engines**, and you can create as many more as you need.

> [!NOTE]
> What you can do here depends on your role. Filling in the sets needs the right **Fill in globals**; creating and deleting a set, and changing its fields, needs **Manage global sets**. The editor role that comes with ferrotta has the first; see [Roles](users.md#roles).

## Set what search engines see

1. Select **Globals** in the sidebar, then **Search engines**.
2. Fill in what you need:

    | Field | What it does |
    | --- | --- |
    | **Site name** | Follows the title of every page in the browser's tab and in search results, as in "About us \| Site name". Left empty, the site uses `APP_NAME` from `.env` |
    | **Description** | One or two sentences that search engines show below the title. It's used for every page that has no description of its own |
    | **Picture for shared links** | The picture shown when someone shares a page on a social network or in a messenger |
    | **Hide the site from search engines** | Asks search engines not to list any page of the site. Useful while a site is being built |
    | **Who runs the website** | The name of the company, organization, or person behind the site. Search engines read it as the publisher of the site and its articles |
    | **Logo** | Belongs to **Who runs the website**. Search engines may show it next to your results. Best square and at least 112 × 112 pixels |
    | **Profiles on other sites** | The whole addresses of your profiles, such as `https://www.linkedin.com/company/example`, each as an item of its own. They tell search engines that these profiles are yours. Anything that's no address is left out |
    | **Account on X** | Such as `@example`. X names it next to shared links |
    | **Icon of the website** | The small picture in the browser's tab, in bookmarks, and next to search results. Best a square PNG of at least 180 × 180 pixels |
    | **Google verification code** | Proves to Google Search Console that the site is yours. Choose the method **HTML tag** there and enter only what stands in `content="…"` |
    | **Bing verification code** | The same for Bing Webmaster Tools, method **HTML meta tag** |

3. Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac).

The fields from **Who runs the website** on are built into ferrotta: they don't appear under **Edit fields** and can't be removed or renamed there. A field you add yourself with the same handle takes the built-in one's place.

Without **Who runs the website** and a **Logo**, pages name no publisher. Without an **Icon of the website**, browsers show their own.

The layout ferrotta comes with writes these values into the head of every page. If you replaced `resources/views/site/layout.html` with your own, see [Search engine settings in templates](#search-engine-settings-in-templates).

### Give one page its own values

What you set under **Search engines** applies to every page. An entry replaces a value for its own page on its **SEO** tab; see [Set what search engines see for one entry](seo.md#set-what-search-engines-see-for-one-entry).

An entry that leaves a field empty keeps the site-wide value. A **Hide the site from search engines** switch that is on can't be turned off for a single page.

## Create a global set

1. Select **Globals**, then **New global set**.
2. Enter a **Name** in English, and in German if you use the admin in German.
3. Check the **Handle**. ferrotta suggests one from the English name. Templates use it to ask for the set, as in `globals.company`, so it may only hold lowercase letters, digits, and underscores, and starts with a letter. It can't be changed later.
4. Select **Create set**. The set opens with its fields, which you add next.

## Give a set its fields

A new set is empty. Its fields work exactly like a collection's:

1. Select **Globals**, then **Edit fields** next to the set.
2. Add, arrange, and set up fields as described under [Collections](collections.md#field-types). Tabs, widths, and every field type are available.
3. Select **Save**.

A set has no title or slug of its own, so its fields may use any handle, including `title`.

> [!WARNING]
> Removing a field also removes the value it held. Adding a field with the same handle later doesn't bring the value back.

## Fill in a set

1. Select **Globals**, then the set's name.
2. Fill in the fields and select **Save**.

Changes show up on the site right away.

## Different values per website

With more than one [website](websites.md), a set has the default website's values, and every other website takes them over. To change a value for one website:

1. Choose the website at the top of the admin and open the set. The website's name stands next to the set's title.
2. Select **Change** below the field and enter the website's own value.
3. Select **Save**.

Fields that say **Taken over from the default website.** keep following the default website. **Take over again** drops a website's own value. A set's fields are the same on every website.

## Use globals in templates

Every template is given `globals`: each set under its handle, and each value under its field's handle. A set with the handle `company` and a field `phone` is written like this:

```html
<p>Call us: {{ globals.company.phone }}</p>
```

Values have the same form as an entry's fields: Markdown and rich text arrive as finished HTML, an image field is a picture you can hand to `image()` and `picture()`, and so on. See [What a template can use](site.md#what-a-template-can-use).

A set or a field that doesn't exist is simply empty, so a template can ask for it without breaking:

```html
{% if globals.company.phone %}<p>{{ globals.company.phone }}</p>{% endif %}
```

### Search engine settings in templates

Templates are also given `seo`, which holds the values of the **Search engines** set with whatever the entry on the page replaced:

| Name | What it holds |
| --- | --- |
| `seo.title` | The whole title of the page, such as `About us \| Site name` |
| `seo.page_title` | The page's own title, without the site's name |
| `seo.site_name` | **Site name**, or `APP_NAME` when it's empty |
| `seo.description` | The description, or nothing |
| `seo.image` | The complete address of the picture for shared links, or nothing |
| `seo.image_alt` | The picture's description from **Assets**, or nothing |
| `seo.image_width`, `seo.image_height` | The picture's size in pixels, or nothing |
| `seo.noindex` | `true` when search engines shouldn't list the page |
| `seo.canonical` | The page's one complete address, without anything a link added after a `?`. A later part of a list ends in `?page=2` |
| `seo.type` | `article` for an entry of a collection with a list or a feed, `website` for everything else |
| `seo.locale` | The website's language as Open Graph writes it, such as `de_DE` |
| `seo.published_at`, `seo.modified_at` | When the entry on the page was published and last changed, or nothing on other pages |
| `seo.organization` | Who runs the website, with `name`, `logo` (a complete address, or nothing), and `url`. Nothing when neither a name nor a logo is set |
| `seo.profiles` | The addresses from **Profiles on other sites** |
| `seo.x_handle` | **Account on X** with its `@`, or nothing |
| `seo.icon` | The picture from **Icon of the website**, which you hand to `image()`, or nothing |
| `seo.verification.google`, `seo.verification.bing` | The verification codes, or nothing |
| `seo.json_ld` | The structured data of the page as finished JSON; see [What every page says about itself](seo.md#what-every-page-says-about-itself) |

A layout of your own shows them like this:

```html
<title>{% block title %}{{ seo.title }}{% endblock %}</title>
{% if seo.description %}<meta name="description" content="{{ seo.description }}">{% endif %}
{% if seo.noindex %}<meta name="robots" content="noindex, nofollow">{% endif %}
<link rel="canonical" href="{{ seo.canonical }}">
<meta property="og:url" content="{{ seo.canonical }}">
<meta property="og:type" content="{{ seo.type }}">
<script type="application/ld+json">{{ seo.json_ld|safe }}</script>
```

`seo.json_ld` needs the `safe` filter, since it's JSON and not text. `resources/views/site/layout.html` in a fresh installation shows every tag ferrotta writes.

A template that fills the `title` block itself, as templates written for earlier versions do, keeps its own title.

## Where globals are stored

Each set is a file in `content/globals`, named after its handle: `content/globals/seo.yaml`. The file holds the set's name, its fields, and their values, so you can keep it under version control with the rest of `content`.

## Delete a set

1. Select **Globals**, then **Edit fields** next to the set.
2. Select **Delete set** and confirm.

The set and its values are gone for good. Templates that still ask for them show nothing in their place. If you delete **Search engines**, pages keep their titles and lose the description, the picture, and the switch; create a set with the handle `seo` to get them back.

## What isn't possible yet

- Renaming a set's handle.
- Rules of your own in `robots.txt`. See [Sitemap and robots.txt](site.md#sitemap-and-robotstxt) for what ferrotta writes.
