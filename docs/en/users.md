# Users

A user is a person who can sign in to the admin. This page explains how to give someone access, how roles decide what each user may do, and how to change or remove a user.

**Users** is in the sidebar for administrators and for roles with the right **Users and roles**.

## Roles

Every user has one role, and the role decides what the user may do. A new site comes with two:

| Role | What the user may do |
| --- | --- |
| **Administrator** | Everything the admin offers. This role is built in: it can't be changed or deleted |
| **Editor** | Work on content: create, edit, publish, and delete [entries](entries.md), arrange [menus](navigation.md), fill in [globals](globals.md), manage [assets](assets.md) with their folders, and read what visitors sent through [forms](forms.md) |

You can change what the editor may do, and add roles of your own, such as an author who only works on the news.

The admin hides the buttons and sidebar entries a role doesn't allow. A user who opens one of these addresses directly gets the page **You don't have access to this page** (error 403).

### What a role can allow

| Group | Right | What it allows |
| --- | --- | --- |
| Entries | **Entries of all collections** | Create, edit, publish, and delete entries, including those of collections added later |
| Entries | **Entries of "…"** | The same, for one collection. There is one checkbox per collection |
| Other content | **Edit menus** | Add, change, and arrange a menu's items |
| Other content | **Fill in globals** | Change the values of the global sets |
| Other content | **Edit terms** | Add, rename, and delete the terms of [taxonomies](taxonomies.md) |
| Other content | **Manage assets** | Browse, edit, move, and delete files and folders |
| Other content | **Read submissions** | Read, export, and delete what visitors sent through [forms](forms.md) |
| Other content | **Manage redirects** | Create, change, and delete [redirects](redirects.md) |
| View only | **See the entries of all collections** | Open entries, their versions, and their preview, including those of collections added later |
| View only | **See the entries of "…"** | The same, for one collection. There is one checkbox per collection |
| View only | **See menus** | Open the menus and their items |
| View only | **See globals** | Open the global sets and their values |
| View only | **See terms** | Open the taxonomies and their terms |
| View only | **See assets** | Look through files and folders and open a file's details |
| View only | **Read submissions only** | Read and export what visitors sent through forms, without deleting any of it |
| View only | **See redirects** | Open the redirects and the addresses that weren't found |
| Structure | **Manage collections** | Create and delete collections, change their fields and settings, and set up [approval workflows](versions.md) |
| Structure | **Create and delete menus** | Add and remove whole menus |
| Structure | **Manage global sets** | Create and delete sets and change their fields |
| Structure | **Manage taxonomies** | Create and delete taxonomies and change their settings |
| Structure | **Manage asset containers** | Create, change, and delete the places files are stored in |
| Structure | **Manage forms** | Create and delete forms and change their questions and settings |
| System | **Settings** | The page cache, email, system information, and the license |
| System | **Users and roles** | Everything on this page, except signing in as another user, and reading the [activity log](activity.md) |
| System | **Sign in as another user** | [See the admin the way a user sees it](#sign-in-as-another-user). Needs **Users and roles** as well, because that's where the button is |

A few details worth knowing:

- Every user can open the dashboard and this documentation, and change their own password.
- Every user who works on entries can upload files from an entry and pick existing ones, even without **Manage assets**. A role that has only rights under **View only** can't upload.
- A role sees only the collections whose entries it may work on or see. With **Manage collections** it sees all of them.
- A right to work on something includes seeing it. **Manage assets** needs no **See assets** beside it.
- The rights under **Structure** don't include the ones under **Other content**. A role that should create menus and arrange their items needs both.

> [!WARNING]
> Whoever has **Users and roles** can give themselves every other right. Give it only to people you would make an administrator.

### Set up a guest who only looks

To let someone see content without changing it, create a role that has only rights from the group **View only**, and give it to the user.

Such a user opens the same pages as an editor. On the page of a single entry, file, or menu, a note at the top says **You can look at this, but not change it**, the fields are locked, and the buttons that create, save, publish, or delete are missing or locked. Whatever such a user tries to change anyway is turned down with the page **You don't have access to this page**.

A user who may see entries can also open the page behind **View** and the preview of an entry, so they see drafts that aren't public yet.

### Limit a role to websites

With more than one [website](websites.md), the form of a role has a group **Websites**. **All websites** is ticked at first: the role works on every website, including those added later.

Untick **All websites** and tick the websites the role should work on. Users with this role then:

- see only these websites in the menu at the top of the admin, and nothing of the others;
- can open, create, edit, and delete entries of these websites only;
- change the global values and menus of these websites only.

A role limited to other websites than the default one still sees the default website's entries where they are offered to be created for its website, and the values its entries take over. It can't change them.

The limit applies to content. **Manage collections**, **Settings**, and the other rights under **Structure** and **System** are for the whole installation, whatever websites a role has.

### Create a role

1. Select **Users** in the sidebar, then **Roles**, then **Create role**.
2. Enter the **Name** in English and, if you like, in German. The admin shows the name that matches the user's language.
3. Check the **Handle**. ferrotta suggests one from the English name. It may contain lowercase letters, digits, and underscores, and can't be changed later.
4. Tick what the role may do.
5. Select **Create role**.

The role can now be chosen for users.

### Change a role

1. Select **Users**, then **Roles**, then the role.
2. Change the names or the rights and select **Save**.

Changes apply to every user with this role from their next click. The **Administrator** role can't be opened: it always allows everything.

### Delete a role

1. Select **Users**, then **Roles**, then the role.
2. Select **Delete role** and confirm.

A role that users still have can't be deleted. Give them another role first.

### Where roles are stored

Each role is a file in `content/roles`, named after its handle, such as `content/roles/editor.yaml`. Like collections and menus, roles travel with the site's content, so they can be kept in version control. The administrator role has no file.

If a role's file is removed by hand while users still have the role, those users can still sign in but may only open the dashboard, until you give them another role.

## Invite a user

1. Select **Users** in the sidebar, then **Invite user**.
2. Enter the person's **Name** and **Email address**, and choose their **Role**.
3. Select **Send invitation**.

ferrotta creates the user and emails them a link to choose their password. Nobody else ever knows that password, including you. Once they chose it, they [sign in](signing-in.md) with their email address.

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

A changed role applies from the user's next click. You can't change your own role, so a site never loses its last administrator by accident. Ask another administrator to do it.

To give a user a new password, they use **Forgot your password?** themselves, or you set one from the terminal; see [Passwords](passwords.md).

A user's page also shows whether they use [two-factor sign-in](two-factor.md), and lets you [turn it off](two-factor.md#when-someone-is-locked-out) when they're locked out.

## Delete a user

1. Select **Users**, then the user's name.
2. Select **Delete user** and confirm.

The user is signed out and can no longer sign in. Entries, assets, and everything else they worked on stay. You can't delete yourself.

## Sign in as another user

To see what a user sees, or to follow a problem they describe, sign in as them. You don't need their password, and they don't notice.

1. Select **Users**.
2. Select **Sign in as** in the user's row, or open the user and select **Sign in as this user**.

You now work in the admin as that user, with their role. A yellow bar stays at the top of every page and names the user. To return, select **Back to …** with your own name in that bar. Signing out ends it as well.

Everything you do while signed in as someone else happens as that user. Take care with what you save.

Who may do this:

- Administrators, for every user but themselves. In a new site, nobody else can.
- Other roles, once you give them **Sign in as another user** together with **Users and roles**. They only reach users whose role allows nothing their own role doesn't. That rules out administrators, and it means the right never gives anyone more than they already have.

While you are signed in as someone else, you can't switch to a third user. Go back first.

## Create a user from the terminal

The first user of a site is created from the terminal, because nobody can sign in yet. The same command helps when email isn't set up. You need terminal access to the server ferrotta runs on. From ferrotta's folder, run:

```sh
cargo run -- user:create
```

Answer the three questions:

| Question | What to enter |
| --- | --- |
| What is the user's name? | The name shown in the admin, such as `Ada Lovelace` |
| What is their email address? | The address the user signs in with |
| Choose a password | The user's password. Nothing appears on screen while you type |

When the command prints ``User `Ada Lovelace` created.``, the person can [sign in](signing-in.md) right away. A user created this way is an **Administrator**; change the role under **Users** if they should have another one. ferrotta doesn't email them, so pass on the email address and password yourself, over a channel you trust, and ask them to [change the password](passwords.md#change-your-password) after signing in.

If the address is already taken, the command says so and creates nothing. ferrotta stores passwords only in hashed form, so nobody can look a password up later.

## What you can't do yet

- **Rights per entry, per global set, per menu, or per asset container.** Entries can be allowed per collection; the other rights cover their whole area.
- **Let a role edit entries but not publish or delete them.**
- **Let a role see the structure, the settings, or the users without changing them.** The rights under **Structure** and **System** have no counterpart under **View only**.
- **Give a user more than one role.**
- **Change your own name or email address** without the right **Users and roles**. Someone who has it changes them under **Users**.
- **Send an invitation again.** The person asks for a new link with **Forgot your password?** on the sign-in page.
- **See who changed an entry, when a user last signed in, or who signed in as whom.**
