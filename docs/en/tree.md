# Page tree

A collection can arrange its entries as a tree of pages. A page can then be below another page, and its address says so: the page **Design** below **Services** lives at `/services/design`. Pages also keep the order you give them, which a menu on your site can follow.

A tree suits the pages of a site: services with their details, a company section with team and jobs, or the chapters of a manual. A blog or a list of news doesn't need one.

## Turn on the tree for a collection

1. Select **Collections**, then the collection.
2. Turn on **Arrange entries as a tree of pages**. The switch needs an **Address on the site**; see [Give a collection an address](site.md#give-a-collection-an-address).
3. Select **Save**.

Nothing moves yet: every entry is at the top of the tree and keeps its address.

## Arrange the pages

1. Select the collection under **Collections** in the sidebar, then **Page tree** above the list of entries.
2. Change the tree:

    | To | Do this |
    | --- | --- |
    | Change the order | Drag a page by its handle on the left |
    | Put a page below the page before it | Select the arrow to the right |
    | Move a page up a level | Select the arrow to the left |

    The pages below a page move with it.

3. Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac). Until then, nothing changes on your site.

The tree can be as deep as you like. With more than one [website](websites.md), each has its own tree; choose the website at the top of the admin.

The [home page](site.md#the-home-page) stays at the top and can't have pages below it, since its address is `/`.

If someone added or deleted a page while you were arranging, ferrotta says so and loads the tree again instead of saving.

## Create a page below another

Select the **+** next to a page in the tree. The form for a new entry opens and says which page the new one will be below.

A page created with **New entry** starts at the top of the tree, after the others. Move it from there.

An entry's form shows the pages above it below the **Slug**. To move the page elsewhere, use **Page tree**.

## What happens to addresses

A page's address is made of the slugs of the pages above it and its own: `/services/design/logos`.

- When you move a published page in the tree, or change the slug of a page above it, ferrotta creates a permanent redirect from each old address to the new one. See [Redirects ferrotta creates for you](redirects.md#redirects-ferrotta-creates-for-you).
- When you delete a page, the pages below it move up to where it was, and their old addresses redirect.
- When you turn the tree off, every page goes back to the top, to `/logos`, and the old addresses redirect. The arrangement is kept in case you turn the tree on again.

A draft has its place in the tree like any other page. Published pages below it keep the draft's slug in their address, and the draft's own address shows **Page not found** until it's published.

## The tree in templates

A page's template gets what it needs to show where the page is:

| Name | What it holds |
| --- | --- |
| `breadcrumbs` | The way to the page from the top: each page above it and then the page itself, with `title`, `url`, and `current` (`true` for the page itself). In a collection with an [overview page](site.md#list-a-collections-entries), that page comes first. Collections without a tree get it too |
| `parent` | The page above this one with `id`, `title`, `slug`, and `url`, or nothing at the top |
| `children` | The published pages directly below this one, in their order, each with `id`, `title`, `slug`, and `url` |
| `entry.parent_id`, `entry.depth` | The id of the page above, and how many pages are above this one. Every entry of a tree has both, also in [lists](site.md#lists-of-entries-in-templates) and in the [API](api.md) |

Breadcrumbs above a page's title:

```html
<nav aria-label="Breadcrumb">
    {% for step in breadcrumbs %}
        {% if step.current %}<span aria-current="page">{{ step.title }}</span>
        {% else %}<a href="{{ step.url }}">{{ step.title }}</a> ›{% endif %}
    {% endfor %}
</nav>
```

The pages below the current one, as on an overview of services:

```html
{% if children %}
    <ul>
        {% for child in children %}<li><a href="{{ child.url }}">{{ child.title }}</a></li>{% endfor %}
    </ul>
{% endif %}
```

`entries()` lists a tree in its order with `sort="position"`. A menu of the pages at the top:

```html
{% for page in entries("pages", sort="position") %}
    {% if page.depth == 0 %}<a href="{{ page.url }}">{{ page.title }}</a>{% endif %}
{% endfor %}
```

The structured data ferrotta writes for [search engines](seo.md#what-every-page-says-about-itself) names the pages above a page as its breadcrumbs.

## In the collection's file

`tree: true` in `content/collections/{handle}.yaml` turns the tree on. It needs a `route`. Where each entry is in the tree is stored with the entries in the database, not in the file.

## What isn't possible yet

- Two pages with the same slug in one collection, even below different pages. `/services/contact` and `/contact` need different slugs.
- Choosing the page above in an entry's form, or moving a page to another collection.
- Having the arrangement approved or kept as a draft. A saved tree is live right away, also in collections with [versions](versions.md).
- Bringing a whole branch to another [website](websites.md) at once. An entry made for another website goes below the page its original is below if that website has it, and to the top otherwise.
- Putting imported entries below a page. A [CSV import](import.md) adds them at the top.
- [Menus](navigation.md) that follow the tree by themselves. Build such a menu in a template with `entries()`.
- Folding parts of a large tree in the admin.
