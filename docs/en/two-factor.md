# Two-factor sign-in

With two-factor sign-in, ferrotta asks for two things when you sign in: your password, and a six-digit code that an app on your phone makes anew every 30 seconds. Someone who learns your password still can't sign in without your phone.

You need an authenticator app, such as Google Authenticator, Microsoft Authenticator, 1Password, or any other app that supports time-based codes (TOTP). Every user sets two-factor sign-in up for their own account.

## Turn it on

1. Open the menu with your name at the bottom of the sidebar and choose **Two-factor sign-in**.
2. Choose **Set up**. ferrotta shows a QR code.
3. Scan the QR code with your authenticator app. If you can't scan it, enter the key below the QR code in the app by hand.
4. Enter the six-digit code the app shows now under **Code**, and choose **Turn on**.

Two-factor sign-in is only on once the code was accepted. If you leave the page before that, signing in stays as it was, and the next visit shows a QR code to carry on with.

ferrotta then shows your [recovery codes](#recovery-codes). Save them before you go on.

## Sign in with a code

1. [Sign in](signing-in.md) with your email address and password as before.
2. ferrotta asks for your code. Open your authenticator app and enter the six digits it shows for your site.

Each code works once. If you sign in twice within half a minute, wait for the app to show the next code.

After five wrong codes within a minute, ferrotta makes you wait a minute before the next try.

## Recovery codes

Recovery codes are for the day your phone is lost, broken, or not with you. ferrotta gives you eight of them when you turn two-factor sign-in on. Each one signs you in once, in place of the code from your app: enter it in the same field.

Keep them where you'll find them without your phone, such as a password manager or a printout in a safe place. You see the codes you have left under **Two-factor sign-in** whenever you're signed in.

When few are left, or someone may have seen them, choose **Make new codes**. The old codes stop working at once.

## Turn it off

1. Open the menu with your name and choose **Two-factor sign-in**.
2. Under **Turn off two-factor sign-in**, enter your current password and choose **Turn off two-factor sign-in**.

Afterwards your password alone signs you in. To move to a new phone, turn two-factor sign-in off and set it up again with the new phone.

## When someone is locked out

A user who has neither their phone nor a recovery code can't sign in. Someone with the right **Users and roles** helps them: open **Users**, choose the user, and choose **Turn off two-factor sign-in** on their page. The user then signs in with their password alone and sets two-factor sign-in up again.

If nobody else can sign in either, turn it off from a terminal on the server. From ferrotta's folder, run:

```sh
cargo run -- user:two-factor-off
```

Enter the user's email address when asked.

Resetting a forgotten password doesn't turn two-factor sign-in off. A user who forgot their password and lost their phone needs both a [new password](passwords.md#reset-a-forgotten-password) and this help.

## What you can't do yet

- Require two-factor sign-in for everyone, or for a role. Each user decides for themselves. Under **Users**, a user's page shows whether they have it on.
- Receive codes by email or text message, or sign in with a passkey or a security key.
- Trust a device, so it isn't asked for a code again. **Remember me** keeps you signed in on a device, which comes to the same until you sign out.
