# ferrotta documentation

ferrotta is a content management system. You install it on a server, sign in to its admin in your browser, and manage your website's content there.

> [!NOTE]
> ferrotta is at an early stage. Today you can install it, create users, sign in, manage passwords, switch the admin's language, create collections with their own fields, edit, publish, and schedule their entries, show published entries as pages of your website, list a collection's entries on an overview page, build its menus, sort entries by topics or tags, let visitors search your site and subscribe to feeds, redirect old addresses to new ones, keep drafts and versions of entries and have them approved before they're published, set values the whole site shares, such as what search engines see, keep finished pages in a cache, manage its pictures, videos, and files in folders and containers, on your server or in an S3 bucket, build forms for your visitors and read what they send, run several websites with their own content, such as one per language, and let other applications read your content through an API. These pages describe only what works now and grow with each release.

## Getting started

- [Installation](installation.md): set up ferrotta, create your first user, and open the admin.
- [Docker and downloads](packages.md): run ferrotta from its Docker image or a ready-made download, without building it.

## Using the admin

- [Signing in and out](signing-in.md): sign in, stay signed in, and what to do when sign-in fails.
- [Passwords](passwords.md): change your password, reset a forgotten one, or set one from the terminal.
- [Two-factor sign-in](two-factor.md): protect your account with a code from an app on your phone.
- [Finding your way around](admin.md): the sidebar, the dashboard, and changing the language.

## Working with content

- [Collections](collections.md): create the kinds of content your site has and arrange their fields.
- [Entries](entries.md): create, edit, publish, schedule, and delete content.
- [Importing entries](import.md): create many entries at once from a CSV file.
- [Versions and approvals](versions.md): save changes as drafts, go back to earlier versions, and have entries approved before they're published.
- [Your website](site.md): give entries an address, and change how their pages look with templates.
- [Page tree](tree.md): put pages below other pages, give them an order, and show breadcrumbs.
- [Search and feeds](search.md): let visitors search your site, and offer a collection's newest entries as a feed.
- [Navigation](navigation.md): build your site's menus and put their items in order.
- [Globals](globals.md): set values every page shares, such as the site's name and description for search engines.
- [Search engines](seo.md): see what your pages tell search engines and social networks, change it for one entry, and find pictures without a description.
- [Tracking and consent](tracking.md): count your visitors with Matomo, Fathom Analytics, or Google Analytics, and ask them for their consent first.
- [Redirects](redirects.md): send visitors of an old address on to a new one, and keep addresses working when an entry moves.
- [Taxonomies](taxonomies.md): sort entries by topics or tags, and give each term a page that lists its entries.
- [Forms](forms.md): let visitors write to you with forms in one or several pages, and read, export, and pass on what they sent.
- [Websites](websites.md): run your site in several languages or versions, and bring entries from one to another.
- [Assets](assets.md): upload pictures, videos, and files, sort and tag them, describe them, crop them, set focal points, and keep them on your server or in S3.

## Managing your site

- [Users](users.md): invite other people to the admin and decide what they may do.
- [Activity](activity.md): see who changed what in the admin, and when.
- [Settings](settings.md): make the site faster with the page cache, check how email is sent, and see what the installation runs on.
- [API](api.md): let other applications read your published content, with tokens you hand out.
- [Running ferrotta on a server](deployment.md): build ferrotta for production, keep it running, update it, and back it up.
- [Running ferrotta on Laravel Cloud](cloud.md): run ferrotta without a server of your own, with a MySQL database and buckets.
- [Email](email.md): let ferrotta send email through SMTP, Mailgun, or Resend.
