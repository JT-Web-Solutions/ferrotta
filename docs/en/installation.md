# Installation

This page takes you from a copy of CRUST's files to a running admin you can sign in to. You run a handful of commands in a terminal, from the folder that contains CRUST.

## What you need

- **Rust** 1.99 or later
- **Node.js** 22.18 or later

You don't need a database server. CRUST keeps all of its data in a single file, `storage/app/database.sqlite`, which it creates for you.

## Set up CRUST

1. Install the packages the admin's interface is built from:

    ```sh
    npm install
    ```

2. Create your settings file. CRUST reads its settings from a file named `.env`, and `.env.example` is a ready-made starting point:

    ```sh
    cp .env.example .env
    ```

3. Generate the application key. CRUST uses this key to protect sign-in sessions and cookies, and it's stored in your `.env` file:

    ```sh
    cargo run -- key:generate
    ```

    The first `cargo run` compiles CRUST, which takes a few minutes. Later runs start quickly.

4. Create the database:

    ```sh
    cargo run -- migrate
    ```

## Create your first user

CRUST has no sign-up page, so nobody can register themselves. You create the first user from the terminal:

```sh
cargo run -- user:create
```

The command asks three questions:

| Question | What to enter |
| --- | --- |
| What is the user's name? | The name shown in the admin, such as `Ada Lovelace` |
| What is their email address? | The address the user signs in with |
| Choose a password | The user's password. Nothing appears on screen while you type |

When it prints ``User `Ada Lovelace` created.``, the user can sign in. To add more people later, see [Users](users.md).

## Start CRUST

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
- **HTTPS.** If you put CRUST behind a web server that handles HTTPS, such as nginx, run that web server on the same machine. CRUST then recognizes the secure connection on its own.

## Something went wrong?

**The sign-in page doesn't load.** Check that the terminal running `cargo run` is still open and shows no error, and that the address ends in `/admin`.

**The page loads without any styling, or shows a "Vite manifest" error.** The interface hasn't been built. Run `npm run build`, then reload the page.

**`user:create` says "A user with the email address … already exists."** Each email address can belong to only one user. Run the command again with a different address.

**You see an error about a missing table.** The database hasn't been created. Run `cargo run -- migrate`.
