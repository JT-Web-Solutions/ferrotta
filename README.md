# CRUST

CRUST (Content for Rust) is an open-source CMS built on [Laravel for Rust](https://laravel.com/rust/docs). The admin is an Inertia + React app using shadcn/ui, content is stored in SQLite, and the site frontend is rendered with MiniJinja templates.

> [!NOTE]
> CRUST is at an early feasibility stage. So far it has the admin shell, sign-in, password changes and resets, users who are invited by email, with roles you define, signing in as another user, English and German translations, collections with entries you edit in the admin, pages for published entries rendered from MiniJinja templates, a preview for drafts, a sitemap, an overview page per collection, menus you arrange by drag and drop, and an asset library for pictures, videos, and PDFs with folders, tags, a crop editor, focal points, picture descriptions suggested by an AI service of your choice, resized and cropped copies for templates, and containers on local disks or S3. Globals hold site-wide values such as search engine settings, and a page cache keeps finished pages. The admin can carry your own logo.

## Requirements

- Rust 1.99 or later
- Node.js 22.18 or later

No database server is needed. CRUST keeps its data in a single SQLite file at `storage/app/database.sqlite`.

## Getting started

Install the frontend dependencies and create your environment file:

```sh
npm install
cp .env.example .env
cargo run -- key:generate
```

Create the database tables:

```sh
cargo run -- migrate
```

### Creating the first user

CRUST has no public registration. Create the first user from the command line; the command asks for a name, an email address, and a password:

```sh
cargo run -- user:create
```

The user is an administrator, who invites everyone else under **Users** in the admin and gives them a role: administrators do everything, editors work on content, and you can change what editors may do or add roles of your own; each role is a YAML file in `content/roles`. See [Users](docs/en/users.md).

### Running the app

Build the frontend assets and start the server:

```sh
npm run build
cargo run
```

Then open <http://localhost:8000/admin> and sign in with the user you created.

While developing, `npm run dev` runs the server, the queue worker, and Vite with hot reloading instead. Vite is configured for the hostname `crust.test`, so that name must resolve to your machine (for example through Laravel Herd or an `/etc/hosts` entry).

## Documentation

The user documentation lives in [`docs/`](docs/README.md), starting at [docs/en/index.md](docs/en/index.md). It covers installation, signing in, passwords, the admin, collections, entries, the website, navigation, globals, websites, assets, users, settings, and email. English is the source language and `docs/de/` is its German translation. The admin shows the documentation in the language it is used in, with a search, under **Documentation**.

## Content

Collections and their fields are created under **Collections** in the admin, where fields are arranged by drag and drop. Each collection is stored as a YAML file in `content/collections`, so it can be versioned; entries are stored in SQLite. An entry can be published right away or scheduled for a date, which the queue worker (`cargo run -- queue:work`) carries out. See [Collections](docs/en/collections.md) and [Entries](docs/en/entries.md).

A collection with an address such as `/blog/{slug}` shows its published entries as pages. The templates live in `resources/views/site`; `site/{handle}.html` overrides the stock `site/entry.html` for one collection, and an entry can choose any template in that folder. With **Overview page** turned on, the collection also lists its entries at `/blog`, drawn by `site/list.html` or `site/{handle}-list.html`. The stock templates are styled with Tailwind CSS 4; the site's stylesheet and script are `resources/css/site.css` and `resources/js/site.ts`, built by Vite. Any template lists entries of any collection with `entries("news", limit=3)`. Drafts can be previewed from the admin, and the site answers `/sitemap.xml` and `/robots.txt` on its own. See [Your website](docs/en/site.md).

Several websites, such as one per language, share the collections and templates and are set up under **Settings**, **Websites**; they are stored in `content/websites.yaml`. An entry is created for another website one by one and takes over the values of the default website's entry wherever it isn't given its own. Global values and menus can differ per website, templates get the versions of a page as `translations` (the stock layout turns them into a language switcher and `hreflang` links), and a role can be limited to some websites. See [Websites](docs/en/websites.md).

Menus are built under **Navigation** and stored as YAML files in `content/navigation`. Templates read them as `nav.{handle}`; the stock layout shows `nav.main` at the top and `nav.footer` in the footer. See [Navigation](docs/en/navigation.md).

Values the whole site shares are kept under **Globals**, in sets you define like a collection's fields; each set is a YAML file in `content/globals`, and templates read it as `globals.{handle}`. The stock `seo` set feeds the title, description, and sharing picture of every page, and an entry overrides them with fields named `meta_title`, `meta_description`, `og_image`, and `noindex`. See [Globals](docs/en/globals.md).

**Settings** holds the page cache, which keeps finished pages until something is saved in the admin (`cargo run -- pages:clear` and `pages:warm` do the same from the terminal), the mail settings read from `.env` with a test email, system information, and the license. See [Settings](docs/en/settings.md).

Pictures, videos, and PDFs are managed under **Assets**, sorted into folders and tagged. Containers decide where files are kept: `storage/app/public/uploads` by default, or an S3-compatible bucket; each container is a YAML file in `content/assets`. Fields of the types **Images** and **Files** hold galleries and downloads. Templates ask for resized or cropped copies with `image(entry.photo, width=800)`, cropped around the focal point set in the admin, and `picture(entry.photo)` writes an `<img>` tag with WebP copies for every screen size. Copies are made on first request and cached. With `AI_API_URL`, `AI_API_KEY`, and `AI_MODEL` set to any OpenAI-compatible service, the admin suggests descriptions of pictures. `ASSETS_MAX_UPLOAD_MB` sets the largest upload, and `cargo run -- assets:import` adds files that are already on a disk. See [Assets](docs/en/assets.md).

## Languages

The admin ships in English and German. It follows the language chosen in the language menu, then the browser's language, and falls back to English.

Translations live in `resources/lang/en.json` and `resources/lang/de.json`. Every key must exist in both files; `npm run types:check` fails when the German file is missing one.

## Development

```sh
cargo test                  # Run the tests
cargo clippy --all-targets  # Lint Rust
cargo fmt                   # Format Rust
npm run types:check         # Typecheck the frontend
npm run check               # Lint and format-check the frontend
npm run build               # Build the frontend assets
```
