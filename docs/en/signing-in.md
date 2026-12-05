# Signing in and out

The admin is only open to people with a user account. This page covers signing in, staying signed in, and what to do when it doesn't work.

If you don't have an account yet, an administrator has to [invite you](users.md).

## Sign in

1. Open your site's address followed by `/admin`, such as `https://example.com/admin`.
2. Enter your **Email** and **Password**.
3. Select **Sign in**.

If you turned on [two-factor sign-in](two-factor.md), ferrotta now asks for the code from your authenticator app.

You arrive on the dashboard. If you had opened a link to another page of the admin before signing in, ferrotta takes you to that page instead.

## Stay signed in

Without **Remember me**, ferrotta signs you out after two hours without activity.

Tick **Remember me** before you sign in to stay signed in on that browser, even after closing it. Only use it on a device that you alone use.

## Sign out

1. Select your name at the bottom of the sidebar.
2. Select **Sign out**.

Signing out also ends **Remember me** on every device where you had ticked it, so each of them asks for your password again.

## When signing in fails

**"These credentials do not match our records."** The email address or the password is wrong. ferrotta doesn't say which of the two, so that nobody can test which addresses have an account. Check both and try again.

**"Too many sign-in attempts. Please try again in a minute."** After five failed attempts in a row, ferrotta pauses sign-in for that email address from your network for one minute. Wait, then try again. This protects accounts from someone guessing passwords.

## If you forgot your password

Select **Forgot your password?** on the sign-in page and ferrotta emails you a link to choose a new one. [Passwords](passwords.md#reset-a-forgotten-password) walks through it, and explains what to do when no email arrives.
