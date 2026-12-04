# API

The API lets other applications read your published content: an app, a website built with another tool, or a script. They ask CRUST over the web and get the content back as JSON, a format every programming language reads. Using CRUST this way, with the site built elsewhere, is often called headless.

The API gives out what a visitor of your site could see: published entries, menus, globals, and terms. It only reads; nothing can be changed through it.

> [!NOTE]
> The API's settings are open to administrators and to roles with the right **Settings**; see [Roles](users.md#roles).

## Letting an application in

Open **Settings** in the sidebar and switch to **API**. The page shows the address the API answers at, such as `https://example.com/api/v1`.

An application needs a token, a long secret word it sends with every request:

1. Under **Tokens**, give the token a **Name** that says who uses it, such as "Mobile app".
2. Choose **Create token**.
3. Copy the token that appears. It is shown this once; CRUST keeps only a fingerprint of it and can't show it again.

Make one token per application. The list shows when each one was last used, to the minute. **Delete** takes a token's access away at once, without touching the others. A lost token can't be recovered: delete it and make a new one.

### Opening the API to everyone

**Open to everyone** lets anyone read without a token. That fits a site whose pages are built in the visitor's browser, where a token couldn't be kept secret. Everything the API gives out is public on your site anyway, but leave the switch off when only your own applications should read.

## Sending a request

Send the token in the `Authorization` header, after the word `Bearer`:

```bash
curl -H "Authorization: Bearer crust_your-token" https://example.com/api/v1/collections/articles/entries
```

A request without a valid token is answered with status `401`, something that doesn't exist with `404`, and more than 1000 requests a minute from one address with `429`. To allow more or fewer, set `API_RATE_LIMIT` in `.env` to the number you want and restart CRUST; `0` lifts the limit. Browsers may call the API from any website.

Every answer holds what you asked for under `data`.

### Choosing a website

With several [websites](websites.md), add `?site=` with a website's handle to read that website's content, such as `?site=de`. Without it, the default website answers.

## What you can read

Each address below follows the API's address, such as `https://example.com/api/v1`.

| Address | What it gives |
| --- | --- |
| `/websites` | The websites, the default one first, with handle, title, language, and address |
| `/collections` | The collections with handle, title, and the address of their list page |
| `/collections/{collection}/entries` | A collection's published entries |
| `/collections/{collection}/entries/{id}` | One published entry |
| `/globals` | The values of all global sets, by the set's handle |
| `/globals/{set}` | The values of one global set |
| `/navigation` | All menus with their items, by the menu's handle |
| `/navigation/{menu}` | The items of one menu |
| `/taxonomies/{taxonomy}/terms` | The terms of a taxonomy |

### Entries

An entry comes with `id`, `title`, `slug`, `url` (its page on your site, or nothing when its collection has no pages), `published_at`, and the value of each of its fields under the field's handle. The values are the ones [templates](site.md) get: Markdown arrives as HTML, a picture with its address and description, and linked entries and terms with their titles and addresses.

The list comes in pages of 25 entries, the one published last first. Change that with:

| Addition | What it does |
| --- | --- |
| `page=2` | Gives the second page |
| `per_page=50` | Sets how many entries a page holds, up to 100 |
| `sort=title` | Orders by `title`, `published_at`, or `updated_at`; a `-` in front, as in `-updated_at`, turns the order around |
| `slug=about-us` | Gives only the entry with this slug |

Next to `data`, the answer holds `meta` with `page`, `per_page`, `pages` (how many pages there are), and `total` (how many entries there are).

Drafts, entries scheduled for later, and entries that aren't published are never given out.

## What isn't possible yet

- Nothing can be created, changed, or deleted through the API.
- Drafts and unpublished entries can't be read, not even with a token.
- Entries can't be filtered by their fields or by a term, and the site's search can't be asked.
- Assets and forms have no addresses of their own; pictures and files arrive as part of the entries that use them.
- A token reads everything the API offers; it can't be limited to some collections or websites, and it doesn't expire.
- The API isn't offered as GraphQL.
