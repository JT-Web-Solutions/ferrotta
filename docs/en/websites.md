# Websites

A website is one version of your site with its own content, such as one per language. All websites share your collections, their fields, and your templates. This page explains how to add a website, how to bring entries to it, and how its pages get their addresses.

Every installation has one website, the **default** website. As long as it is the only one, nothing in the admin mentions websites.

> [!NOTE]
> Websites are managed under **Settings**, which is open to administrators and to roles with the right **Settings**; see [Roles](users.md#roles).

## How websites work

- An entry belongs to one website. It appears on another website only after you created it for that website; nothing shows up there by itself.
- An entry that was created from an entry of the default website takes over that entry's values. You change only the fields that should differ, such as the translated texts, and everything else follows the default website, also when it changes later.
- Title, slug, publication, and template are always the entry's own. A new entry for a website starts as a draft, so nothing untranslated goes live by accident.
- [Global values](globals.md#different-values-per-website) work the same way: a website takes over the default website's values and changes single ones. A [menu](navigation.md#a-menu-of-its-own-for-a-website) is shared until a website gets its own.
- Pictures and files are shared. An asset has one description for all websites.

## Add a website

1. Select **Settings** in the sidebar, then **Websites**, then **Add website**.
2. Enter a **Name**, such as `English`. The admin uses it wherever you choose between websites.
3. Check the **Handle**. ferrotta suggests one from the name. It may contain lowercase letters, digits, and underscores, and can't be changed later.
4. Enter the **Language** as a language tag, such as `en`, `de`, or `en-GB`. It tells browsers and search engines which language the pages are in.
5. Enter the **Address**; see [Addresses](#addresses).
6. Select **Add website**.

The new website has no entries yet. Its addresses answer with "page not found" until you publish entries for it.

### Addresses

A website's address is what the addresses of all its pages start with:

| Address | What it means | An entry's page |
| --- | --- | --- |
| `/en` | A folder of your site | `https://example.com/en/blog/hello` |
| `https://example.fr` | A domain of its own | `https://example.fr/blog/hello` |
| `https://example.com/fr` | A folder of one domain only | `https://example.com/fr/blog/hello` |

- A path may contain lowercase letters, digits, hyphens, and underscores. `/admin`, `/img`, `/storage`, `/build`, and `/locale` are taken by ferrotta itself.
- For a domain of its own, the domain has to point to your server like your main domain does. ferrotta doesn't set that up.
- The default website has no address to enter: it answers every address that no other website answers.

### Change the default website

Select **Settings**, then **Websites**, then the website marked **Default**. You can change its name and its language. Until you do, its language is the one [chosen during installation](installation.md#choose-the-language), or `SITE_LOCALE` in `.env` where none was chosen, and its name comes from `APP_NAME`.

## Switch between websites

As soon as there are two websites, a menu with the name of the current website appears at the top of the admin, next to the language menu. Select another website there, and the lists of entries show that website's entries. New entries are created for the website you are on.

With ten websites or more, the menu has a search box. Type part of a website's name, handle, language, or address; <kbd>Enter</kbd> chooses the website when only one is left.

You see the websites your role works on; see [Limit a role to websites](users.md#limit-a-role-to-websites). With a single website left, the menu is hidden.

The admin's own language is independent of this: you can work on the French website with the admin in German.

## Bring an entry to another website

There are two ways, and both lead to the same result:

- **From the list:** switch to the website and open a collection. Below its entries, **Not yet on "…"** lists the entries of the default website that the website doesn't have. Select **Create** next to one.
- **From the entry:** open an entry of the default website. The **Websites** box on the right shows every website; select **Create** next to the one you want.

ferrotta creates a draft with the title and slug of the original and opens it. From the **Websites** box you can jump between the versions of an entry with **Open**.

### Change what should differ

In an entry that was created this way, every field says where its value comes from:

| Below the field | What it means |
| --- | --- |
| **Taken over from the default website.** | The field shows the default website's value and can't be edited. Select **Change** to give it its own value, starting from the one it shows |
| **Has its own value on this website.** | The field keeps what you enter here, whatever happens on the default website. Select **Take over again** to drop it and follow the default website again |

1. Change the **Title** and, if you like, the **Slug** on the right.
2. Select **Change** below each field you want to translate, and enter the text.
3. Turn on **Published** and select **Save**.

A field marked as required may stay taken over, as long as the default website has a value for it.

### Entries for one website only

Select **New entry** while you are on another website than the default one, and the entry exists on that website only. It takes nothing over, and it can't be brought to other websites.

## Delete entries and websites

- Deleting an entry of another website removes only that version.
- Deleting an entry of the default website leaves the versions on other websites in place. They keep the values they had taken over and stand on their own from then on.
- To delete a website, select **Settings**, then **Websites**, the website, and **Delete website**. Its entries are deleted with it, for good. The default website can't be deleted.

## Websites in templates

Templates are shared, so one template draws a page for every website. These values tell it which website it is drawing for:

| Name | What it holds |
| --- | --- |
| `site.locale` | The website's language, such as `en-GB`. `layout.html` puts it into `<html lang>` |
| `site.handle` | The website's handle, such as `default` or `en` |
| `site.title` | The website's name, such as `English` |
| `site.url` | The address of the website's home page, such as `/en` |

Everything else follows the website by itself:

- `entry.url`, `collection.url`, and the addresses in [menus](navigation.md) and of linked entries start with the website's address.
- [`entries()`](site.md#lists-of-entries-in-templates) and overview pages list the entries of the website being shown.
- Labels of select options and the collection's name are shown in the website's language where they have a text for it. English and German texts can be entered.
- A link to an entry, in a menu or in a field, leads to that entry's version on the website being shown. Where the website has no published version, the link is left out.

To show something on one website only, compare the handle:

```html
{% if site.handle == "en" %}<p>Prices include VAT.</p>{% endif %}
```

### Link the versions of a page

`translations` lists the same page on every website that has it published, the page being shown included, in the order of the websites. On an overview page it lists the overview page of every website.

| Name | What it holds |
| --- | --- |
| `translation.title` | The website's name, such as `English` |
| `translation.locale` | The website's language, such as `en-GB` |
| `translation.handle` | The website's handle |
| `translation.url` | The page's address on that website |
| `translation.absolute_url` | The same address with the domain |
| `translation.current` | `true` for the page being shown |

The stock `layout.html` uses the list twice, each time only when it has more than one item:

- In the header it shows a link per website, which is your site's language switcher. Name your websites the way the links should read, such as `Deutsch` and `English`.
- In the page's `<head>` it writes a `<link rel="alternate" hreflang="…">` for each version, which tells search engines that the pages belong together.

A switcher of your own is a loop:

```html
{% for translation in translations %}
    <a href="{{ translation.url }}" hreflang="{{ translation.locale }}"{% if translation.current %} aria-current="true"{% endif %}>{{ translation.title }}</a>
{% endfor %}
```

A page that exists on one website only has a single item, so the stock layout shows no switcher there.

The [sitemap](site.md#sitemap-and-robotstxt) lists the pages of every website that is reached under the domain it was asked on.

## What isn't possible yet

- A link to another website's home page from a page that the other website doesn't have. `translations` leaves that website out.
- Different fields, collections, or templates per website.
- An `x-default` entry among the `hreflang` links.
- Bringing an entry to a website automatically, or several entries at once.
- Taking values over from another website than the default one, or moving an entry to another website.
- Descriptions of pictures per language.
- Translating the texts in your templates. Use `site.handle` or `site.locale` to choose between them.
