# ferrotta

ferrotta is an open-source CMS built on [Laravel for Rust](https://laravel.com/rust/docs). You define your content in the admin, an Inertia + React app using shadcn/ui, and ferrotta serves it as a website rendered from MiniJinja templates, or through an API to a frontend of your own. Content definitions are YAML files you can keep under version control; entries live in a single SQLite file, or in MySQL where a host has no lasting disk, such as Laravel Cloud.

> [!NOTE]
> ferrotta is at an early stage and grows with each release. The documentation describes only what works today, and every page ends with what isn't possible yet.

## What it does

- **Content.** Collections with fields you arrange by drag and drop, including rich text, pictures, galleries, repeating groups, and content blocks. Entries are published right away or on a date, imported from CSV, and can keep drafts and versions and pass an approval workflow, with versions you compare side by side and previews you share by link. Lists filter by field and date and change several entries at once.
- **Website.** Pages for published entries, overview pages, a tree of pages with nested addresses and breadcrumbs, menus, taxonomies, a site search, feeds, forms for visitors, redirects, a sitemap, and a page cache.
- **Search engines.** Canonical addresses, Open Graph and structured data on every page, an SEO tab with a search result preview in every entry, a list of pictures without alternative text, and a list of addresses that lead nowhere.
- **Assets.** Pictures, videos, and files in folders and containers, on your server or in an S3 bucket, with a crop editor, focal points, resized WebP or AVIF copies for every screen, files you replace in place, and private containers with links to pass on.
- **Several websites.** One installation serves several sites, such as one per language, with their own entries, menus, and global values.
- **API.** A read-only JSON API with tokens, filters, webhooks, and draft previews for a frontend built elsewhere.
- **Admin.** Users you invite, roles you define, two-factor sign-in, an activity log, backups you create, download, and restore in the admin or the terminal, sent to S3 if you like, and an interface in English and German.

## Docker and downloads

To run ferrotta without building it, use the Docker image or the download of a [release](https://github.com/JT-Web-Solutions/ferrotta/releases):

```sh
docker compose up -d
```

Then open <http://localhost:8000/admin>, which asks a new installation for its first user.

[`compose.yaml`](compose.yaml) is all Docker needs. [Docker and downloads](docs/en/packages.md) explains both ways, including HTTPS, updates, and backups. The rest of this page is about working with ferrotta's source.

## Requirements

- Rust 1.99 or later
- Node.js 22.18 or later

No database server is needed. ferrotta keeps its data in a single SQLite file at `storage/app/database.sqlite`.

## Getting started

Install the frontend dependencies, create your environment file, and set up the installation:

```sh
npm install
cp .env.example .env
cargo run -- ferrotta:install
```

`ferrotta:install` generates the application key, creates the database, and asks for the name, email address, and password of your first user, an administrator. ferrotta has no public registration; everyone else is invited under **Users** in the admin. The command is safe to run again: it brings the database up to date and leaves everything else as it is.

Build the frontend assets and start the server:

```sh
npm run build
cargo run
```

Then open <http://localhost:8000/admin> and sign in with the user you created.

Scheduled entries, email, and webhooks need the queue worker next to the server:

```sh
cargo run -- queue:work
```

See [Installation](docs/en/installation.md) for the details, and [Running ferrotta on a server](docs/en/deployment.md) for production builds, updates, and backups.

## Documentation

The user documentation lives in [`docs/`](docs/README.md), starting at [docs/en/index.md](docs/en/index.md). English is the source language and `docs/de/` is its German translation. The admin shows the documentation in the language it is used in, with a search, under **Documentation**.

| Area | Pages |
| --- | --- |
| Getting started | [Installation](docs/en/installation.md), [Docker and downloads](docs/en/packages.md), [Signing in](docs/en/signing-in.md), [Passwords](docs/en/passwords.md), [Two-factor sign-in](docs/en/two-factor.md), [The admin](docs/en/admin.md) |
| Content | [Collections](docs/en/collections.md), [Entries](docs/en/entries.md), [Importing entries](docs/en/import.md), [Versions and approvals](docs/en/versions.md), [Globals](docs/en/globals.md), [Taxonomies](docs/en/taxonomies.md), [Assets](docs/en/assets.md) |
| Website | [Your website](docs/en/site.md), [Page tree](docs/en/tree.md), [Navigation](docs/en/navigation.md), [Search and feeds](docs/en/search.md), [Search engines](docs/en/seo.md), [Redirects](docs/en/redirects.md), [Forms](docs/en/forms.md), [Websites](docs/en/websites.md) |
| Running it | [Users](docs/en/users.md), [Activity](docs/en/activity.md), [Settings](docs/en/settings.md), [API](docs/en/api.md), [Email](docs/en/email.md), [Running ferrotta on a server](docs/en/deployment.md), [Running ferrotta on Laravel Cloud](docs/en/cloud.md) |

## Where things live

| Path | What it holds |
| --- | --- |
| `content/collections`, `content/globals`, `content/navigation`, `content/forms`, `content/roles`, `content/assets` | One YAML file per collection, global set, menu, form, role, and asset container, written by the admin |
| `content/websites.yaml`, `content/settings.yaml` | The websites of the installation and its settings |
| `storage/app/database.sqlite` | Entries, users, assets, redirects, and everything else that isn't a definition |
| `storage/app/public/uploads` | Uploaded files, unless a container keeps them in S3 |
| `resources/views/site` | The site's MiniJinja templates. `site/{handle}.html` overrides `site/entry.html` for one collection |
| `resources/css/site.css`, `resources/js/site.ts` | The site's stylesheet (Tailwind CSS 4) and script, built by Vite |
| `resources/js/pages`, `resources/lang` | The admin's pages and its English and German texts |
| `src` | The application: routes, handlers, models, and the site renderer |

## Commands

Run them with `cargo run -- <command>`, or with the built binary on a server.

| Command | What it does |
| --- | --- |
| `ferrotta:install` | Sets up a new installation, or brings the database of an existing one up to date |
| `user:create`, `user:password`, `user:two-factor-off` | Creates an administrator, sets a user's password, or turns off a user's two-factor sign-in |
| `queue:work` | Publishes scheduled entries and sends email and webhooks |
| `backup:create`, `backup:list`, `backup:restore` | Creates, lists, and restores backups of the database, the content files, and the uploads |
| `pages:clear`, `pages:warm` | Clears the page cache, or draws every page ahead of the first visitor |
| `content:import` | Brings the content folder into the database, where `CONTENT_STORE=database` keeps the structure |
| `search:rebuild` | Builds the search index again |
| `assets:import` | Adds files that are already on a disk to the asset library |
| `mail:test` | Sends a test email |
| `activity:prune`, `forms:prune-uploads` | Deletes the activity log's older entries, and files visitors sent with forms they never finished |

## Development

`npm run dev` runs the server, the queue worker, and Vite with hot reloading. Vite serves on the host of `APP_URL`, over HTTPS when `VITE_DEV_SERVER_KEY` and `VITE_DEV_SERVER_CERT` point to a certificate for it (Flock sets both for a secured site; Laravel Herd and Valet certificates are found on their own). Without one, Vite runs on `localhost`.

```sh
cargo test                  # Run the tests
cargo clippy --all-targets  # Lint Rust
cargo fmt                   # Format Rust
npm run types:check         # Typecheck the frontend
npm run check               # Lint and format-check the frontend
npm run build               # Build the frontend assets
```

Every text of the admin has a key in `resources/lang/en.json` and `resources/lang/de.json`; `npm run types:check` fails when the German file is missing one.

## Releases

Pushing a tag such as `v0.2.1`, matching the version in `Cargo.toml`, runs [`release.yml`](.github/workflows/release.yml): it builds the downloads for Linux and macOS and the Docker image for both processor types, tries each one out, and publishes them as a GitHub release and to `ghcr.io/jt-web-solutions/ferrotta`. Started by hand under **Actions**, the workflow builds and tries everything without publishing. `scripts/package.sh` decides what a package holds.

## License

ferrotta is released under the [MIT license](LICENSE.md). The licenses of the libraries it builds on are listed in [THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md).
