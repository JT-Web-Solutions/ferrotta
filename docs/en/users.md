# Users

A user is a person who can sign in to the admin. This page explains how to give someone access, what each role may do, and how to change or remove a user.

Only administrators see **Users** in the sidebar.

## Roles

Every user has one of two roles:

| Role | What the user may do |
| --- | --- |
| **Administrator** | Everything the admin offers |
| **Editor** | Work on content: create, edit, publish, and delete [entries](entries.md), arrange [menus](navigation.md), fill in [globals](globals.md), and manage [assets](assets.md) with their folders |

What shapes the site is left to administrators. An editor can't:

- create, change, or delete collections and their fields,
- create or delete global sets, or change their fields,
- create or delete menus,
- create, change, or delete asset containers,
- open **Settings** or **Users**.

The admin hides these buttons and sidebar entries from editors. An editor who opens one of these addresses directly gets a "forbidden" page (403).

## Invite a user

1. Select **Users** in the sidebar, then **Invite user**.
2. Enter the person's **Name** and **Email address**, and choose their **Role**.
3. Select **Send invitation**.

CRUST creates the user and emails them a link to choose their password. Nobody else ever knows that password, including you. Once they chose it, they [sign in](signing-in.md) with their email address.

The link works for 60 minutes. If it has expired, the person selects **Forgot your password?** on the sign-in page and gets a new one; see [Passwords](passwords.md#reset-a-forgotten-password).

> [!IMPORTANT]
> Invitations need working email. Check it under **Settings**, then **Email**, with a test email; see [Email](email.md). Without email, create users from the terminal instead, as described below.

A few details worth knowing:

- Each email address can belong to only one user.
- Email addresses aren't case-sensitive. `Ada@Example.com` and `ada@example.com` are the same user.
- The invitation is written in the language you use the admin in.

## Change a user

1. Select **Users**, then the user's name or **Edit**.
2. Change the **Name**, the **Email address**, or the **Role**.
3. Select **Save**.

A changed role applies from the user's next click. You can't change your own role, so a site never loses its last administrator by accident. Ask another administrator, or make someone else an administrator first.

To give a user a new password, they use **Forgot your password?** themselves, or you set one from the terminal; see [Passwords](passwords.md).

## Delete a user

1. Select **Users**, then the user's name.
2. Select **Delete user** and confirm.

The user is signed out and can no longer sign in. Entries, assets, and everything else they worked on stay. You can't delete yourself.

## Create a user from the terminal

The first user of a site is created from the terminal, because nobody can sign in yet. The same command helps when email isn't set up. You need terminal access to the server CRUST runs on. From CRUST's folder, run:

```sh
cargo run -- user:create
```

Answer the three questions:

| Question | What to enter |
| --- | --- |
| What is the user's name? | The name shown in the admin, such as `Ada Lovelace` |
| What is their email address? | The address the user signs in with |
| Choose a password | The user's password. Nothing appears on screen while you type |

When the command prints ``User `Ada Lovelace` created.``, the person can [sign in](signing-in.md) right away. A user created this way is an **Administrator**; change the role under **Users** if they should be an editor. CRUST doesn't email them, so pass on the email address and password yourself, over a channel you trust, and ask them to [change the password](passwords.md#change-your-password) after signing in.

If the address is already taken, the command says so and creates nothing. CRUST stores passwords only in hashed form, so nobody can look a password up later.

## What you can't do yet

- **Roles of your own, or rights per collection.** There are the two roles above.
- **Change your own name or email address** as an editor. An administrator changes them under **Users**.
- **Send an invitation again.** The person asks for a new link with **Forgot your password?** on the sign-in page.
- **See who changed an entry or when a user last signed in.**
