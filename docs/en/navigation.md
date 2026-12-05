# Navigation

A menu is a list of links that your website shows on its pages, such as the main menu at the top or the links in the footer. Under **Navigation** in the sidebar you create menus, fill them with items, and put the items in order.

> [!NOTE]
> What you can do here depends on your role. Arranging a menu's items needs the right **Edit menus**, creating and deleting menus the right **Create and delete menus**. The editor role that comes with ferrotta has the first; see [Roles](users.md#roles).

## See your menus

Select **Navigation** in the sidebar. The list shows each menu's **Name**, its **Handle**, and how many **Items** it has. Select a menu's name, or **Edit**, to open it.

## Create a menu

1. Select **Navigation** in the sidebar, then **New menu**.
2. Enter a **Name** in English, and in German if you use the admin in German.
3. Check the **Handle**. ferrotta suggests one from the English name.
4. Select **Create menu**. The message **The menu was created. Now add its items.** confirms it, and the menu opens.

The handle is the menu's name in [templates](#show-a-menu-on-your-site). It may use lowercase letters, digits, and underscores, starts with a letter, and can't be changed later.

> [!TIP]
> Name your first menu's handle `main`. The layout ferrotta comes with shows the menu called `main` at the top of every page, so it appears on your site without any template work. A menu called `footer` appears the same way, small at the bottom of every page, next to the year and your site's name.

## Add items

An item is one line of the menu. Open the menu and look for **Add an item** below the list.

### A link to an entry

1. Choose the collection the entry belongs to.
2. Select the search field next to it. It lists the collection's entries; type to narrow them down by title.
3. Select the entry. It's added at the end of the menu.

The item shows the entry's title and leads to the entry's page. Both stay up to date: rename the entry or change its slug, and the menu follows.

To show a different text, select the item to open it and fill in **Text in the menu**. Leave it empty to go back to the entry's title.

### A link to a collection's overview page

A collection with an [overview page](site.md#list-a-collections-entries), such as a blog at `/blog`, can be linked as a whole.

1. Choose the collection.
2. Select the search field next to it. The first line of the list is **Overview page of** the collection, with the page's address.
3. Select that line. The item is added at the end of the menu.

The item shows the collection's name and leads to its overview page. Both follow when you rename the collection or change its address. To show a different text, open the item and fill in **Text in the menu**.

The line is only offered for collections whose overview page is turned on.

### A link to any address

1. Select **Link**. A new item opens at the end of the menu.
2. Enter the **Text** visitors see.
3. Enter the **Address**: a page on your site such as `/contact`, or a full address starting with `https://`, `mailto:`, or `tel:`.

### Open an item in a new tab

Select the item to open it and turn on **Open in a new tab**. Visitors then keep your site open while they follow the link, which suits links to other websites. Every item has this switch, whether it leads to an entry or to an address.

## Put items in order

Drag an item by the handle on its left to move it up or down.

To put an item **below** another one, as a second level, drag it to the right while it sits under that item. Drag it back to the left to bring it to the top level again. The two buttons at the right of each item do the same without dragging: **Put below the item above** and **Move back to the top level**.

- A menu has two levels. An item that has items below it can't go below another item itself.
- Moving an item takes the items below it along.
- Removing an item moves the items below it up to the top level.

With the keyboard, move the focus to an item's handle, press <kbd>Space</kbd>, move the item with the arrow keys, and press <kbd>Space</kbd> again to drop it.

Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac), when you're done. Nothing changes on your site before you save.

## Items visitors don't see

A link to an entry only appears on your site while the entry has a page there, and a link to an overview page only while the collection has one. The editor marks the items that are currently hidden:

| Mark | What it means | What to do |
| --- | --- | --- |
| **Not published** | The entry is a draft or scheduled. The item appears by itself once the entry is published | Publish the entry, or wait for its date |
| **No page** | The entry's collection has no address on the site | [Give the collection an address](site.md#give-a-collection-an-address) |
| **Entry deleted** | The entry no longer exists | Remove the item. ferrotta asks for this when you save |
| **No overview page** | The collection's overview page is turned off, or its address has no folder anymore | [Turn on the overview page](site.md#list-a-collections-entries) |
| **Collection deleted** | The collection no longer exists | Remove the item. ferrotta asks for this when you save |

