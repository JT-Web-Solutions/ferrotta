# Entries

An entry is one piece of content, such as a single page or article. Entries belong to a [collection](collections.md), which decides what fields they have. This page explains how to create, edit, and delete entries in the admin.

## Find your entries

1. Select **Collections** in the sidebar. You see every collection with the number of entries it holds.
2. Select a collection's name to open its entries.

The list shows each entry's **Title**, **Slug**, **Status** (**Published**, **Draft**, or **Scheduled for** a date), and when it was **Last changed**. The entry changed most recently comes first. A collection with more than 25 entries is split into pages; use **Previous** and **Next** below the list to move between them.

To find an entry, type into **Search** above the list. The list narrows as you type; clear the box to see everything again. The search looks at titles, slugs, and what the fields hold, including changes that aren't published yet. With several words, an entry has to hold each of them, in any order. The list marks what it found, and for an entry found by its fields it shows the text around the place below the title.

To see only entries in one state, choose it next to the search: **Published**, **Draft**, or **Scheduled**, and in a collection with [versions](versions.md) also **Unpublished changes** and **Waiting for approval**. **Every status** shows them all again. Search and status work together.

**Filter** next to it narrows the list down further:

- **By a field's value:** choose the **Field** and type or choose its **Value**. Short texts, email addresses, phone numbers, dates, times, and colors match when they hold what you type; numbers, switches, ratings, and fields with options match the exact value. Other kinds of field, such as rich text or pictures, aren't offered; the search finds what texts hold.
- **By a date:** choose **Last changed**, **Created**, or **Publication date**, and the first and the last day. One of the two days is enough.

Both work together with the search and the status. **Clear filters** shows everything again.

To sort the list, select the heading of **Title**, **Slug**, **Created**, or **Last changed**. An arrow shows the order; select the heading again to turn it around. **Created** is shown on wide screens only.

With more than one [website](websites.md), the list shows the entries of the website chosen at the top of the admin, and names that website next to the collection's title. Below the list, **Not yet on "…"** offers the entries of the default website that this website doesn't have.

### Change several entries at once

Tick the box in front of each entry you mean, or the box in the heading for every entry on the page. A bar above the list says how many are chosen and offers:

- **Publish:** puts the chosen entries on the site right away. In a collection with [versions](versions.md), their unpublished changes go live too, and an entry that needs someone's approval is submitted for it instead.
- **Unpublish:** takes them off the site. They stay as drafts.
- **Delete:** removes them for good, after you confirm.

Entries that wait for approval are left as they are when you publish, and the message afterwards says so. The choice covers one page of the list; it's cleared when you move to another page or change a filter.

