# API

The API lets other applications read your published content: an app, a website built with another tool, or a script. They ask ferrotta over the web and get the content back as JSON, a format every programming language reads. Using ferrotta this way, with the site built elsewhere, is often called headless.

The API gives out what a visitor of your site could see: published entries, menus, globals, and terms. It only reads; nothing can be changed through it. ferrotta can also [tell your application when content changes](#hearing-about-changes) and [show drafts in its preview](#previewing-drafts).

> [!NOTE]
> The API's settings are open to administrators and to roles with the right **Settings**; see [Roles](users.md#roles).

## Letting an application in

Open **Settings** in the sidebar and switch to **API**. The page shows the address the API answers at, such as `https://example.com/api/v1`.

An application needs a token, a long secret word it sends with every request:

1. Under **Tokens**, give the token a **Name** that says who uses it, such as "Mobile app".
2. Choose **Create token**.
3. Copy the token that appears. It is shown this once; ferrotta keeps only a fingerprint of it and can't show it again.

Make one token per application. The list shows when each one was last used, to the minute. **Delete** takes a token's access away at once, without touching the others. A lost token can't be recovered: delete it and make a new one.

### Opening the API to everyone

**Open to everyone** lets anyone read without a token. That fits a site whose pages are built in the visitor's browser, where a token couldn't be kept secret. Everything the API gives out is public on your site anyway, but leave the switch off when only your own applications should read.

## Sending a request

Send the token in the `Authorization` header, after the word `Bearer`:

```bash
curl -H "Authorization: Bearer ferrotta_your-token" https://example.com/api/v1/collections/articles/entries
```

A request without a valid token is answered with status `401`, something that doesn't exist with `404`, and more than 1000 requests a minute from one address with `429`. To allow more or fewer, set `API_RATE_LIMIT` in `.env` to the number you want and restart ferrotta; `0` lifts the limit. Browsers may call the API from any website.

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
| `/addresses?url=/about-us` | What your site has at an address |
| `/globals` | The values of all global sets, by the set's handle |
| `/globals/{set}` | The values of one global set |
| `/navigation` | All menus with their items, by the menu's handle |
| `/navigation/{menu}` | The items of one menu |
| `/taxonomies/{taxonomy}/terms` | The terms of a taxonomy |

### Entries

An entry comes with `id`, `title`, `slug`, `url` (its page on your site, or nothing when its collection has no pages), `published_at`, and the value of each of its fields under the field's handle. In a collection with a [page tree](tree.md), it also has `parent_id` and `depth`. The values are the ones [templates](site.md) get: Markdown arrives as HTML, a picture with its address and description, and linked entries and terms with their titles and addresses.

The list comes in pages of 25 entries, the one published last first. Change that with:

| Addition | What it does |
| --- | --- |
| `page=2` | Gives the second page |
| `per_page=50` | Sets how many entries a page holds, up to 100 |
| `sort=title` | Orders by `title`, `published_at`, or `updated_at`; a `-` in front, as in `-updated_at`, turns the order around |
| `slug=about-us` | Gives only the entry with this slug |
| `fields=title,url` | Gives only these fields of each entry, and its `id` |
| `filter[topics]=rust` | Gives only the entries that meet a condition; see [Filtering entries](#filtering-entries) |

`fields` also works when you ask for one entry.

Next to `data`, the answer holds `meta` with `page`, `per_page`, `pages` (how many pages there are), and `total` (how many entries there are).

Drafts, entries scheduled for later, and entries that aren't published are never given out, except to a [preview](#previewing-drafts).

### Filtering entries

Add `filter[…]` with the handle of a field to get only the entries whose field holds a value. Several filters narrow the list down together.

| Addition | What it finds |
| --- | --- |
| `filter[featured]=true` | Entries whose field holds exactly this value |
| `filter[featured:not]=true` | Entries whose field doesn't hold it |
| `filter[body:contains]=flour` | Entries whose field holds this text somewhere, in capitals or not |
| `filter[rating:gt]=3` | Entries whose field holds more; `gte` means at least, `lt` less, and `lte` at most |

Numbers are compared as numbers and everything else as text, which also puts dates in order: `filter[published_at:gte]=2026-01-01` finds what was published this year. Besides the fields, `title`, `slug`, and `published_at` can be filtered.

A field that holds terms is filtered by a term's slug, as in `filter[topics]=rust`, a field with options by the option's value, and a field that links entries by an entry's id. With several of them in the field, one match is enough.

A switch that was never turned on holds nothing, so `filter[featured]=false` doesn't find it; ask for `filter[featured:not]=true` instead. A filter by a field the collection doesn't have finds nothing.

### What's at an address

A site built elsewhere knows the address a visitor asked for, not an entry's id. `/addresses` with `?url=` tells what your site has there. The address is the one visitors use, such as `/articles/bread` or `/de/artikel/brot`, and picks the website by itself; a whole address starting with `https://` works too.

The answer names the `site` and a `type`:

| Type | What comes with it |
| --- | --- |
| `entry` | The handle of its `collection` and the `entry`, as in the list of entries |
| `collection` | The `collection` whose list of entries is at the address |
| `term` | The handle of its `taxonomy` and the `term` |
| `taxonomy` | The handle of the `taxonomy` whose list of terms is at the address |
| `redirect` | Where the address leads `to`, and the `status`, 301 or 302; see [Redirects](redirects.md) |

An address with nothing behind it is answered with `404`.

## Hearing about changes

A site built elsewhere often keeps finished pages and has to learn when to build them anew. A webhook is an address ferrotta sends a message to whenever published content changes.

1. Open **Settings**, switch to **API**, and enter the **Address** under **Webhooks**. It has to start with `https://` or `http://`.
2. Choose **Add webhook**.
3. Copy the secret that appears. It is shown this once.

The list shows what each address answered last, and when. **Delete** stops the messages.

Each message is sent as JSON with `event`, `sent_at`, and `data`:

| Event | When it's sent | What `data` holds |
| --- | --- | --- |
| `entry.published` | An entry went live, by hand or on schedule | `id`, `collection`, `site`, `slug`, `title`, `url` |
| `entry.updated` | A live entry changed | The same |
| `entry.unpublished` | A live entry was taken back | The same |
| `entry.deleted` | A live entry was deleted | The same |
| `term.created`, `term.updated`, `term.deleted` | A term changed | `id`, `taxonomy`, `slug`, `title` |
| `global.updated`, `global.deleted` | A global set was saved or deleted in the admin | `handle` |
| `menu.updated`, `menu.deleted` | A menu was saved or deleted in the admin | `handle` |

Changes to drafts send nothing, since visitors never saw them.

The event's name is also in the header `X-Ferrotta-Event`. The header `X-Ferrotta-Signature` holds `sha256=` followed by the HMAC-SHA256 of the message's body, made with the webhook's secret. Compute the same on your side and compare, so nobody else can send you messages in ferrotta's name.

A message that isn't answered with success within 10 seconds is sent again after 10 seconds, and once more a minute later. Messages are sent by the queue worker, so it has to run; see [Running ferrotta on a server](deployment.md#the-server-and-the-queue-worker).

## Previewing drafts

Out of the box, **Preview** in an entry draws the page with this installation's templates. When your site is built elsewhere, let the preview open there:

1. Open **Settings**, switch to **API**, and enter the **Preview address** of your site under **Preview**, such as `https://example.com/api/preview?collection={collection}&id={id}&token={token}`.
2. Choose **Save**.

From then on, every saved entry has **Preview** at the top right, in collections without an address on the site too. It opens your address with `{collection}`, `{id}`, `{slug}`, and `{site}` replaced by the entry's values, and `{token}` by a token made for this entry.

Your site reads the entry with that token:

```bash
curl -H "Authorization: Bearer ferrotta_your-token" "https://example.com/api/v1/collections/articles/entries/12?preview=the-token"
```

With a valid `preview`, the entry is given out as it was last saved, whether it's published or not, including changes that aren't live yet. The token works for this one entry and for one hour. A link made with [**Share preview**](entries.md#share-a-preview) opens your preview address in the same way, with a token that works for 7 days.

Empty the field and save to preview with this installation's own pages again.

## What isn't possible yet

- Nothing can be created, changed, or deleted through the API.
- Drafts and unpublished entries can only be read one at a time, through a preview; they can't be listed.
- The site's search can't be asked.
- Filters can't look into the rows of a group or into blocks, and can't be joined with "or".
- A webhook gets every message; it can't be limited to some events, and a message can't be sent again by hand.
- With a preview address set, the live preview next to the form is switched off, since it draws this installation's templates.
- Assets and forms have no addresses of their own; pictures and files arrive as part of the entries that use them.
- A token reads everything the API offers; it can't be limited to some collections or websites, and it doesn't expire.
- The API isn't offered as GraphQL.
