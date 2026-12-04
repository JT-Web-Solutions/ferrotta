# Running CRUST on Laravel Cloud

[Laravel Cloud](https://laravel.com/cloud) builds CRUST from its Git repository and runs it without a server of your own. Its disk doesn't last, though: every deployment starts with the files of the repository and nothing else. This page shows where CRUST keeps its data there instead.

## What lives where

| What | On a server of your own | On Laravel Cloud |
| --- | --- | --- |
| Entries, users, and everything else in the database | The file `storage/app/database.sqlite` | A MySQL database |
| Collections, menus, roles, forms, and other [structure](collections.md) | The `content/` folder | The same MySQL database |
| Uploaded files | The `storage/` folder | Two buckets |
| Templates and the stylesheet | The `resources/` folder | The repository |

## Set up the environment

1. Create an application in Laravel Cloud from the repository that holds CRUST.

2. Attach a **MySQL** database to the environment. Laravel Cloud tells CRUST how to reach it; there's nothing to set.

3. Attach two **object storage** buckets and name their disks exactly like this:

    | Disk name | Visibility | What CRUST keeps there |
    | --- | --- | --- |
    | `public` | Public | Assets and the logo |
    | `local` | Private | Resized pictures, files of [private containers](assets.md#private-files), and files visitors send with forms |

4. Set the **build commands**:

    ```sh
    npm ci
    npm run build
    cargo build --release
    ```

5. Set the **deploy commands**. They run before each new deployment goes live:

    ```sh
    /var/www/bin/crust-cms migrate --force
    /var/www/bin/crust-cms content:import
    ```

    The first one brings the database up to date. The second one brings the files of the repository's `content/` folder into the database, as described under [The structure of your site](#the-structure-of-your-site).

6. Add a **background process** that runs `/var/www/bin/crust-cms queue:work`. It sends email and webhooks and publishes scheduled entries.

7. Turn on the **Scheduler** of the environment. It tidies up once a day, such as deleting uploads of abandoned forms.

8. Deploy, then open `/admin` on the address Laravel Cloud gave your application.

## Create your first user

An installation without users shows **Create the first user** instead of the sign-in page. Enter a name, an email address, and a password twice, and select **Create user and sign in**. You're the administrator from then on, and the page is gone.

Do this right after the first deployment: until then, whoever opens `/admin` first can create that user.

## The structure of your site

On Laravel Cloud, CRUST keeps collections, menus, roles, forms, global values, and settings in the database, because the `content/` folder is reset with every deployment. Everything you change in the admin stays.

`content:import` connects the two: it brings every file of the repository's `content/` folder into the database that the database doesn't know yet. So a collection you built on your own computer and committed arrives with the next deployment. What's in the database already is never overwritten, and what you deleted in the admin stays deleted, even while the repository still holds its file.

On another host whose disk doesn't last, add `CONTENT_STORE=database` to its settings to get the same.

## What's different

- **Backups.** **Settings** › **Backups** and the `backup:` commands work with the SQLite file only. Back up the MySQL database with Laravel Cloud's own backups.
- **Settings.** Wherever these pages tell you to add a setting to `.env`, add it to the environment's variables in Laravel Cloud instead.
- **Templates.** Change them in the repository and deploy.
- **Commands.** Run them in Laravel Cloud's **Commands** section, as `/var/www/bin/crust-cms …`. Commands that ask questions, such as `crust:install` and `user:create`, don't work there.

## What isn't possible yet

- A PostgreSQL database. CRUST is tested with SQLite and MySQL 8 only.
- Moving an installation from SQLite to MySQL, or back. Start with the database you'll keep.
- Bringing a change of the admin back into the repository's `content/` folder.
- Overwriting what the database holds with a newer file of the repository. Change it in the admin instead.
- Backups from the admin.
