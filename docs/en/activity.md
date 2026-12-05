# Activity

The activity log shows who changed what in the admin: who created, changed, published, or deleted an entry, who changed a role or a setting, and who signed in. Use it to find out when something changed and whom to ask about it.

Open **Activity** in the sidebar to read the log, the latest first. You need the permission **Users and roles**; see [Users](users.md#what-a-role-can-allow).

## What the log shows

Each line has four parts:

| Column | What it tells you |
| --- | --- |
| **When** | The date and time. |
| **Who** | The user's name at the time. It stays in the log after the user is renamed or deleted. |
| **What** | What kind of thing was worked on, and what happened to it, such as "Entry published". |
| **Name** | The title or name of what was worked on. For an entry, the handles of its collection and its [website](websites.md) follow; for a term, the handle of its taxonomy. |

When someone was [signed in as another user](users.md#sign-in-as-another-user), the line names that user, with "signed in by" and the name of whoever it really was below.

Type into the search field above the list to see only the lines whose user or name contains your text.

## What is recorded

- Entries: created, changed, published, unpublished, and deleted. Saving a draft counts as a change.
- Terms, files, users, and redirects: created, changed, and deleted.
- Collections, taxonomies, menus, global sets, forms, approval workflows, and roles: created, changed, and deleted. The log names them by their handle.
- Settings, including the websites: changed. The log names the file in the `content` folder that holds them.
- Each time a user signs in.

The log says that something changed, not what it was before. To see or bring back an earlier state of an entry, use its [versions](versions.md).

What happens without a user in the admin isn't recorded: an entry published on schedule, a command run in the terminal, a file edited by hand in the `content` folder, or a visitor who follows a redirect or sends a form.

## How long the log is kept

ferrotta deletes lines that are older than 365 days. The [scheduler](deployment.md#the-scheduler) does this once a day, so the log only shrinks on a server where the scheduler runs.

To delete older lines yourself, or to keep a shorter time, run this in a terminal on the server:

```bash
cargo run -- activity:prune --days 90
```

## What you can't do yet

- Filter the log by user, kind, or date. Only the search is there.
- See what exactly was changed in a line, or undo it from the log.
- Export the log.
- See failed sign-in attempts or who signed out.
- Change in the admin how long the log is kept.
