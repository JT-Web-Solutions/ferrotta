# Settings

**Settings** in the sidebar is where you look after the installation itself: the page cache that makes your site fast, the logo, the websites, the search, tracking, how email is sent, the API, backups, what the server runs on, and the license. It has ten sections, which you switch between at the top of the page.

> [!NOTE]
> **Settings** is open to administrators and to roles with the right **Settings**; see [Roles](users.md#roles).

## Page cache

Without a cache, ferrotta builds a page every time someone asks for it. With the cache on, it builds each page once and answers every later visitor with the stored copy, which is much faster and spares the server.

### Turn the cache on

1. Select **Settings**. The **Page cache** section opens.
2. Turn on **Keep pages in the cache**.
3. Enter how long a page is kept under **Keep a page for (minutes)**. After this time the page is built again the next time someone asks for it. Any number from 1 to 10080 (one week) works; 60 is a good start.
4. Select **Save**.

The cache starts empty and fills as visitors open pages.

### When the cache is emptied

You rarely need to think about outdated pages:

- Every change you save anywhere in the admin empties the cache: an entry, a collection, a menu, a global set, an asset, or these settings.
- When a [scheduled entry](entries.md#scheduled-entries) is published, the cache is emptied as well.
- A page that reaches the age you set is built again.

Changes made outside the admin don't empty it. After editing a template, the stylesheet, or a file in `content` by hand, clear the cache yourself.

### Clear the cache

Select **Clear cache**. Every page is built again the next time it's asked for.

From the terminal, which is handy after a deployment:

```sh
cargo run -- pages:clear
```

### Warm the cache

Right after the cache was emptied, the first visitor to each page waits for it to be built. Warming does that work in advance: select **Warm cache**, and ferrotta builds every page of the site and stores it. That covers each published entry's page and every part of each overview page.

The work runs in the background, so you can go on in the admin right away; on a site with many pages it takes a few minutes. Until a page is stored, it's drawn for its visitor as before. The button is available once the cache is turned on and saved.

The background work is done by the [queue worker](deployment.md#the-server-and-the-queue-worker), which also sends email and publishes scheduled entries. While it isn't running, the cache isn't warmed.

From the terminal:

```sh
cargo run -- pages:warm
```

### Make the smaller pictures in advance

A page offers each picture in several widths, and a browser loads the one that fits its screen. Each of these smaller copies is made the first time a browser asks for it, so the first visitor waits a little for every new picture. Warming can make them in advance:

1. Turn on **Also make the smaller copies of pictures when warming** above **Save**.
2. Select **Save**, then **Warm cache**.

Once the pages are stored, the queue worker makes the copies they offer up to 1280 pixels wide, one picture after the other. Wider copies are only asked for by large screens and are still made the first time one does. Copies that are kept already aren't made again, so the next warming only makes those of new or replaced pictures.

On a site with many pictures this takes a while and keeps the server busy, which is why it's off unless you turn it on. Warming from the terminal makes the copies as well when the setting is on.

### See what the cache holds

Below the buttons, **What the cache holds** shows:

- **Pages**: how many of the site's pages are stored right now, out of all it has. Counting takes a moment on a large site, so the number appears shortly after the page.
- **Warming**: while a warming waits for the queue worker or runs, how far it has got, updated every few seconds; afterwards, when the last one finished, how many pages it stored, and how long it took. **Warm cache** can't be selected again until a warming, and the pictures it hands on, are done.
- **Pictures**: how many smaller copies of pictures are kept, and of how many pictures. They aren't part of the page cache: a copy is made the first time a browser asks for it, or [in advance](#make-the-smaller-pictures-in-advance), and kept from then on, so clearing the page cache leaves them in place. While copies are made in advance, it shows how many pictures are done; afterwards, when that last finished and for how many pictures, and how many couldn't be read. If copies of an earlier warming are still waiting when you warm again, they're dropped, so the new warming doesn't wait behind them in the queue, and it makes the copies still missing itself. See [Smaller and cropped pictures](site.md#smaller-and-cropped-pictures) for where they're kept.

A warming that waits for longer than an hour, because no queue worker is running, is no longer shown. Neither is one that has said nothing for ten minutes, such as one a deployment stopped halfway: **Warm cache** can be selected again then, and warming starts over.

### What is kept

- The pages of published entries and the overview pages of collections.
- Not the admin, not pictures and other files, and not "not found" pages.

### Check that the cache works

Every page of the site says in a response header whether it came from the cache. Open your browser's developer tools, load a page, and look for `x-page-cache` among the response headers, or ask from the terminal:

```sh
curl -sI https://example.com/ | grep -i x-page-cache
```

- `miss` means the page was built for this request and is kept from now on.
- `hit` means the page came from the cache.
- Without the header, the cache is off, or the address is one that is never kept.

ferrotta doesn't tell browsers or a CDN to keep pages, so a change shows up for every visitor right away.

The cache lives in the cache store your installation uses, which is the database unless `CACHE_STORE` in `.env` says otherwise, even when `.env` doesn't name one. The settings themselves are kept in `content/settings.yaml`.

> [!NOTE]
> With `CACHE_STORE=memory`, every process has a cache of its own. Clearing from the terminal or publishing a scheduled entry then doesn't reach the pages the web server holds. Keep the default, `database`, or use `redis`.

> [!NOTE]
> While the development server (`npm run dev`) is running, cached pages last only until the application restarts, and warming from the terminal doesn't reach the web server. Stop the development server to work with the cache as visitors get it.

## Logo

The **Logo** section gives the admin your own logo. It appears in two places:

- above the form on the sign-in page, and on the pages for a forgotten password,
- very small at the top left of the admin, next to the name.

Without a logo, both places show the name of the installation, from `APP_NAME` in `.env`, as they did before.

### Upload a logo

1. Select **Settings**, then **Logo**.
2. Choose a file under **Picture**.
3. Select **Upload logo**.

The logo is shown right away, also to everyone else who uses the admin. A few details worth knowing:

- ferrotta takes PNG, JPEG, GIF, BMP, WebP, and SVG pictures of at most 2 MB. Anything else is turned down with **Upload a JPEG, PNG, GIF, BMP, WebP, or SVG image.** or **The logo may be at most 2 MB.**
- A picture with a transparent background that is wider than tall, or square, works best. On the sign-in page it is shown at most 64 pixels high and 224 pixels wide; in the sidebar at most 32 pixels high and 96 pixels wide.
- An SVG is cleaned before it's stored, so scripts in it never run.
- The file is public, because the sign-in page shows it to people who aren't signed in. It is not part of the [asset library](assets.md).

### Replace or remove the logo

To replace the logo, choose another file and select **Replace logo**. The old file is deleted.

To go back to the name, select **Remove logo**.

## Websites

The **Websites** section lists the websites your installation serves, such as one per language, and is where you add, change, and delete them. [Websites](websites.md) explains how they work.

## Search

The **Search** section shows what searches your site, the database or a search service, and how many pages the search knows. **Rebuild the search** writes all of it anew, which is only needed after files or the database were changed by hand. See [Search and feeds](search.md).

## Tracking

The **Tracking** section sets up the services that count your visitors: Matomo, Fathom Analytics, and Google Analytics. Your pages then ask visitors for their consent. See [Tracking and consent](tracking.md).

## Email

The **Email** section shows how ferrotta sends email, exactly as the `.env` file on the server says: the mailer, the sender, and the mailer's own values such as the SMTP server. Passwords and keys are never shown; the page only says **Set (hidden)** or **Not set**.

You can't change these values in the admin. Edit `.env` on the server and restart ferrotta; see [Email](email.md).

### Send a test email

1. Enter an address under **Send to**. Your own is filled in.
2. Select **Send test email**.

The email is sent right away, without the queue worker. When your provider accepts it, a message says so. When it doesn't, the provider's answer appears below the field, which usually names the cause, such as a wrong password. To keep the form from being used to flood someone, it sends at most five emails a minute.

While the mailer is `log`, the page says so, and the test is written to the log instead of being sent.

## API

The **API** section decides who may read your published content from other applications: everyone, or only those with a token you made here. It's also where you set up webhooks and where previews open. [API](api.md) explains how it works.

## Backups

The **Backups** section creates, downloads, restores, and deletes backups of your site. [Back up your site](deployment.md#back-up-your-site) explains what a backup holds and how each of these works. With a [MySQL database](deployment.md#use-a-mysql-database), the section only says that ferrotta can't back it up.

## System

The **System** section lists what the installation runs on: the versions of ferrotta, Laravel for Rust, and the Rust compiler, the environment, the server's operating system, which database, cache, queue, and mailer are in use, and how much content there is. Nothing in the list is secret.

It's the first thing to copy when you ask for help or report a problem.

## License

The **License** section shows the version you run and the text of the license ferrotta is published under. ferrotta is open-source software under the MIT license, so there is no license key to enter. Below, **Packages ferrotta is built on** lists the open-source packages ferrotta contains, each with its own license.

## What isn't possible yet

- Changing email settings or other values from `.env` in the admin.
- Leaving single pages out of the cache, or emptying only part of it.
- Warming the cache automatically after it was emptied.
- Viewing the log files in the admin.