If **Collections** says **No collections yet**, [create a collection](collections.md#create-a-collection) first. To change which fields a collection's entries have, select **Edit blueprint** above the list.

## Create an entry

1. Open the collection and select **New entry**.
2. Enter a **Title**. This is the only field every entry needs.
3. Fill in the collection's own fields under **Content**. A hint below a field explains what belongs there, and a red asterisk marks the fields that must be filled in. If the form has tabs, every tab belongs to the same entry: fill them in any order and save once.
4. Under **Settings**, turn on **Published** when the entry is ready. See [Publish an entry](#publish-an-entry).
5. Select **Save**.

ferrotta opens the saved entry so you can keep working on it. To leave without saving, select **Cancel**.

If something is missing or not valid, nothing is saved. Each affected field shows a message in red, and a red dot marks every tab that has such a field; correct those fields and select **Save** again.

### The slug

The slug is the entry's name in URLs, such as `about-us`. Leave **Slug** empty and ferrotta makes it from the title: **About us** becomes `about-us`, and accented letters lose their accents, so **Größer** becomes `grosser`.

To choose the slug yourself, enter it under **Settings**. A slug may contain lowercase letters, digits, and hyphens, and each slug can be used once per collection. Two collections may use the same slug.

When you rename an entry later, its slug stays as it is, so addresses that already use it keep working. Change the slug by hand if you want it to follow the new title, or clear the field to have ferrotta make a new one. When a published entry's slug changes, ferrotta [redirects its old address](redirects.md#redirects-ferrotta-creates-for-you) to the new one.

### Writing formatted text

Two kinds of field hold formatted text. Which one a field uses is decided in the collection's [blueprint](collections.md#field-types).

- A **rich text** field shows the text as it will look. Select text and use the toolbar for bold, italic, strikethrough, headings, lists, quotes, links, pictures, and tables, or undo and redo a change. To remove a link, select the link button and clear the address.
- A **Markdown** field holds plain text with [Markdown](https://commonmark.org/help/) syntax. The toolbar inserts the syntax for you, and **Preview** shows the formatted result; select **Write** to continue editing.

#### Pictures in rich text

1. Put the cursor where the picture should appear.
2. Select **Picture** in the toolbar, then **Upload a picture** to add a new file, or **Choose from assets** to take a picture you've already uploaded.

The picture stands on a line of its own, as wide as the text allows. To remove it, select it and press <kbd>Delete</kbd>.

A picture in a text is one of your [assets](assets.md). Your site takes its description, its crop, and its address from there each time a page is shown, so a change to the asset reaches every text that shows it. A picture whose asset was deleted disappears from the text on your site. Pictures pasted in from another website are left out; upload them instead.

#### Tables in rich text

1. Put the cursor where the table should appear.
2. Select **Table** in the toolbar, then **Insert table**. You get three columns and three rows, the first of which is a header row.
3. Type into the cells. <kbd>Tab</kbd> moves to the next cell and adds a row at the end of the table.

With the cursor in a cell, the **Table** menu adds a row above or below, adds a column to the left or right, deletes the row or the column, switches the header row on or off, and deletes the whole table.

### Let an AI service write a text

If an AI service is set up, **Text**, **Textarea**, **Rich text**, and **Markdown** fields have a button with sparkles, **Have a text written**: next to the field, or at the end of the editor's toolbar.

1. Select the button. A window opens.
2. Under **What is the text about?**, say in a few words what you need, such as “Our bakery bakes fresh every morning, with flour from the region”. Mention the facts that should be in the text, and its length or tone if they matter.
3. Select **Write the text**. After a few seconds the **Draft** appears below.
4. Read the draft. To get another one, change your words if you like and select **Write it anew**.
5. In an empty field, select **Take over**. In a field that holds text already, choose between **Replace the field's text** and **Add after the field's text**.
6. Correct the text in the field as you would any other, and save the entry. Until then nothing is kept.

The draft is written in the language of the [website](websites.md) you're working on, and in the field's format: one line for a **Text** field, plain paragraphs for a **Textarea**, and headings, lists, and emphasis for **Rich text** and **Markdown**. Besides your words, the service is told the entry's title and the field's label, so that the text fits the page. It isn't told what the entry's fields hold.

An AI service can get facts wrong and makes up what it isn't told, so check names, numbers, and prices before you publish. If no draft can be written, a message in the window says why: the service didn't accept the key, is busy, turned the request down, or didn't answer in time.

The button is missing until a service is set up, and for people whose role only lets them look; see [Set up the AI service](assets.md#set-up-the-ai-service). The same button is there for the fields of [globals](globals.md).

### Pictures

An **image** field holds one picture. Select **Upload image** and choose a JPEG, PNG, GIF, BMP, WebP, or SVG file of up to 20 MB (your installation may set [another limit](assets.md#change-the-largest-upload)), or select **Choose from assets** to take a picture you've already uploaded. The picture appears right away, but it belongs to the entry only once you save. **Replace image** swaps it for another file, and **Remove image** empties the field.

Every uploaded picture is also added to your [assets](assets.md), where you can describe what it shows and use it in other entries.

### Galleries and downloads

An **images** field holds several pictures, such as a gallery. A **files** field holds several files of any kind, such as PDFs to download.

1. Select **Upload** and choose one or more files, or select **Choose from assets** to take a file you've already uploaded.
2. Use the arrows next to a file to move it up or down. Your site shows the files in this order.
3. To take a file out of the list, select the **×** next to it. The file stays in your [assets](assets.md).

When the field allows only a certain number of files, the buttons are switched off once that number is reached. A row that says **This file was deleted.** points to a file that was removed from the assets since; take it out of the list.

### Links to other entries

An **entries** field links this entry to others, such as related articles.

1. Select the search box. It lists entries of the collection the field links to.
2. Type part of a title to narrow the list, then select an entry to link it.
3. To remove a link, select the **×** next to it.

Drafts can be linked too and are marked **Draft**. When the field allows only a certain number of links, the search box disappears once that number is reached. A link shown as a number, such as `#12`, points to an entry that has been deleted since; remove it.

### Repeating groups

A **repeating group** holds rows that each have the same fields, such as a list of downloads.

- Select **Add row** to add a row at the end, and fill in its fields.
- Drag a row by the handle at its top left to change the order.
- Select the trash icon at a row's top right to remove it.

### Content blocks

A **content blocks** field builds a page from pieces of different kinds, such as text, a gallery, or a quote. Which kinds there are is [set in the collection's blueprint](collections.md#kinds-of-blocks).

- Select **Add block** and choose the kind of block. It is added at the end; fill in its fields. When the field offers only one kind, the button names it and adds it right away.
- Drag a block by the handle at its top left to change the order.
- Select a block's name to fold its fields away, and again to show them. This helps to keep an overview of a long page. Folding changes nothing about what is saved, and a block with a mistake in it stays open.
- Select the trash icon at a block's top right to remove it.

When the field allows only a certain number of blocks, the button disappears once that number is reached.

A block shown as **Unknown block** is of a kind that was removed from the blueprint. Your site no longer shows it, and it's removed when you save the entry.

## Publish an entry

An entry is a **Draft** until you publish it. In a collection that keeps versions, the form has **Save draft** and **Publish** in place of the switch described here, and may ask for an approval first; see [Versions and approvals](versions.md). Otherwise, under **Settings**:

| What you want | What to do |
| --- | --- |
| Publish now | Turn on **Published** and leave **Publication date** empty |
| Publish later | Turn on **Published** and set **Publication date** to a date and time in the future |
| Record an earlier date | Turn on **Published** and set **Publication date** in the past. The entry is published right away and keeps that date |
| Take it back | Turn off **Published**. The entry becomes a draft again and loses its publication date |

Then select **Save**. The date and time you enter are in your own time zone, as your browser reports it.

### Scheduled entries

An entry with a publication date in the future is **scheduled**: the list and the entry's page show **Scheduled for** with the date, and the entry stays unpublished until then. At that time ferrotta publishes it on its own. You don't have to be signed in.

- To move the date, change **Publication date** and save.
- To publish right away instead, clear **Publication date** and save.
- To cancel, turn off **Published** and save.
- Setting a future date on an entry that's already published unpublishes it until that date.

> [!IMPORTANT]
> Scheduled entries are published by ferrotta's queue worker, the same background process that [sends email](email.md#keep-the-queue-worker-running). If it isn't running at the scheduled time, the entry stays scheduled and is published as soon as the worker starts again.

Only published entries appear on [your website](site.md), and only when their collection has an address there. Drafts and scheduled entries stay hidden from visitors. Once an entry is published, **Show in frontend** opens its page in a new tab. You find the button next to the entry in the list and at the top right of the entry itself. When the collection has an [overview page](site.md#list-a-collections-entries), **Show overview in frontend** above the list opens it.

### Preview an entry before it's published

A draft or a scheduled entry has **Preview** at the top right instead of **Show in frontend**. It opens the entry's page in a new tab, drawn with its template exactly as visitors will see it. Only people who are signed in to the admin can open a preview.

The preview shows the entry as it was last saved. To see changes you haven't saved, use the [live preview](#see-the-page-while-you-edit). The button is there when the entry's collection has an address on the site. When your site is built elsewhere, the preview can open there instead; see [Previewing drafts](api.md#previewing-drafts).

### Share a preview

To show an entry to someone who has no account, such as a client who is to read a draft, select **Share preview** at the top right. This copies a link to your clipboard. Whoever opens it sees the entry's page as it was last saved, published or not, without signing in.

The link works for 7 days from the moment you opened the entry, and for this one entry only. It always shows the latest saved state, so you don't need a new link after each change. A link can't be withdrawn before it runs out, so pass it on with care. Search engines are told not to list the page.

### See the page while you edit

Select **Live preview** at the top right of an entry to show its page next to the form. Whenever you pause typing, the page is drawn again with what the form holds, with the entry's template, exactly as visitors would see it. Nothing is saved for this: the website and the saved entry stay as they are until you save.

On a narrow screen the page appears below the form instead of next to it. Select **Live preview** again to hide it. ferrotta remembers your choice in this browser for the next entry you open.

The live preview only draws what could be saved. While the form holds something that can't, such as an empty title or a required field without a value, the page keeps its earlier state, and a note below it says so. Save to see what's wrong.

Scripts don't run inside the live preview, so parts of your page that rely on JavaScript, such as the search suggestions, stay still there. Open **Preview** or **Show in frontend** to try those.

The live preview is there for a saved entry whose collection has an address on the site. A new entry gets it once it was saved for the first time.

### The template of an entry's page

In a collection with the address `/{slug}`, **Home page** under **Settings** shows the entry at the top address of your site. See [The home page](site.md#the-home-page).

In a collection whose entries have pages on your website, **Template** under **Settings** decides what this entry's page looks like. Leave it at **The collection's template** unless this entry needs a look of its own. [Your website](site.md#a-template-for-one-entry) explains where the templates in the list come from.

## Edit an entry

1. Open the collection and select the entry's title.
2. Change what you need.
3. Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac). The message **The entry was saved.** confirms it.

**Save** and **Cancel** are at the top right of the page as well as below the form, so you don't have to scroll to the end of a long entry.

Changes aren't saved automatically, and there's no warning when you leave the page with unsaved changes, so save before you move on. ferrotta keeps no earlier versions of an entry; saving replaces what was there.

If two people edit the same entry at once, the one who saves last overwrites the other's changes.

## Delete an entry

1. Open the entry.
2. Select **Delete** at the bottom right.
3. Confirm with **Delete entry**.

> [!WARNING]
> A deleted entry is gone for good. There is no trash to restore it from.

## What isn't possible yet

- Previewing a new entry before it's saved for the first time. Keeping changes to a published entry without publishing them needs [versions](versions.md) switched on for the collection.
- Withdrawing a shared preview link before its 7 days are over, or choosing how long it works.
- Filtering the list by who wrote an entry. ferrotta doesn't record an entry's author; a **Users** field of your own isn't offered as a filter either.
- Choosing entries across several pages of the list at once.
- Scheduling a date on which an entry is unpublished again. Earlier versions of an entry are kept only in collections with [versions](versions.md) switched on.
- Videos and other embedded content in rich text. Captions, a size of your choice, and text flowing around a picture aren't possible either.
- Merging cells of a table, or setting the width of its columns.
- Reordering linked entries. Remove them and link them again in the order you want.
- Bringing several entries to another [website](websites.md) at once. Each entry is created there one by one.
