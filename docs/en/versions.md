# Versions and approvals

A collection can keep versions of its entries. Changes are then saved as a draft and go live only when someone publishes them, and every step is kept in the entry's history. On top of that, a workflow can ask for approvals: entries of the collection are published only after the people you name have approved them.

Both are switched on per collection and are off for a new collection. You need the permission **Manage collections** to switch them on and to set up workflows; see [Roles](users.md#roles).

## Switch on versions for a collection

1. In the sidebar, select **Collections**, then **Edit blueprint** next to the collection.
2. Turn on **Keep versions and drafts**.
3. Select **Save**.

From then on, the entry form of this collection has two buttons in place of the **Published** switch: **Save draft** and **Publish**.

To switch versions off again, turn the switch off and save. This isn't possible while entries of the collection have unpublished changes or wait for approval: publish or discard those first. The history that was kept stays stored and shows again when you switch versions back on.

## Work on drafts

| What you want | What to do |
| --- | --- |
| Keep your work without showing it | Select **Save draft**. Nothing on your site changes |
| Put it on the site now | Select **Publish** and leave **Publication date** empty |
| Put it on the site later | Set **Publication date** to a date in the future, then select **Publish** |
| Change a published entry | Edit it and select **Save draft**. Your site keeps showing the published version until you select **Publish** |
| Look at changes that aren't live | Select **Preview** above the form |
| Throw unpublished changes away | In the **Versions** card, select **Discard changes** |
| Take an entry off the site | In the **Versions** card, select **Unpublish**. The entry stays as a draft with everything it holds |

A published entry with changes that aren't live shows **Unpublished changes** next to its status, in the form and in the list of entries.

Saving a draft of an entry that was scheduled takes the schedule back. Set the date again when you publish.

## The history of an entry

The **Versions** card next to the form lists what happened to the entry, the newest first: who saved, published, approved, or rejected it, and when. ferrotta keeps the last 50 steps of each entry.

To go back to an earlier version, select the arrow next to it and confirm with **Restore this version**. The entry's fields take the values of that version as a draft; nothing goes live until you publish. The slug stays as it is now.

### Compare two versions

Select the compare symbol next to a version. A panel opens with that version on the right and the one before it on the left, so you see what the step changed. Choose other versions above each side to compare any two.

Only the fields that differ are listed. Words that were removed are marked in red and struck through on the left; words that were added are marked in green on the right. Rich text is compared by what it says, without its formatting. Fields that hold more than text, such as a gallery or content blocks, are shown as the values ferrotta stores for them.

## Set up an approval workflow

A workflow is the way an entry takes from its author to your site. It has one or more steps, and each step needs one approval.

1. In the sidebar, select **Approvals**, then **Create workflow**.
2. Give the workflow a name.
3. Under **The way to publication**, name the first step, such as "Editorial review", and choose who approves it: select roles under **Roles that approve**, single people under **Users who approve**, or both. One approval from any of them is enough.
4. Select **Add step** for each further approval, such as a legal check after the editorial one. The arrows on a step move it up or down.
5. Under **Publish without approval**, select the roles that publish directly, if there are any. They may also give every approval.
6. Select **Create workflow**.

Then choose the workflow for a collection: open the collection with **Edit blueprint**, select the workflow under **Approval workflow**, and save. A collection with a workflow always keeps versions. One workflow can serve several collections.

Things to know:

- Administrators always publish directly and may give every approval.
- Whoever approves a step also needs to be allowed to edit the collection's entries; see [Roles](users.md#roles).
- Someone who may approve the first step themselves doesn't wait for it: their entry goes straight to the next step, or is published if there is none.
- Changing a workflow applies to entries that already wait. Deleting a workflow removes it from its collections, and entries that waited become drafts.

## Submit an entry for approval

In a collection with a workflow, people who can't publish directly see **Submit for approval** in place of **Publish**. After submitting:

- The entry shows **Waiting for approval**, and the **Approval** card shows the steps and which one it waits at.
- The people who may approve that step get an email, and find the entry on their dashboard under **Waiting for your approval**.
- The entry can't be changed while it waits. Select **Withdraw** in the **Approval** card to take the request back and keep working on it.

A publication date you set before submitting is kept: once approved, the entry goes live on that date.

## Approve or reject an entry

Open the entry from your dashboard or from the email. You can read it, look at the **Preview**, and correct it yourself; saving doesn't change who has to approve.

- **Approve** passes the entry to the next step. After the last step it's published, and whoever submitted it gets an email. You can add a comment for the history.
- **Reject** sends the entry back. Write what needs to change: the author gets your note by email and sees it next to the form. The entry is a draft again and is submitted anew after the changes.

## Workflows as files

Each workflow is stored as a YAML file in the `content/workflows` folder, named after its handle:

```yaml
title:
  en: Editorial review
  de: Redaktionelle Prüfung
steps:
  - title: Editorial
    roles:
      - editor
  - title: Legal
    users:
      - 4
bypass:
  - chief_editor
```

`roles` and `bypass` hold the handles of roles, `users` the numbers of users. A collection's file names its workflow with `workflow: handle` and keeps versions with `revisions: true`.

## What isn't possible yet

- Comparing a version with what you've typed but not saved. Save first; the newest version is what was saved last.
- Showing what changed in a picture, a gallery, or content blocks in a readable form. Those are compared as stored values.
- Approvals for anything but entries, such as globals, menus, or terms.
- Steps that need approvals from several people, or a different workflow per website.
- Reminders for approvals that have waited for a long time.
- Versions of entries in collections that had versions switched off at the time of the change.
