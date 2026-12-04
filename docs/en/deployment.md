# Running CRUST on a server

This page takes you from a working installation on your computer to a website that's live: building CRUST for production, starting it on a server, keeping it running, updating it, and backing it up. It assumes a Linux server you reach over SSH and know your way around.

## Build CRUST for production

Build on the server, or on a machine with the same operating system and processor type:

```sh
npm ci
npm run build
cargo build --release
```

The release build takes longer than the build `cargo run` makes, and runs much faster. It writes one program, `target/release/crust-cms`, that holds all of CRUST and everything the database needs.

## What the server needs

Put these into one folder on the server, such as `/var/www/crust`:

| What | Why |
| --- | --- |
| `crust-cms` from `target/release/` | The program itself |
| `public/` | The admin's interface, which `npm run build` wrote to `public/build/` |
| `resources/` | The [templates](site.md#change-what-a-page-looks-like) of your site and the texts of the admin |
| `content/` | Your collections, forms, roles, and other [structure](collections.md) |
| `docs/` | This documentation, which the admin shows under **Documentation** |
| `storage/` | The database and uploaded files. CRUST writes here, so the user it runs as needs write access |
| `.env` | The settings of this installation |

Rust and Node.js are only needed where you build, not on the server that runs CRUST.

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
./crust-cms crust:install
```

It generates the key, creates the database, and asks for the first administrator, as described under [Installation](installation.md#create-your-first-user). Next, set up how CRUST [sends email](email.md).

## Keep CRUST running

CRUST consists of three things that have to run:

| What | Command | What it's for |
| --- | --- | --- |
| The server | `./crust-cms` | Answers your visitors and the admin |
| The queue worker | `./crust-cms queue:work` | Sends email and webhooks, and publishes scheduled entries |
| The scheduler | `./crust-cms schedule:run`, once a minute | Tidies up, such as deleting uploads of abandoned forms |

Start all of them from the folder that holds `public/`, `resources/`, and `storage/`.

### The server and the queue worker

Let the system start both and restart them when they stop. With systemd, create `/etc/systemd/system/crust.service`:

```ini
[Unit]
Description=CRUST
After=network.target

[Service]
User=www-data
WorkingDirectory=/var/www/crust
ExecStart=/var/www/crust/crust-cms
Restart=always

[Install]
WantedBy=multi-user.target
```

Create `/etc/systemd/system/crust-queue.service` the same way, with `ExecStart=/var/www/crust/crust-cms queue:work`. Then start both:

```sh
sudo systemctl enable --now crust crust-queue
```

### The scheduler

Add one line to the crontab of the user CRUST runs as, with `sudo crontab -u www-data -e`:

```
* * * * * cd /var/www/crust && ./crust-cms schedule:run >> /dev/null 2>&1
```

### HTTPS and your domain

The server listens on `127.0.0.1:8000`, which only the machine itself reaches. Put a web server such as nginx or Caddy in front of it that owns your domain, handles HTTPS, and passes every request on to that address. Run it on the same machine; CRUST then recognizes the secure connection on its own.

With Caddy, this is the whole configuration:

```
example.com {
    reverse_proxy 127.0.0.1:8000
}
```

To listen on another address or port, set `SERVER_HOST` and `SERVER_PORT` in `.env`.

## Update CRUST

1. [Back up](#back-up-your-site) the installation.
2. Get the new version of CRUST's files and build it as described under [Build CRUST for production](#build-crust-for-production).
3. Replace `crust-cms`, `public/`, `resources/`, and `docs/` on the server. Leave `content/`, `storage/`, and `.env` as they are, unless you changed templates or content files yourself and want to bring those changes along.
4. Bring the database up to date:

    ```sh
    ./crust-cms crust:install
    ```

5. Restart the server and the queue worker:

    ```sh
    sudo systemctl restart crust crust-queue
    ```

## Back up your site

A backup is one file that holds everything you can't get back from CRUST's own files:

- the database with your entries, users, terms, redirects, and form submissions,
- the `content/` folder with your collections, forms, roles, and settings,
- the files that were uploaded to the server.

Create one:

```sh
./crust-cms backup:create
```

The backup is written to `storage/backups/`, named after the moment it was made, such as `crust-2026-12-04-031500.tar.gz`. Creating a backup is safe while the site is in use.

| Option | What it does |
| --- | --- |
| `--without-files` | Leaves out the uploaded files, which makes the backup much smaller |
| `--keep 14` | Deletes all but the 14 newest backups afterwards |

`./crust-cms backup:list` shows the backups there are, the newest first. To keep them somewhere else, set `BACKUP_PATH` in `.env` to another folder.

A backup on the same server doesn't help when the server is lost. Copy your backups to another place regularly.

### Back up every night

Add a second line to the crontab:

```
15 3 * * * cd /var/www/crust && ./crust-cms backup:create --keep 14 >> /dev/null 2>&1
```

This writes a backup every night at 3:15 and keeps two weeks of them.

### Restore a backup

1. Stop the server and the queue worker:

    ```sh
    sudo systemctl stop crust crust-queue
    ```

2. Restore the newest backup, or name a file:

    ```sh
    ./crust-cms backup:restore
    ./crust-cms backup:restore storage/backups/crust-2026-12-04-031500.tar.gz
    ```

    The command asks before it replaces anything. What's there now is gone afterwards: the database, the `content/` folder, and the uploaded files are replaced by those of the backup. A backup made with `--without-files` leaves the uploaded files as they are.

3. Start both again:

    ```sh
    sudo systemctl start crust crust-queue
    ```

To move a site to another server, set CRUST up there, copy a backup over, and restore it.

### What a backup doesn't hold

- Files in an [S3 bucket](assets.md). Use your storage provider's own versioning or backups for those.
- `.env`. It holds secrets such as the application key. Keep a copy somewhere safe; without the key, signed-in sessions end and resized pictures get new addresses.
- Your templates and other changes to CRUST's files. Keep those in version control.
- The search index of a [search service](search.md#use-a-search-service). After restoring, run `./crust-cms search:rebuild`.

## What isn't possible yet

- Creating, downloading, or restoring backups from the admin.
- Sending backups to another server or an S3 bucket.
- A database other than the built-in SQLite file.
- Ready-made packages, such as a Docker image or downloads that need no build.
- Running one installation on several servers at once.
