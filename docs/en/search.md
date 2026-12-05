# Search and feeds

Your website has a search that visitors use to find pages by their words, and each collection can offer a feed that tells feed readers about new entries. The search works without any setup; a feed is switched on per collection.

## The search on your site

Every website has a search at `/search`, such as `https://example.com/search`. A website with an address of its own, such as `/de`, has it at `/de/search`. The stock layout shows a search field at the top of every page.

The search finds every published entry whose collection has an [address on the site](site.md#give-a-collection-an-address). It reads the entry's title and the text of its **Text**, **Textarea**, **Rich text**, and **Markdown** fields, including those inside repeating groups and content blocks.

- Every word a visitor types has to appear in the entry, in any order. Upper and lower case make no difference, and part of a word is enough: `bak` finds "baking".
- Entries with the words in their title come first, then those that use the words most often, then the newest.
- Each result shows the entry's title, the part of its text around the first word, and the name of its collection. Ten results fit on one page.
- Each website searches its own entries only.
- While a visitor types into the search field at the top of a page, a list below it offers the six best matches with their titles and collections. It appears from the second letter on. Selecting a match opens its page; the arrow keys and <kbd>Enter</kbd> work too, and <kbd>Enter</kbd> without a chosen match shows all results.

Drafts, scheduled entries, and entries of collections without an address are never found. Neither are entries that turn on a `noindex` field; see [Sitemap and robots.txt](site.md#sitemap-and-robotstxt).

If one of your entries has a page at `/search`, visitors see that page and the search isn't reachable.

### Change what the search looks like

The page of results is drawn by the template `resources/views/site/search.html`, and the search field at the top of every page is part of `resources/views/site/layout.html`. Both are [templates](site.md#change-what-a-page-looks-like) you can change. They can use:

| Name | What it holds |
| --- | --- |
| `search_url` | The address of the website's search. Every page has it, so a form can send its `q` field there |
| `search_suggestions_url` | The address that answers what to offer while a visitor types. Every page has it |
| `search.query` | What the visitor searched for |
| `search.total` | How many entries were found |
| `search.results` | The entries on this page of results. Each is an entry as [lists](site.md#lists-of-entries-in-templates) show it, with its `title`, `url`, and fields, plus `excerpt` and the name of its `collection` |
| `pagination` | The page of results, as on an [overview page](site.md#a-template-for-one-collections-overview-page) |

A search form of your own, anywhere in a template:

```html
<form action="{{ search_url }}" method="get" role="search">
    <input type="search" name="q" placeholder="Search">
</form>
```

The list of matches below the stock search field is made of three things: the attribute `data-search-suggestions="{{ search_suggestions_url }}"` on the form, a list with `role="listbox"` inside it, and a `<template>` in that list that holds one match. The script `resources/js/site.ts` copies the template for every match and fills the elements marked `data-suggestion-title` and `data-suggestion-collection`. Change the template's markup and classes in `layout.html` to change how matches look, or remove the attribute to do without the list.

The address answers with JSON, so a script of your own can use it too: `/search/suggestions?q=bak` gives a list of up to six matches, each with `title`, `url`, and `collection`.

### Keep the search up to date

The search follows every change made in the admin: publishing, editing, unpublishing, and deleting an entry, and changes to a collection's fields.

After you changed collection files or the database by hand, rebuild it: under **Settings**, select **Search**, then **Rebuild the search**. The same page shows how many pages the search knows. From the terminal:

```shell
laravel search:rebuild
```

### Use a search service

By default, the search runs in ferrotta's own database. That needs no setup and is the right choice for most sites.

A search service such as [Meilisearch](https://www.meilisearch.com) adds what a database can't do: it forgives typing mistakes, weighs results more finely, and stays fast with many thousands of pages. You run the service yourself or rent it. To switch:

1. Add the service to `.env`:

   ```ini
   SEARCH_ENGINE=meilisearch
   MEILISEARCH_HOST=http://127.0.0.1:7700
   MEILISEARCH_KEY=your-key
   ```

2. Restart ferrotta, then set up the service and give it every page: under **Settings**, select **Search**, then **Rebuild the search**. Or from the terminal:

   ```shell
   laravel search:rebuild
   ```

Rebuilding creates the service's indexes, tells it how ferrotta searches them, and sends it every page. Until you've done that, and whenever the service can't be reached, ferrotta answers searches from its own database, so the search keeps working.

ferrotta keeps two indexes in the service: `search_documents` for your site's search and `admin_search_documents` for the [search in the admin](admin.md#search-the-admin). If other applications use the same service, set `SEARCH_PREFIX` in `.env`, such as `SEARCH_PREFIX=ferrotta_`, before you rebuild; the indexes are then called `ferrotta_search_documents` and `ferrotta_admin_search_documents`.

From then on, ferrotta sends the service every change to an entry. **Settings**, **Search** shows which service answers the searches. With a service, a search matches whole words and the beginnings of words, not parts in the middle of a word.

To go back, remove `SEARCH_ENGINE` from `.env` and restart ferrotta.

`SEARCH_ENGINE=typesense` works the same way with `TYPESENSE_HOST`, `TYPESENSE_PORT`, `TYPESENSE_PROTOCOL`, and `TYPESENSE_API_KEY`.

## Feeds

A feed lists a collection's newest entries in a format that feed readers and other websites understand. People subscribe to it and learn about new entries without visiting your site.

### Offer a feed for a collection

1. Select **Collections** in the sidebar, then **Edit blueprint** next to the collection.
2. Turn on **Feed**. The collection needs an **Address on the site**.
3. Select **Save**.

The feed lives next to the entries' pages: `/blog/feed.xml` for a collection with the address `/blog/{slug}`, and `/feed.xml` for one with `/{slug}`. Two collections whose pages share a folder can't both offer a feed. Each [website](websites.md) has the feed with its own entries, such as `/de/blog/feed.xml`.

### What a feed holds

The feed is an Atom feed with the collection's 30 newest published entries, the newest first. For each entry it gives the title, the address of its page, when it was published and last changed, and a summary: the entry's `meta_description` if its collection has such a field and the entry fills it in, otherwise the beginning of its text.

Drafts, scheduled entries, and entries that turn on a `noindex` field are left out.

### Help readers find the feed

The stock layout names every feed of the website in the head of each page, so browsers and feed readers find it from any page's address. In a template of your own, `feeds` holds them, each with its `title`, `url`, and `absolute_url`:

```html
{% for feed in feeds %}
    <a href="{{ feed.url }}">{{ feed.title }} (feed)</a>
{% endfor %}
```

## What isn't possible yet

- Searching terms, forms, or the content of files such as PDFs. The search knows entries only.
- Leaving single collections or fields out of the search, other than by the `noindex` field of an entry.
- Marking the words that were searched for in the results.
- Feeds in RSS or JSON format, feeds with the whole content of an entry, and one feed for several collections or for a term.
- Changing how many entries a feed or a page of results holds.
