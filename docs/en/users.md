# Users

A user is a person who can sign in to the admin. This page explains how to give someone access.

> [!NOTE]
> Users are managed from the terminal for now. The **Users** area in the admin is planned, and there are no roles or permissions yet: every user can do everything the admin offers.

## Create a user

You need terminal access to the server CRUST runs on. From CRUST's folder, run:

```sh
cargo run -- user:create
```

Answer the three questions:

| Question | What to enter |
| --- | --- |
| What is the user's name? | The name shown in the admin, such as `Ada Lovelace` |
| What is their email address? | The address the user signs in with |
| Choose a password | The user's password. Nothing appears on screen while you type |

When the command prints ``User `Ada Lovelace` created.``, the person can [sign in](signing-in.md) right away. CRUST doesn't email them, so pass on the email address and password yourself, over a channel you trust, and ask them to [change the password](passwords.md#change-your-password) after signing in.

A few details worth knowing:

- Each email address can belong to only one user. If the address is already taken, the command says so and creates nothing.
- Email addresses aren't case-sensitive. `Ada@Example.com` and `ada@example.com` are the same user.
- CRUST stores passwords only in hashed form, so nobody, including you, can look a password up later.

## What you can't do yet

- **Change a user's name or email address.** Create a new user with a different email address instead. Passwords can be changed: see [Passwords](passwords.md).
- **Remove a user.** Someone who should no longer have access keeps it until removing users is supported.
- **Limit what a user may do.** All users have the same, full access.