Items below a hidden item are hidden along with it.

## Remove an item

Select the trash icon at the right of the item, then **Save**.

## Rename or delete a menu

To rename a menu, open it, change the **Name**, and select **Save**. The handle stays the same.

To delete it, open it, select **Delete menu** at the bottom right, and confirm. The entries its items lead to stay as they are.

> [!WARNING]
> A deleted menu is gone for good. A template that still asks for it shows nothing in its place.

## A menu of its own for a website

With more than one [website](websites.md), every website shows the default website's menus. A link to an entry leads to that entry's version on the website, and is left out where the website has none; the name of a collection is shown in the website's language.

To give a website different items, or texts in its language:

1. Choose the website at the top of the admin and open the menu. A note above the items says whether the website shows the default website's menu or has its own.
2. Change the items and select **Save**. From now on the website has its own menu, and changes to the default website's menu don't reach it.

When you add a link to an entry here, the search offers the entries of the website you are on.

To go back, select **Use the default website's menu again**. The website's own items are dropped. A menu's name and handle are the same on every website.

## Show a menu on your site

Every page template is given all menus under `nav`, by handle. The menu with the handle `social` is `nav.social`:

```html
{% if nav.social is defined %}
    <ul>
        {% for item in nav.social %}
            <li>
                <a href="{{ item.url }}"{% if item.active %} aria-current="page"{% endif %}>{{ item.title }}</a>
            </li>
        {% endfor %}
    </ul>
{% endif %}
```

Keep the `{% if nav.social is defined %}` around it. Without it, the page fails with an error when the menu doesn't exist, for example after it was deleted.

Each item has:

| Name | What it holds |
| --- | --- |
| `item.title` | The text of the item |
| `item.url` | Where it leads |
| `item.active` | `true` when it leads to the page being shown |
| `item.open` | `true` when one of the items below it leads to the page being shown |
| `item.external` | `true` when the address starts with `http://` or `https://` |
| `item.new_tab` | `true` when **Open in a new tab** is on for the item |
| `item.children` | The items below it, each with the same values. Empty for an item of the second level |

`resources/views/site/layout.html` shows `nav.main` this way, including the second level, which opens when the pointer or the keyboard focus is on its parent. It is styled with Tailwind CSS classes in the template itself. The layout shows `nav.footer` in the footer as one row of links, in which the items of the second level follow their parent. See [Your website](site.md#change-what-a-page-looks-like) for how templates work.

## Menus as files

Each menu is stored as a YAML file in the `content/navigation` folder of your ferrotta installation, named after its handle. The admin writes these files, and you can also edit them by hand or keep them in version control.

```yaml
title:
  en: Main menu
  de: Hauptmenü
items:
  - entry: 3
  - entry: 7
    title: About
    children:
      - entry: 12
  - collection: articles
  - title: GitHub
    url: https://github.com
    new_tab: true
```

- An item has exactly one of `entry`, the entry's number; `collection`, the handle of a collection whose overview page it leads to; or `url` together with `title`.
- You find an entry's number in the address of its page in the admin: `/admin/collections/pages/entries/7/edit`.
- `new_tab: true` opens the item in a new tab. Leave it out otherwise.
- `children` holds the second level. Items there can't have `children` of their own.

When a file has a mistake, the admin and your site's pages show an error page instead of loading, and ferrotta's log says which file and what's wrong.

## What isn't possible yet

- More than two levels.
- Menus that fill themselves, such as every entry of a collection.
- One text per language for a single item. Give the [website a menu of its own](#a-menu-of-its-own-for-a-website) instead.
- Giving an item its own CSS class from the admin. A template can add one, for example for items where `item.external` is `true`.
- A menu on the "not found" page and on the welcome page, which don't use your site's templates.
