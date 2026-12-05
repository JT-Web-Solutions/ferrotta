# Passwords

This page covers changing your password, getting back in when you've forgotten it, and setting a password for someone else from the terminal.

A password needs at least 8 characters.

## Change your password

Use this when you know your current password and want a different one.

1. Select your name at the bottom of the sidebar.
2. Select **Change password**.
3. Enter your **Current password**, then the new one in **New password** and **Confirm new password**.
4. Select **Save password**.

You stay signed in on the device you're using. Every other device where you were signed in, including those with **Remember me**, is signed out and asks for the new password.

| Message | What it means |
| --- | --- |
| "The current password is incorrect." | **Current password** doesn't match your password. ferrotta asks for it so that nobody can change your password from a device you left unlocked. |
| "Use at least 8 characters." | The new password is too short. |
| "The two passwords don't match." | **New password** and **Confirm new password** differ. Enter both again. |

## Reset a forgotten password

Use this when you can't sign in. ferrotta emails you a link that lets you choose a new password.

1. On the sign-in page, select **Forgot your password?**
2. Enter your email address and select **Send reset link**.
3. Open the email with the subject "Reset your password" and select **Reset password**.
4. Enter the new password twice and select **Save password**.
5. Sign in with the new password.

The email is written in the language the sign-in page was showing when you asked for it.

A few things to know:

- **The link works once and for 60 minutes.** After that, ferrotta shows "This reset link is invalid or has expired." Select **Request a new link** to start over.
- **A newer link replaces an older one.** If you ask twice, only the link in the latest email works.
- **You can ask for a link once a minute.** Asking again sooner sends nothing.
- **The answer is always the same.** ferrotta shows "If that email address has an account, we've sent it a reset link." whether or not the address belongs to a user, so the form can't be used to find out who has an account. If no email arrives, check the address for typos and look in your spam folder.
- **Resetting signs you out everywhere.** Every device where you were signed in asks for the new password.

### No email arrives at all

Reset emails only reach an inbox once the person running your site has [set up email](email.md). If that isn't done, or you no longer have access to the mailbox, ask them to [set a password from the terminal](#set-a-password-from-the-terminal).

## Set a password from the terminal

Someone with terminal access to the server can set a new password for any user, without knowing the old one and without email. From ferrotta's folder, run:

```sh
cargo run -- user:password
```

| Question | What to enter |
| --- | --- |
| What is the user's email address? | The address the user signs in with |
| Choose a new password | The new password. Nothing appears on screen while you type |

When the command prints ``Password for `ada@example.com` changed.``, the user can sign in with the new password, and is signed out on every device. If no user has that address, the command says so and changes nothing.

Pass the new password on over a channel you trust, and ask the user to [change it](#change-your-password) after signing in.
