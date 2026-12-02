# Assets

Assets are the pictures and files of your website. Under **Assets** in the sidebar you upload them, find them again, describe your pictures, and delete what you no longer need. Every picture you upload in an entry appears here too.

## See your assets

Select **Assets** in the sidebar. Each file is shown with a preview, its name, and its size, the newest first. More than 24 files are split into pages; use **Previous** and **Next** below the list.

To find a file, type part of its name into **Search**, or press <kbd>Ctrl</kbd> + <kbd>F</kbd> (<kbd>⌘</kbd> + <kbd>F</kbd> on a Mac) to jump there.

## Upload files

1. Select **Upload files**.
2. Choose one or more files.

You can also drag files from your computer onto the list. The new files appear at the top once the upload is done.

- CRUST accepts pictures as JPEG, PNG, GIF, BMP, or WebP, and PDF files.
- A file may be up to 20 MB.
- SVG files are not accepted, because an SVG can carry scripts.

When a file can't be uploaded, its name appears above the list with the reason:

| Message | What to do |
| --- | --- |
| **Upload a JPEG, PNG, GIF, BMP, or WebP picture, or a PDF.** | Use one of these file types. CRUST looks at the file's content, so renaming a file doesn't help |
| **The file may be at most 20 MB.** | Make the file smaller, for example by saving the picture at a lower resolution |
| **The file couldn't be uploaded.** | Check your connection and try again |

The other files of the same upload are not affected.

## Rename a file and describe a picture

Select a file to open it.

- **Name** is what you see and search for under **Assets**. It starts out as the name the file had on your computer. Changing it doesn't change the file's address.
- **Description of the picture** says what a picture shows. Your site uses it as the picture's alternative text wherever the picture appears, which helps visitors who can't see it, and search engines. PDFs don't have this field.

Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac).

## Use a picture in an entry

An entry's **Image** field offers two ways to fill it:

- **Upload image** takes a new file from your computer. It's added to your assets as well.
- **Choose from assets** opens a panel with the pictures you've already uploaded. Type into **Search** to narrow them down by name, and select a picture to use it.

So one picture can appear in as many entries as you like without being uploaded again. See [Pictures](entries.md#pictures).

## Link to a file

Every file has an address on your website. Open the file and look under **File**:

- **Open file** at the top right shows it in a new tab.
- **Copy address** puts its address on your clipboard, for example to link a PDF from a text or a [menu](navigation.md#a-link-to-any-address).

An entry can't hold a PDF in a field of its own yet.

## See where a file is used

Open a file. **Used in** lists the entries that show it in an **Image** field; select one to open it. Links to the file's address written into a text or a menu are not listed.

## Delete a file

1. Open the file.
2. Select **Delete file** and confirm.

The file is removed from the server for good. If entries still show it, the confirmation says how many: their pages are left with a missing picture until you choose another one there. Removing a picture from an entry, or deleting the entry, doesn't delete the file.

## Where the files are kept

Files are stored in `storage/app/public/uploads` of your CRUST installation and served under `/storage/uploads/`. Include this folder and the database in your backups: the folder holds the files, and the database holds their names and descriptions.

### Files uploaded before the asset library existed

Pictures uploaded with an earlier version of CRUST are in the folder but not yet under **Assets**. Add them once from the terminal:

```sh
cargo run -- assets:import
```

The command adds every file in the uploads folder that isn't listed yet and says how many it added. Running it again does no harm.

## What isn't possible yet

- Folders, tags, or other ways to sort assets.
- Other file types, such as videos, Word documents, or SVG.
- A field that holds a PDF or several pictures. An **Image** field holds one picture.
- Cropping or resizing pictures. Your site shows the file as it was uploaded.
- Replacing a file while keeping its address.
- Deleting several files at once.
