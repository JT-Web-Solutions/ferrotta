# Running ferrotta on Laravel Cloud

[Laravel Cloud](https://laravel.com/cloud) builds ferrotta from its Git repository and runs it without a server of your own. Its disk doesn't last, though: every deployment starts with the files of the repository and nothing else. This page shows where ferrotta keeps its data there instead.

## What lives where

| What | On a server of your own | On Laravel Cloud |
| --- | --- | --- |
| Entries, users, and everything else in the database | The file `storage/app/database.sqlite` | A MySQL database |
| Collections, menus, roles, forms, and other [structure](collections.md) | The `content/` folder | The same MySQL database |
| Uploaded files | The `storage/` folder | Two buckets |
| Templates and the stylesheet | The `resources/` folder | The repository |

## Set up the environment

1. Create an application in Laravel Cloud from the repository that holds ferrotta.

2. Attach a **MySQL** database to the environment. Laravel Cloud tells ferrotta how to reach it; there's nothing to set.

3. Attach two **object storage** buckets and name their disks exactly like this:

    | Disk name | Visibility | What ferrotta keeps there |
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
    /var/www/bin/ferrotta migrate --force
    /var/www/bin/ferrotta content:import
    /var/www/bin/ferrotta pages:clear
    ```

    The first one brings the database up to date. The second one brings the files of the repository's `content/` folder into the database, as described under [The structure of your site](#the-structure-of-your-site). The third one empties the [page cache](settings.md#page-cache), so pages that were kept before the deployment don't hide its changes to templates.

6. Start the queue worker, which sends email and webhooks and publishes scheduled entries. It doesn't run on its own; see [The queue worker](#the-queue-worker).

7. Turn on the **Scheduler** of the environment. It tidies up once a day, such as deleting uploads of abandoned forms.

8. Deploy, then open `/admin` on the address Laravel Cloud gave your application.

## The queue worker

There are two ways to run it. Without one of them, no email leaves ferrotta and scheduled entries stay unpublished.

**A background process** is the simpler one:

1. Select the **App** cluster on the environment's canvas.
2. Under **Background processes**, select **New background process**.
3. Keep **Queue worker** and set one process.
4. Save, and deploy the environment again.

Laravel Cloud then runs ferrotta's worker and restarts it after every deployment. If the App cluster goes to sleep when nobody visits, the worker sleeps with it, and an entry scheduled for the night goes live when the application wakes up. To keep the worker awake, turn off the cluster's sleep or add a worker cluster of its own.

**Managed queues** start and scale the workers for you: turn them on for the environment and add `QUEUE_CONNECTION=cloud` to its variables. You need no background process then.

## Create your first user

An installation without users shows **Create the first user** instead of the sign-in page. Enter a name, an email address, and a password twice, and select **Create user and sign in**. You're the administrator from then on, and the page is gone.

Do this right after the first deployment: until then, whoever opens `/admin` first can create that user.

## The structure of your site

On Laravel Cloud, ferrotta keeps collections, menus, roles, forms, global values, and settings in the database, because the `content/` folder is reset with every deployment. Everything you change in the admin stays.

`content:import` connects the two: it brings every file of the repository's `content/` folder into the database that the database doesn't know yet. So a collection you built on your own computer and committed arrives with the next deployment. What's in the database already is never overwritten, and what you deleted in the admin stays deleted, even while the repository still holds its file.

To make the repository win instead, run the command once with `--overwrite`. It replaces what the database holds with the files of the `content/` folder, and brings back files that were deleted in the admin. Changes made in the admin to those files are lost, so use it on purpose and not as a deploy command: for example to load a structure you rebuilt on your own computer into a demo.

On another host whose disk doesn't last, add `CONTENT_STORE=database` to its settings to get the same.

## Load the demo website

The repository holds the content of ferrotta's own website: pages, features, comparisons, articles, menus, and pictures, in English and German. To load it into an installation on Laravel Cloud, run these two under **Commands** of the environment after a deployment:

```sh
/var/www/bin/ferrotta content:import --overwrite
/var/www/bin/ferrotta db:seed website --force
```

The first one brings the collections, websites, and global values of the repository into the database. The second one creates the entries and uploads the pictures to the bucket. Running it again updates the entries it created and adds no duplicates. Entries you created yourself stay, but one that has the address of a demo page is filled with the demo's content.

## What's different

- **Backups.** **Settings** › **Backups** and the `backup:` commands work with the SQLite file only. Back up the MySQL database with Laravel Cloud's own backups.
- **The cache.** ferrotta keeps its cache in the database, which the web server and the queue worker share. Leave `CACHE_STORE` unset, or set it to `database` or `redis`, never to `memory`: the worker would then warm a cache of its own that the site never sees.
- **Settings.** Wherever these pages tell you to add a setting to `.env`, add it to the environment's variables in Laravel Cloud instead.
- **Templates.** Change them in the repository and deploy.
- **Commands.** Run them in Laravel Cloud's **Commands** section, as `/var/www/bin/ferrotta …`. Commands that ask questions, such as `ferrotta:install` and `user:create`, don't work there.

## What isn't possible yet

- A PostgreSQL database. ferrotta is tested with SQLite and MySQL 8 only.
- Moving an installation from SQLite to MySQL, or back. Start with the database you'll keep.
- Bringing a change of the admin back into the repository's `content/` folder.
- Overwriting what the database holds with a newer file of the repository. Change it in the admin instead.
- Backups from the admin.
