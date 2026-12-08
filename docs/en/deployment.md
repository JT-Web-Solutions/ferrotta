# Running ferrotta on a server

This page takes you from a working installation on your computer to a website that's live: building ferrotta for production, starting it on a server, keeping it running, updating it, and backing it up. It assumes a Linux server you reach over SSH and know your way around.

## Build ferrotta for production

You only need to build ferrotta when you changed its files. Otherwise, take the [Docker image or a ready-made download](packages.md), which holds everything listed under [What the server needs](#what-the-server-needs), and continue there.

Build on the server, or on a machine with the same operating system and processor type:

```sh
npm ci
npm run build
cargo build --release
```

The release build takes longer than the build `cargo run` makes, and runs much faster. It writes one program, `target/release/ferrotta`, that holds all of ferrotta and everything the database needs.

## What the server needs

Put these into one folder on the server, such as `/var/www/ferrotta`:

| What | Why |
| --- | --- |
| `ferrotta` from `target/release/` | The program itself |
| `public/` | The admin's interface, which `npm run build` wrote to `public/build/` |
| `resources/` | The [templates](site.md#change-what-a-page-looks-like) of your site and the texts of the admin |
| `content/` | Your collections, forms, roles, and other [structure](collections.md) |
| `docs/` | This documentation, which the admin shows under **Documentation** |
| `storage/` | The database and uploaded files. ferrotta writes here, so the user it runs as needs write access |
| `.env` | The settings of this installation |

Rust and Node.js are only needed where you build, not on the server that runs ferrotta.

## Settings for a live site

Create `.env` on the server from `.env.example` and set at least:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://example.com
```

- `APP_URL` is the address of your site. Links in emails, the sitemap, and feeds use it.
- `APP_DEBUG=false` matters: with `true`, an error shows visitors technical details of your installation.
- Leave `APP_KEY` empty. The next step fills it in. Never copy the key from your own computer.

Then set up the installation, from the folder that holds the program:

```sh
./ferrotta ferrotta:install
```

It generates the key, creates the database, and asks for the first administrator, as described under [Installation](installation.md#create-your-first-user). Next, set up how ferrotta [sends email](email.md).

### Use a MySQL database

ferrotta keeps its data in the SQLite file unless you name a MySQL database in `.env` before you set up the installation:

```ini
DB_CONNECTION=mysql
DATABASE_URL=mysql://user:password@127.0.0.1/ferrotta
```

Create the empty database on your MySQL server first; `ferrotta:install` creates its tables. With MySQL, [backups](#back-up-your-site) are up to you: ferrotta's own back up the SQLite file only. SQLite is enough for most sites and needs no care. MySQL is for hosts without a lasting disk, such as [Laravel Cloud](cloud.md), and for several servers that share one database.

## Keep ferrotta running

ferrotta consists of three things that have to run:

| What | Command | What it's for |
| --- | --- | --- |
| The server | `./ferrotta` | Answers your visitors and the admin |
| The queue worker | `./ferrotta queue:work` | Sends email and webhooks, publishes scheduled entries, and warms the page cache |
| The scheduler | `./ferrotta schedule:run`, once a minute | Tidies up, such as deleting uploads of abandoned forms |

Start all of them from the folder that holds `public/`, `resources/`, and `storage/`.

### The server and the queue worker

Let the system start both and restart them when they stop. With systemd, create `/etc/systemd/system/ferrotta.service`:

```ini
[Unit]
Description=ferrotta
After=network.target

[Service]
User=www-data
WorkingDirectory=/var/www/ferrotta
ExecStart=/var/www/ferrotta/ferrotta
Restart=always

[Install]
WantedBy=multi-user.target
```

Create `/etc/systemd/system/ferrotta-queue.service` the same way, with `ExecStart=/var/www/ferrotta/ferrotta queue:work`. Then start both:

```sh
sudo systemctl enable --now ferrotta ferrotta-queue
```

### The scheduler

Add one line to the crontab of the user ferrotta runs as, with `sudo crontab -u www-data -e`:

```
* * * * * cd /var/www/ferrotta && ./ferrotta schedule:run >> /dev/null 2>&1
```

### HTTPS and your domain

The server listens on `127.0.0.1:8000`, which only the machine itself reaches. Put a web server such as nginx or Caddy in front of it that owns your domain, handles HTTPS, and passes every request on to that address. Run it on the same machine; ferrotta then recognizes the secure connection on its own.

When the web server runs on another machine or in another container, name it in `.env`, so that ferrotta takes its word about the visitor's address and the secure connection:

```ini
TRUSTED_PROXIES=10.0.0.5
```

Several addresses or networks, such as `10.0.0.0/8`, are separated by commas. `*` trusts whichever web server calls ferrotta; use it only when nothing else can reach ferrotta's port.

With Caddy, this is the whole configuration:

```
example.com {
    reverse_proxy 127.0.0.1:8000
}
```

To listen on another address or port, set `SERVER_HOST` and `SERVER_PORT` in `.env`.

ferrotta answers only at the address in `APP_URL` and its subdomains. At any other address, visitors see **400 Bad Request**.

## Update ferrotta

1. [Back up](#back-up-your-site) the installation.
2. Get the new version of ferrotta's files and build it as described under [Build ferrotta for production](#build-ferrotta-for-production).
3. Replace `ferrotta`, `public/`, `resources/`, and `docs/` on the server. Leave `content/`, `storage/`, and `.env` as they are, unless you changed templates or content files yourself and want to bring those changes along.
4. Bring the database up to date:

    ```sh
    ./ferrotta ferrotta:install
    ```

5. Restart the server and the queue worker:

    ```sh
    sudo systemctl restart ferrotta ferrotta-queue
    ```

6. Empty the [page cache](settings.md#page-cache), if it's turned on. Pages that were kept before the update would otherwise hide what the new version changed in templates:

    ```sh
    ./ferrotta pages:clear
    ```

## Back up your site

A backup is one file that holds everything you can't get back from ferrotta's own files:

- the database with your entries, users, terms, redirects, and form submissions,
- the `content/` folder with your collections, forms, roles, and settings,
- the files that were uploaded to the server.

Create one in the admin: open **Settings**, switch to **Backups**, decide whether to **Include the uploaded files**, and select **Create backup**. Or create one in the terminal:

```sh
./ferrotta backup:create
```

The backup is written to `storage/backups/`, named after the moment it was made, such as `ferrotta-2026-12-04-031500.tar.gz`. Creating a backup is safe while the site is in use.

| Option | What it does |
| --- | --- |
| `--without-files` | Leaves out the uploaded files, which makes the backup much smaller |
| `--keep 14` | Deletes all but the 14 newest backups afterwards |

`./ferrotta backup:list` shows the backups there are, the newest first. To keep them somewhere else, set `BACKUP_PATH` in `.env` to another folder.

A backup on the same server doesn't help when the server is lost. Download your backups regularly, or [send them to an S3 bucket](#send-backups-to-an-s3-bucket).

### Backups in the admin

**Settings** › **Backups** lists the backups on the server, the newest first, with their size.

- **Download** saves a backup's file to your computer.
- **Restore** puts everything back to how it was in that backup, after you confirm. See [Restore a backup](#restore-a-backup).
- The bin deletes a backup for good, along with its copy in the bucket.

Creating a backup with the uploaded files can take a while on a site with many files; the page waits until it's done. Only people whose role includes the settings see this section.

### Send backups to an S3 bucket

Once [S3 is set up](assets.md#keep-files-in-an-s3-bucket), add this to `.env` and restart ferrotta:

```ini
BACKUP_DISK=s3
```

Every new backup, from the admin or from `backup:create`, is then copied to the folder `backups` in the bucket as well. Set `BACKUP_DISK_PATH` to use another folder. When `--keep` or the admin deletes a backup, its copy in the bucket goes too.

If the copy fails, the backup stays on the server and you're told: the admin shows a message, and the command ends with an error.

### Back up every night

Add a second line to the crontab:

```
15 3 * * * cd /var/www/ferrotta && ./ferrotta backup:create --keep 14 >> /dev/null 2>&1
```

This writes a backup every night at 3:15 and keeps two weeks of them.

### Restore a backup

In the admin, open **Settings** › **Backups**, select **Restore** next to a backup, and confirm. The site keeps running: entries, users, assets, the `content/` folder, and the uploaded files go back to how they were in the backup, and you stay signed in. What was changed since is gone, so create a backup first if you might want the current state back. A backup made without the uploaded files leaves them as they are.

The admin restores backups made by the version you run, or by one not much older. If it says **The backup couldn't be restored, and everything is as it was**, restore it in the terminal instead, which also works when the admin can't be reached:

1. Stop the server and the queue worker:

    ```sh
    sudo systemctl stop ferrotta ferrotta-queue
    ```

2. Restore the newest backup, or name a file:

    ```sh
    ./ferrotta backup:restore
    ./ferrotta backup:restore storage/backups/ferrotta-2026-12-04-031500.tar.gz
    ```

    The command asks before it replaces anything. What's there now is gone afterwards: the database, the `content/` folder, and the uploaded files are replaced by those of the backup. A backup made with `--without-files` leaves the uploaded files as they are.

3. Start both again:

    ```sh
    sudo systemctl start ferrotta ferrotta-queue
    ```

To move a site to another server, set ferrotta up there, copy a backup over, and restore it.

### What a backup doesn't hold

- Files in an [S3 bucket](assets.md). Use your storage provider's own versioning or backups for those.
- `.env`. It holds secrets such as the application key. Keep a copy somewhere safe; without the key, signed-in sessions end and resized pictures get new addresses.
- Your templates and other changes to ferrotta's files. Keep those in version control.
- The search index of a [search service](search.md#use-a-search-service). After restoring, run `./ferrotta search:rebuild`.

## What isn't possible yet

- Backing up a MySQL database with ferrotta, moving an installation from SQLite to MySQL, and a PostgreSQL database.
- Uploading a backup's file in the admin, or restoring one straight from the bucket. Copy the file into `storage/backups/` on the server first.
- Creating backups on a schedule from the admin. Use the [crontab](#back-up-every-night).
- Sending backups anywhere but to a disk ferrotta knows, such as to another server over SSH.
- A database other than the built-in SQLite file.
- Ready-made packages, such as a Docker image or downloads that need no build.
- Running one installation on several servers at once.
