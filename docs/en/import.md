# Importing entries

To bring content from another system or a spreadsheet into ferrotta, import a CSV file into a [collection](collections.md). Every row of the file becomes one [entry](entries.md).

You need the permission to work on the collection's entries; see [Users](users.md#what-a-role-can-allow).

## Prepare the file

Create the collection and its fields first, because a file can only fill fields that exist.

The first row of the file names the columns. Every other row is one entry:

```csv
title,slug,published,summary,featured
Baking bread,,yes,"Flour, water, and time",1
Sourdough,starter,,Slow and sour,
```

| Column | What it holds |
| --- | --- |
| `title` | The entry's title. This is the only column a file must have. |
| `slug` | The entry's slug. Left empty or left out, ferrotta makes it from the title. |
| `published` | `yes`, `true`, `1`, `x`, or `ja` publishes the entry. Anything else, or no such column, makes it a draft. |
| A field's handle | The field's value. You find the handles on the collection's blueprint page, and the import page lists them. |

The columns can be in any order, and you can leave out those you don't need. A field without a column stays empty.

Save the file as CSV in UTF-8. In Excel, choose **CSV UTF-8** when saving. Values are separated by commas or, as spreadsheets set to German do, by semicolons; ferrotta notices which. Put a value that contains the separator, a line break, or quotation marks in double quotes.

### What a field takes

| Field type | What to write in the cell |
| --- | --- |
| Text, Textarea, Markdown | The text. |
| Rich text | HTML, such as `<p>Hello</p>`. |
| Number | A number, with a decimal point or comma. |
| Toggle | `1` or `true` for on; empty, `0`, or `false` for off. |
| Date | A date as `2026-10-05`. |
| Select | The option's value, not its label. |
| Entries, Terms, Users, Images, Files | The ids of what the field links, separated by `|`, such as `12|15`. |
| List, Checkboxes | The texts or the options' values, separated by `|`. |
| Link | An address, or `entry::12` and `asset::7` for an entry and a file. |
| Color, Time | The value as ferrotta stores it, such as `#1a73e8` and `18:30`. |
| Repeating group, Content blocks, Table | The rows as JSON, as ferrotta stores them. |

## Import the file

1. Open the collection's entries and select **Import**.
2. Choose your file under **CSV file**.
3. Select **Import entries**.

ferrotta checks every row by the same rules as the entry form: required fields, the kind of value each field takes, and that each slug is free. Only when every row passes are the entries created, on the [website](websites.md) you're working on. You then see them in the list.

A published entry is live right away. In a collection with an [approval workflow](versions.md), an entry whose `published` says yes waits for approval, as it would after **Submit for approval**.

## When the file has problems

If anything is wrong, nothing is imported, and ferrotta lists every problem with its line in the file and its column. Correct the file and upload it again. Because nothing was created, you never end up with half of a file.

Common problems:

- **The collection has no field with this name**: a column's name is neither `title`, `slug`, or `published` nor a field's handle. Rename the column, or delete it.
- **A slug that's taken**: an entry of the collection, or an earlier row of the file, already has this slug. Give the row a slug of its own.
- **The file isn't saved as UTF-8**: export it again as **CSV UTF-8**.

## Limits

A file can be up to 5 MB and hold up to 2,000 rows. Split a larger one into several files.

## What you can't do yet

- Update entries that exist. An import only creates entries; importing the same file twice fails because the slugs are taken.
- Import files of other systems directly, such as Statamic's Markdown files or a WordPress export. Convert them to CSV first.
- Import other formats, such as JSON or Excel files.
- Upload pictures and files with an import. Upload them under [Assets](assets.md) first and put their ids in the file.
- Set an entry's publication date or template, or import into several websites at once.
- Import terms, users, redirects, or form submissions.
- Export entries.
