# Collections

A collection is a group of entries that share the same fields, such as your pages or your articles. This page explains how to create a collection and choose its fields, which ferrotta calls the collection's **blueprint**. To write the content itself, see [Entries](entries.md).

> [!NOTE]
> Creating, changing, and deleting collections and their fields needs the right **Manage collections**. Without it, you see the collections whose [entries](entries.md) your role may work on; see [Roles](users.md#roles).

## See your collections

Select **Collections** in the sidebar. The list shows every collection with its **Name**, its **Handle**, and how many **Fields** and **Entries** it has.

- Type into **Search** to narrow the list by name or handle.
- Select a collection's name to open its [entries](entries.md).
- Select **Edit blueprint** to change its name and fields.

ferrotta comes with one collection, **Pages**, that you can change or delete.

## Create a collection

1. Select **Collections** in the sidebar, then **New collection**.
2. Enter a **Name** in English, such as `Articles`. The German name is optional; editors who use the admin in German see it instead.
3. Check the **Handle**. ferrotta suggests one from the English name.
4. Select **Create collection**.

ferrotta opens the new collection's blueprint so you can add its fields.

The handle is the collection's short name in URLs and in storage. It may contain lowercase letters, digits, hyphens, and underscores, and two collections can't share one.

> [!WARNING]
> Choose the handle with care. It can't be changed after the collection is created.

## Add fields

Every entry has a **Title**, a **Slug**, and a publication status of its own; you don't add those. Everything else an entry holds is a field you add to the blueprint.

1. Open the collection's blueprint with **Edit blueprint**.
2. Under **Add a field**, select the kind of field you want. See [Field types](#field-types).
3. The new field appears at the end of the list with its settings open. Fill them in; see [Field settings](#field-settings).
4. Select **Save**.

Nothing changes for editors until you save. To throw away what you changed, leave the page without saving.

### Field types

| Type | What the editor sees | What is stored |
| --- | --- | --- |
| **Text** | A single-line text box | Text without line breaks |
| **Textarea** | A box for several lines of plain text | Text |
| **Rich text** | An editor with a toolbar for bold, italic, strikethrough, headings, lists, quotes, links, pictures, and tables | HTML |
| **Markdown** | A text box for [Markdown](https://commonmark.org/help/) with buttons for common formatting and a **Preview** | The Markdown text, as typed |
| **Number** | A box for a whole or decimal number | A number |
| **Toggle** | An on/off switch | On or off |
| **Date** | A date picker | A date such as `2026-10-05` |
| **Select** | A dropdown with the options you define | The stored value of the chosen option |
| **Entries** | A search box to link entries of a collection you choose | The linked entries, in the order they were picked |
| **Terms** | A search box to give the entry terms of a [taxonomy](taxonomies.md) you choose, such as topics or tags | The terms, in the order they were picked |
| **Image** | Buttons to upload one picture or choose one from the assets, with a preview | Which picture of the [assets](assets.md) it is |
| **Images** | A list of pictures you upload or choose from the assets, with buttons to reorder them | Which pictures of the [assets](assets.md) they are, in your order: a gallery |
| **Files** | The same list for files of any kind: pictures, PDFs, and videos | Which files of the [assets](assets.md) they are, in your order, such as downloads |
| **Repeating group** | Rows that each hold the same fields, such as a list of downloads with a label and a file size | The rows, in their order |
| **Content blocks** | Blocks of different kinds that editors add and arrange freely, such as text, a gallery, or a quote: a page builder | The blocks, in their order, each with its kind |
| **Form** | A dropdown with the [forms](forms.md) of your site | Which form the page shows; see [Put a form on your site](forms.md#put-a-form-on-your-site) |
| **Link** | A choice between an address, an entry, and a file, with the box or the picker that fits | Where a button or a teaser leads |
| **Video** | A box for the address of a video on YouTube or Vimeo, or of a video file | The address |
| **Color** | A color picker next to a box for the value | A color such as `#1a73e8` |
| **Time** | A time picker | A time of day such as `18:30` |
| **Users** | A search box to name users of the admin, such as an article's authors | The users, in the order they were picked |
| **List** | Short texts one below the other, with a button to add the next | The texts, in their order |
| **Table** | A grid of cells, with buttons to add and remove rows and columns | The rows with their cells |
| **Code** | A box with a typewriter font that keeps line breaks and indentation | The text, as typed |
| **Email** | A box for an email address. An address that can't be one is turned down | The address |
| **Phone** | A box for a phone number | The number, as typed |
| **Radio buttons** | The options you define, all in view, of which one can be chosen | The stored value of the chosen option |
| **Checkboxes** | The options you define, of which any number can be chosen | The stored values of the chosen options |
| **Section** | A heading, with optional text below it, that divides the form | Nothing |

A few details worth knowing:

- ferrotta removes spaces and line breaks at the start and end of every text value.
- **Rich text** keeps only harmless formatting. Scripts and other active content are removed when an entry is saved, and so are pictures that aren't [assets](assets.md).
- **Number** accepts a decimal point or a decimal comma, so both `19.90` and `19,90` work.
- **Entries** links to the entries of one collection, which may be the collection the field belongs to. An editor can also link drafts. When a linked entry is deleted later, the link stays stored and shows as a number until an editor removes it.
- **Image** accepts JPEG, PNG, GIF, BMP, WebP, and SVG files up to the [upload limit](assets.md#change-the-largest-upload), 20 MB unless changed. SVG files are [cleaned](assets.md#svg-pictures) on upload. See [Where uploads are kept](#where-uploads-are-kept).
- A field's type can't be changed afterward. Remove the field and add a new one instead; see [Remove a field](#remove-a-field) for what that means for existing entries.

### Field settings

Select a field in the list to open or close its settings.

| Setting | What it does |
| --- | --- |
| **Label** | The field's name in the entry form, in English and optionally in German. Without a label, ferrotta makes one from the handle, so `published_on` becomes **Published On** |
| **Handle** | The name the value is stored under: lowercase letters, digits, and underscores, unique within the collection. ferrotta fills it in from the English label until you type one yourself |
| **Instructions** | A hint shown below the field, in English and optionally in German |
| **Required** | Turn it on if entries can't be saved while the field is empty. A **Toggle** is always on or off, so it has no such setting |
| **Width** | How much of the form's width the field takes: 25, 33, 50, 66, 75, or 100 %. See [Put fields side by side](#put-fields-side-by-side) |
| **Options** | Only for **Select**, **Radio buttons**, and **Checkboxes**: the choices the editor can pick from |
| **Entries to link** | Only for **Link**: the collection whose entries the link may lead to. Without one, the link leads to addresses and files only |
| **Maximum number of users** | Only for **Users**: how many users may be named. Leave it empty for no limit, or enter `1` for a single author |
| **Maximum number of items** | Only for **List**: how many texts the list may hold. Leave it empty for no limit |
| **Collection** | Only for **Entries**: the collection whose entries can be linked |
| **Maximum number of entries** | Only for **Entries**: how many entries may be linked. Leave it empty for no limit, or enter `1` for a single link |
| **Maximum number of files** | Only for **Images** and **Files**: how many files the field may hold. Leave it empty for no limit |
| **Maximum number of rows** | Only for **Repeating group**: how many rows an entry may have. Leave it empty for no limit |
| **Fields of each row** | Only for **Repeating group**: the fields every row has |
| **Maximum number of blocks** | Only for **Content blocks**: how many blocks an entry may have. Leave it empty for no limit |
| **Kinds of blocks** | Only for **Content blocks**: the blocks editors can choose from, each with its own fields |
| **Tab** | Only when the form has several tabs: the tab the field is on |

A **Section** has a **Heading** and a **Text below the heading** instead, in English and optionally in German, and none of the other settings.

The handles `id`, `title`, `slug`, `published`, and `url` are taken by what every entry already has.

> [!WARNING]
> A field's handle can be changed only until you save the field for the first time. Afterward it's locked, because the entries' values are stored under it.

If a German text is missing, editors who use the admin in German see the English one.

### Options of a select field

For each choice, select **Add option** and fill in:

| Setting | What it does |
| --- | --- |
| **Stored value** | What ferrotta saves when the editor picks this option, such as `news`. Each value can be used once per field |
| **Text** | What the editor sees, in English and optionally in German. Without a text, the stored value is shown |

The form lists the options in the order of this list. To change the order, drag an option by the handle at its left edge. A **Select** field needs at least one option.

You can change an option's text at any time. If you change or remove its stored value, entries that used it keep the old value until someone edits them, and then have to pick a current option.

### Fields of a repeating group

A **Repeating group** lets editors add as many rows as they need, each with the same fields. In the group's settings, under **Fields of each row**, add and arrange the row's fields exactly as you do for the collection: choose a type, fill in the settings, and drag the fields into order.

A row can hold every type except another **Repeating group** and **Section**. Handles only have to be unique within the group, so two groups may both have a field called `label`.

Turn on **Required** for the group if every entry needs at least one row. **Required** on a field of the row applies to each row that exists.

### Kinds of blocks

A **Content blocks** field lets editors build a page from pieces: they add a block, choose what kind it is, and drag the blocks into the order they want. You decide which kinds there are and which fields each kind has.

1. Add a field of the type **Content blocks** and open its settings.
2. Under **Kinds of blocks**, select **Add a kind of block**.
3. Enter its **Name**, in English and optionally in German. Editors see this name when they add a block. The **Handle** follows the English name; it is what [templates](site.md#content-blocks-in-templates) tell the kinds apart by.
4. Under **Fields of each block**, add and arrange the fields exactly as you do for the collection.
5. Repeat this for every kind, then select **Save**.

A typical set of kinds is a text block with a heading and a **Rich text** field, a gallery with an **Images** field, and a quote with a **Textarea** and a **Text** field for the author.

- A block can hold every type except **Repeating group**, **Content blocks**, and **Section**.
- A kind may have no fields at all. Such a block only marks a place, for example a divider line.
- Handles of fields only have to be unique within their kind. `type` can't be used as a field's handle, because a block keeps its kind under that name.
- To change the order in which the kinds are offered, drag a kind by the handle at its left edge.
- A kind's handle can't be changed once it's saved.
- Turn on **Required** for the field if every entry needs at least one block.

> [!WARNING]
> When you remove a kind of block, the blocks of that kind stay in their entries until someone saves the entry again. The site no longer shows them, the entry form marks them as **Unknown block**, and saving the entry removes them for good.

## Put fields side by side

By default each field takes the full width of the form. Give neighboring fields a smaller **Width** and they share a line: two fields at 50 % sit side by side, as do three at 33 %, or one at 66 % next to one at 33 %. When the widths on a line add up to more than 100 %, the next field starts a new line.

On a phone or a narrow window, every field takes the full width again.

The list in the blueprint is laid out the same way, so you see which fields share a line, and each narrower field shows its width. A field whose settings are open takes the whole line while you edit it. Dragging works across lines: drop a field next to another to put it on that line.

## Split the form into tabs

A long form is easier to work with when it's split into tabs, such as **Content** and **SEO**.

1. In the blueprint, select **Add tab**. The fields you already have stay on the first tab, which is now called **Content**.
2. Give the new tab a **Tab name** in English and optionally in German. With several tabs, every tab needs an English name.
3. Select a tab to see its fields, and add fields to it as usual.
4. Select **Save**.

To move a field to another tab, open the field's settings and choose the tab under **Tab**. To change the order of the tabs, select a tab and use the arrow buttons next to its name. **Remove tab** removes the selected tab and moves its fields to the neighboring tab, so no field is lost. With one tab left, the form shows no tabs at all.

A red dot on a tab means one of its fields has a problem that keeps the blueprint from being saved.

## Change the order of fields

The entry form shows the fields in the order of the list.

1. Drag a field by the handle at its left edge to its new place.
2. Select **Save**.

With the keyboard, move to the handle with <kbd>Tab</kbd>, press <kbd>Space</kbd> to pick the field up, move it with the arrow keys, and press <kbd>Space</kbd> again to drop it. <kbd>Esc</kbd> cancels.

Reordering fields, moving them between tabs, and changing their width never change what entries hold.

## Remove a field

1. Select the trash icon at the right of the field.
2. Select **Save**.

The field disappears from the entry form. Each entry keeps the field's value until the entry is saved again; then the value is discarded for good. Until then, adding a field with the same handle and type brings the values back.

## Give the entries pages on your website

Open the blueprint, fill in **Address on the site** with a pattern such as `/blog/{slug}`, and select **Save**. Each published entry then has a page at that address, with `{slug}` replaced by the entry's slug. Leave the field empty for a collection whose entries need no pages of their own. [Your website](site.md) explains addresses and templates.

With an address that has a folder, such as `/blog/{slug}`, you can also turn on **Overview page**. Your site then lists the collection's published entries at `/blog`, the newest first. See [List a collection's entries](site.md#list-a-collections-entries).

With **Feed** turned on, your site offers the collection's newest entries as a feed, such as `/blog/feed.xml`. See [Feeds](search.md#feeds).

With **Arrange entries as a tree of pages** turned on, a page can be below another page, as in `/services/design`, and pages keep the order you give them. See [Page tree](tree.md).

## Keep versions and ask for approvals

In the blueprint, **Keep versions and drafts** saves changes to entries as drafts and keeps their history, and **Approval workflow** has entries approved before they're published. Both are off for a new collection. See [Versions and approvals](versions.md).

## Rename a collection

Open the blueprint, change the **Name** in English or German, and select **Save**. The handle stays the same.

## Delete a collection

1. Open the collection's blueprint.
2. Select **Delete collection** at the bottom right.
3. Confirm with **Delete collection**. The dialog says how many entries will be removed.

> [!WARNING]
> Deleting a collection also deletes all of its entries, for good. There is no trash to restore them from.

## Collections as files

Each collection is stored as a YAML file in the `content/collections` folder of your ferrotta installation, named after its handle. The admin writes these files, and you can also edit them by hand or keep them in version control. A change to a file applies the next time a page in the admin loads.

```yaml
title:
  en: Articles
  de: Artikel
route: /articles/{slug}
list: true
fields:
  - handle: summary
    type: textarea
    label:
      en: Summary
      de: Zusammenfassung
    instructions: One or two sentences for overview pages.
  - handle: body
    type: richtext
    required: true
  - handle: category
    type: select
    options:
      news:
        en: News
        de: Neuigkeiten
      guide: Guide
```

- The types are written `text`, `textarea`, `richtext`, `markdown`, `number`, `toggle`, `date`, and `select`.
- The types are completed by `entries`, `image`, `images`, `files`, `group`, `blocks`, and `section`.
- `route` is the collection's [address on the site](site.md#give-a-collection-an-address). Leave the line out for a collection without pages.
- `feed: true` offers the collection's newest entries as a [feed](search.md#feeds). It needs a `route`.
- `tree: true` arranges the entries as a [tree of pages](tree.md). It needs a `route`.
- `list: true` turns on the [overview page](site.md#list-a-collections-entries) at the address's folder, here `/articles`. It needs a `route` with a folder.
- A text is written either once, for every language, or as one text per language under `en` and `de`.
- A field's `width` is a number: `25`, `33`, `50`, `66`, `75`, or `100`.
- An `entries` field names its `collection` and may set `max`. A `group` field lists the fields of its rows under `fields` and may set `max`.
- A `blocks` field lists its kinds of blocks under `sets` and may set `max`. Each kind has a `handle`, an optional `label`, and its `fields`:

  ```yaml
  - handle: content
    type: blocks
    sets:
      - handle: text
        label:
          en: Text
          de: Text
        fields:
          - handle: heading
            type: text
          - handle: body
            type: richtext
      - handle: divider
  ```

- A form with several tabs has `tabs` instead of `fields`; each tab has a `title` and its own `fields`:

  ```yaml
  title: Articles
  tabs:
    - title: Content
      fields:
        - handle: subtitle
          type: text
          width: 50
        - handle: downloads
          type: group
          fields:
            - handle: label
              type: text
              required: true
    - title: SEO
      fields:
        - handle: related
          type: entries
          collection: articles
          max: 3
  ```

- Use only letters, digits, hyphens, and underscores in the file name, and end it with `.yaml`. ferrotta ignores every other file in the folder.
- When you save a blueprint in the admin, ferrotta rewrites the file. Comments in it are lost.

To keep your content folder somewhere else, set `CONTENT_PATH` in your `.env` file. A relative path starts at ferrotta's folder:

```ini
CONTENT_PATH=/var/www/my-site/content
```

The server must be allowed to write to this folder, or creating and saving collections in the admin fails.

### Where uploads are kept

Pictures uploaded through an **Image** field go to the **Assets** [container](assets.md#containers), which keeps its files in `storage/app/public/uploads`, served under `/storage/uploads/`, unless you changed it. Include this folder in your backups.

Removing a picture from an entry, replacing it, or deleting the entry doesn't delete the file. You browse, reuse, and delete uploads under [Assets](assets.md).

### When a file has a mistake

If a file you edited by hand isn't valid, for example because of an unknown `type`, a `select` field without `options`, or a handle that's used twice, ferrotta shows an error page instead of the collection. The **Collections** list shows the error too, until the file is fixed.

The error names the file and the problem, such as:

```text
`content/collections/articles.yaml` isn't a valid collection: the select field `category` needs `options`
```

ferrotta writes this message to its log. While `APP_DEBUG=true` is set in `.env`, the error page in the browser shows it too.

## What isn't possible yet

- An **Images** or **Files** field that takes only some kinds of file, such as PDFs only, or that uploads to a container of your choice.
- Groups or content blocks inside groups or blocks, and dragging a field onto another tab instead of choosing the tab in its settings.
- Copying a kind of block to another field or collection, and blocks that several collections share.
- Changing a collection's handle, a saved field's handle, or a field's type.
- A **Link** that leads to entries of more than one collection, a **Color** field with a fixed palette to choose from, a date together with a time in one field, and dragging the items of a **List** or the rows of a **Table** into another order.
