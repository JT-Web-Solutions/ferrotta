# Docker and downloads

ferrotta comes ready-made in two forms, so you need neither Rust nor Node.js to run it: as a Docker image, and as a download for Linux and macOS. Both hold the same ferrotta as a copy you build yourself.

## Which one to choose

| You want to | Use |
| --- | --- |
| Try ferrotta out, or run it on a server that has Docker | [Docker](#run-ferrotta-with-docker) |
| Run ferrotta on a Linux server without Docker | [The download](#download-ferrotta) |
| Change the site's stylesheet or ferrotta itself | ferrotta's source files, as described under [Installation](installation.md) |

## Run ferrotta with Docker

### Start ferrotta

1. Create a folder for your installation and, in it, a file named `compose.yaml`:

    ```yaml
    services:
        ferrotta:
            image: ghcr.io/jt-web-solutions/ferrotta:latest
            restart: unless-stopped
            ports:
                - '8000:8000'
            environment:
                APP_URL: http://localhost:8000
            volumes:
                - ferrotta:/data

    volumes:
        ferrotta:
    ```

2. Start it from that folder:

    ```sh
    docker compose up -d
    ```

    The first start generates the application key and creates the database.

3. Open <http://localhost:8000/admin>. A new installation asks for its first user there: enter a name, an email address, and a password, and you're signed in as the administrator. Leave **Start with a small example website** turned on to begin with [a few example pages](installation.md#start-with-an-example-website).

The container runs everything ferrotta consists of: the server, the queue worker, and the scheduler. There's nothing else to start.

If the browser shows **400 Bad Request**, the address you opened isn't the one in `APP_URL`. ferrotta answers only at that address, so set `APP_URL` to what you type into the browser, and run `docker compose up -d` again.

### Where your data lives

Everything that's yours is in the volume, which the container sees as `/data`:

| Path | What it holds |
| --- | --- |
| `/data/.env` | The settings of this installation, with its application key |
| `/data/content/` | Your collections, forms, roles, and other [structure](collections.md) |
| `/data/storage/` | The database, the uploaded files, and your backups |

The volume stays when you stop, remove, or update the container. `docker compose down -v` deletes it, and with it your site.

### Change a setting

Wherever these pages tell you to add a setting to `.env`, add it under `environment` in `compose.yaml` instead, then run `docker compose up -d` again:

```yaml
environment:
    APP_URL: https://example.com
    MAIL_MAILER: smtp
    MAIL_HOST: smtp.example.com
```

A setting in `compose.yaml` wins over the same setting in `/data/.env`. Leave `APP_KEY` out; the container keeps the key it generated in `/data/.env`.

### Run a command

Commands these pages show as `./ferrotta …` or `cargo run -- …` run inside the container:

```sh
docker compose exec ferrotta ferrotta backup:create
```

### Use your own domain and HTTPS

Put a web server in front of ferrotta that owns your domain and handles HTTPS, and tell ferrotta about both:

```yaml
environment:
    APP_URL: https://example.com
    TRUSTED_PROXIES: '*'
```

`TRUSTED_PROXIES` names the web server whose word ferrotta takes about the visitor's address and the secure connection. `*` trusts whichever one calls ferrotta, which is right when only your web server can reach the container: remove the `ports` entry, or change it to `127.0.0.1:8000:8000`, so the container isn't reachable from the internet directly. Instead of `*`, you may list addresses or networks, separated by commas, such as `172.16.0.0/12`.

With Caddy as a second service in the same `compose.yaml`, without a `ports` entry for `ferrotta`:

```yaml
caddy:
    image: caddy:2
    restart: unless-stopped
    ports:
        - '80:80'
        - '443:443'
    command: caddy reverse-proxy --from example.com --to ferrotta:8000
    volumes:
        - caddy:/data
```

Add `caddy:` to the `volumes` at the end of the file as well.

### Update ferrotta

1. [Back up](#back-up-a-container) the installation.
2. Get the new image and start it:

    ```sh
    docker compose pull
    docker compose up -d
    ```

The container brings the database up to date when it starts. `latest` is always the newest release. To decide yourself when to update, name a version instead, such as `ghcr.io/jt-web-solutions/ferrotta:0.2.1`.

### Back up a container

Backups work as described under [Back up your site](deployment.md#back-up-your-site): create them under **Settings** › **Backups**, or with `docker compose exec ferrotta ferrotta backup:create`. They're kept in the volume, so copy them out of it:

```sh
docker compose cp ferrotta:/data/storage/backups ./backups
```

The container doesn't create backups on its own. Run `backup:create` from the crontab of the machine Docker runs on, or [send backups to an S3 bucket](deployment.md#send-backups-to-an-s3-bucket).

### Use templates of your own

The [templates](site.md#change-what-a-page-looks-like) of your site belong to the image. To change them, copy them out and put your copy in their place:

```sh
docker compose cp ferrotta:/app/resources ./resources
```

Then add `- ./resources:/data/resources` to the `volumes` of `ferrotta` and run `docker compose up -d`. From then on, an update no longer brings new templates; copy them out again when a release changes them. Templates can use the styles ferrotta's own templates use. Other styles need the stylesheet built again, which takes ferrotta's source files.

### Run the parts in separate containers

One container that runs everything is the simplest. To run the parts apart, give each service of the same image and the same volume a `command`: `server`, `queue`, or `scheduler`. Start exactly one of each.

## Download ferrotta

### Get the download

Open the [releases](https://github.com/JT-Web-Solutions/ferrotta/releases) and download the file for your system from the newest one:

| File | For |
| --- | --- |
| `ferrotta-…-linux-x86_64.tar.gz` | Linux on Intel and AMD processors, which most servers have |
| `ferrotta-…-linux-aarch64.tar.gz` | Linux on ARM processors |
| `ferrotta-…-macos-aarch64.tar.gz` | A Mac with Apple silicon |

Each file comes with a `.sha256` file. `shasum -a 256 -c ferrotta-…tar.gz.sha256` checks that your download arrived intact.

### Set up ferrotta

1. Unpack the file and go into its folder:

    ```sh
    tar -xzf ferrotta-0.2.1-linux-x86_64.tar.gz
    cd ferrotta-0.2.1
    ```

2. Create your settings file and set up the installation:

    ```sh
    cp .env.example .env
    ./ferrotta ferrotta:install
    ```

    The command generates the application key, creates the database, and asks for your first user, as described under [Create your first user](installation.md#create-your-first-user).

3. Start ferrotta:

    ```sh
    ./ferrotta
    ```

4. Open <http://localhost:8000/admin> and [sign in](signing-in.md).

The folder holds everything listed under [What the server needs](deployment.md#what-the-server-needs). To run it on a server, continue with [Settings for a live site](deployment.md#settings-for-a-live-site).

On a Mac, a file you downloaded with a browser doesn't start at first, because the download isn't signed by Apple. Allow it once, from the folder you unpacked:

```sh
xattr -dr com.apple.quarantine .
```

### Update a download

1. [Back up](deployment.md#back-up-your-site) the installation.
2. Download and unpack the new release next to your installation.
3. Replace `ferrotta`, `public/`, `resources/`, and `docs/` in your installation with the new ones. Leave `content/`, `storage/`, and `.env` as they are. If you changed templates, bring your changes along.
4. Bring the database up to date and start ferrotta again:

    ```sh
    ./ferrotta ferrotta:install
    ```

## What isn't possible yet

- A download for Windows or for a Mac with an Intel processor. Use Docker there.
- Running the download on Linux systems older than Ubuntu 22.04 or Debian 12. Use Docker there.
- Installing ferrotta with a package manager, such as Homebrew or apt.
- Changing the site's stylesheet without ferrotta's source files.
- Backups on a schedule from within the container.
