# Installation

This page takes you from a copy of ferrotta's files to a running admin you can sign in to. You run a handful of commands in a terminal, from the folder that contains ferrotta.

## What you need

- **Rust** 1.99 or later
- **Node.js** 22.18 or later

You don't need a database server. ferrotta keeps all of its data in a single file, `storage/app/database.sqlite`, which it creates for you.

To run ferrotta without Rust and Node.js, use its [Docker image or a ready-made download](packages.md) instead of this page.

## Set up ferrotta

1. Install the packages the admin's interface is built from:

    ```sh
    npm install
    ```

2. Create your settings file. ferrotta reads its settings from a file named `.env`, and `.env.example` is a ready-made starting point:

    ```sh
    cp .env.example .env
    ```

3. Set up the installation:

    ```sh
    cargo run -- ferrotta:install
    ```

    The first `cargo run` compiles ferrotta, which takes a few minutes. Later runs start quickly.

    The command generates the application key, which protects sign-in sessions and cookies and is stored in your `.env` file. It creates the database, and then asks for your first user.

## Create your first user

ferrotta has no sign-up page, so nobody can register themselves. `ferrotta:install` creates the first user, an administrator, and asks four questions:

| Question | What to enter |
| --- | --- |
| Name | The name shown in the admin, such as `Ada Lovelace` |
| Email address | The address the user signs in with |
| Password | The user's password. Nothing appears on screen while you type |
| Language of the admin and the website | `English` or `Deutsch`; see [Choose the language](#choose-the-language) |

When it prints `ferrotta is installed.`, the user can sign in. To add more people later, see [Users](users.md).

An installation that has no user yet also asks for one in the browser: instead of the sign-in page, `/admin` shows **Create the first user**, with fields for the name, the email address, the password, and the language. Whoever fills it in first becomes the administrator, so don't leave a new installation reachable without a user.

You may run `ferrotta:install` again at any time. It brings the database up to date and leaves everything else as it is: an installation that has users gets no new one, and one that has entries isn't offered the example website. To create another administrator from the terminal, run `cargo run -- user:create`.

## Choose the language

Together with the first user, you choose the language of the installation: English or German. In the browser, that's the **Language** field of **Create the first user**; `ferrotta:install` asks for it after the password. Without a choice, it's English.

The language decides two things:

- **The admin.** Everyone sees the admin in this language until they [choose their own](admin.md#change-the-language). The language of someone's browser plays no part.
- **The website.** It becomes the language of your [website](websites.md), and the example website below is written in it.

The admin's own language can't be changed in the admin later; each person chooses theirs instead. To change it for everyone, set `language` to `en` or `de` in `content/settings.yaml`. The website's language is changed under **Settings** › **Websites**.

## Start with an example website

A fresh installation can start with a small example website instead of an empty one. It has five pages in the **Pages** collection, **Home**, **About**, **Contact**, **Imprint**, and **Privacy**, and two [menus](navigation.md): **Main menu** at the top of every page and **Footer** at its bottom. The pages are built from [content blocks](collections.md#kinds-of-blocks), so they show how a page is put together. **Contact** shows the [form](forms.md) **Contact**, which every installation comes with. Everything can be changed or deleted in the admin.

- On **Create the first user** in the browser, leave **Start with a small example website** turned on.
- `ferrotta:install` asks `Start with a small example website?` after it created the user. Answer `yes`.

The pages are written in the [language you chose](#choose-the-language).

The example website is only created while the installation has no entries at all and still has the **Pages** collection it came with. A menu named `main` or `footer` that's left from an earlier database, and so only leads to entries that are gone, is replaced; one that leads to an address or a collection's list is kept as it is. It can't be loaded into an installation later.

## Start ferrotta

1. Build the admin's interface:

    ```sh
    npm run build
    ```

2. Start the server:

    ```sh
    cargo run
    ```

3. Open <http://localhost:8000/admin> in your browser and [sign in](signing-in.md) with the user you created.

The server runs until you stop it with <kbd>Ctrl</kbd> + <kbd>C</kbd>.

## Next steps

- **Email.** A fresh installation doesn't send email, so "forgot password" links don't reach anyone yet. See [Email](email.md).
- **Going live.** `cargo run` is meant for your own computer. To run ferrotta on a server, see [Running ferrotta on a server](deployment.md).
- **HTTPS.** If you put ferrotta behind a web server that handles HTTPS, such as nginx, run that web server on the same machine. ferrotta then recognizes the secure connection on its own.

## Something went wrong?

**The sign-in page doesn't load.** Check that the terminal running `cargo run` is still open and shows no error, and that the address ends in `/admin`.

**The page loads without any styling, or shows a "Vite manifest" error.** The interface hasn't been built. Run `npm run build`, then reload the page.

**`user:create` says "A user with the email address … already exists."** Each email address can belong to only one user. Run the command again with a different address.

**You see an error about a missing table.** The database hasn't been created or is out of date. Run `cargo run -- ferrotta:install`.
