# Assets

Assets are the pictures, videos, and files of your website. Under **Assets** in the sidebar you upload them, sort them into folders, tag them, describe your pictures, and delete what you no longer need. Every picture you upload in an entry appears here too.

> [!NOTE]
> What you can do here depends on your role. Sorting and editing files needs the right **Manage assets**, creating, changing, and deleting containers the right **Manage asset containers**. The editor role that comes with ferrotta has the first; see [Roles](users.md#roles).

## See your assets

Select **Assets** in the sidebar. You see the folders and files of one container, the newest files first, each with a preview, its name, and its size. More than 24 files are split into pages; use **Previous** and **Next** below the list.

A *container* is a place files are kept in, such as a folder on your server or an S3 bucket. ferrotta starts with one container, **Assets**. With several containers, the row below the heading switches between them. See [Containers](#containers).

To find a file, type part of its name into **Search**. The search looks through the whole container, not just the folder you are in, and shows each file's folder next to its size.

## Upload files

1. Open the container and the folder the files should go into.
2. Select **Upload files**.
3. Choose one or more files.

You can also drag files from your computer onto the list. The new files appear at the top once the upload is done.

ferrotta accepts these file types:

| Kind | Types |
| --- | --- |
| Pictures | JPEG, PNG, GIF, BMP, WebP, SVG |
| Videos | MP4, WebM, MOV |
| Documents | PDF |

A file may be up to 20 MB, unless whoever installed ferrotta [changed the limit](#change-the-largest-upload).

### SVG pictures

An SVG file can carry scripts, which would run in your visitors' browsers. ferrotta therefore cleans every SVG while it's uploaded: scripts, event handlers such as `onclick`, embedded foreign content, and links to other websites are removed, and the drawing itself is kept. An SVG that relies on such parts may look different afterwards, so check its preview.

### When an upload fails

The file's name appears above the list with the reason:

| Message | What to do |
| --- | --- |
| **Upload a picture (JPEG, PNG, GIF, BMP, WebP, SVG), a video (MP4, WebM, MOV), or a PDF.** | Use one of these file types. ferrotta looks at the file's content, so renaming a file doesn't help |
| **The file may be at most 20 MB.** | Make the file smaller, or have the [limit](#change-the-largest-upload) raised |
| **The file couldn't be uploaded.** | Check your connection and try again |

The other files of the same upload are not affected.

## Sort files into folders

Folders keep a container tidy. They exist in the admin only: a file's address on your website doesn't contain its folder, so moving a file never breaks a link.

- **Create a folder:** select **New folder**, type its name, and select **Save**. The folder is created inside the one you are in, so folders can be nested.
- **Open a folder:** select it above the files. The path above the list shows where you are; select a part of it to go back up.
- **Rename a folder:** open it, select the pencil next to the path, and save the new name. Everything inside comes along.
- **Delete a folder:** open it and select the bin next to the path. Only an empty folder can be deleted; otherwise you see **The folder still holds files or folders. Move or delete them first.**
- **Move a file:** open the file, choose another **Folder**, and select **Save**.

A folder's name may have up to 100 characters and no slashes. Two folders in the same place can't share a name.

A file can't be moved to another container.

### Move or delete several files at once

Move the pointer over a file and tick the box at its top left; once one file is chosen, every file shows its box. A bar above the files says how many are chosen:

- **Move:** choose the folder and select **Move here**. The files stay in their container.
- **Delete:** removes the chosen files for good, after you confirm. Entries that show them are left without that picture.
- **Clear the choice** unticks everything.

The choice covers the files you see; it's cleared when you open another folder or page.

## Tag files

Tags are words you give a file to find it again, across folders.

1. Open a file.
2. Under **Tags**, type a word and press <kbd>Enter</kbd> or a comma. Tags already used in the container are suggested while you type.
3. Select **Save**.

To remove a tag, select the **×** next to it, then save. A file can have up to 20 tags of up to 40 characters each.

Once a container has tags, they appear next to **Search**. Select one to see every file with that tag, in any folder; select it again to see all files.

## Rename a file and describe a picture

Select a file to open it.

- **Name** is what you see and search for under **Assets**. It starts out as the name the file had on your computer. Changing it doesn't change the file's address.
- **Description of the picture** says what a picture shows. Your site uses it as the picture's alternative text wherever the picture appears, which helps visitors who can't see it, and search engines. Videos and PDFs don't have this field.

Select **Save**, or press <kbd>Ctrl</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> on a Mac).

A video can be played right on this page.

To see every picture that has no description yet, select **Pictures without alternative text** above the list of assets; see [Find pictures without a description](seo.md#find-pictures-without-a-description).

### Let an AI service suggest the description

If an AI service is set up, **Suggest a description** appears below the description of JPEG, PNG, WebP, and BMP pictures.

1. Open the picture and select **Suggest a description**. This takes a few seconds.
2. Read the suggestion in **Description of the picture** and correct it where it's wrong or vague. The service sees the picture, but it doesn't know who or what matters in it.
3. Select **Save**. Until then nothing is kept.

The suggestion is written in your site's language (`SITE_LOCALE`) and replaces what was in the field. If no suggestion can be made, a message below the field says why: the service didn't accept the key, is busy, turned the request down, or didn't answer in time. ferrotta's log holds the service's own answer; with `LOG_CHANNEL=stderr` that's the window in which ferrotta runs.

The button is missing until a service is set up; see [Set up the AI service](#set-up-the-ai-service).

## Crop a picture

Cropping chooses the part of a picture your site shows. The uploaded file stays as it is, so you can change the crop or go back to the whole picture at any time.

1. Open the picture.
2. Select **Crop** above the large preview. A frame marks the part that's kept; the rest is darkened.
3. Drag a corner to resize the frame, drag inside it to move it, or drag outside it to draw a new one.
4. Select **Save**.

- **Shape** keeps the frame at a fixed shape, such as **16:9** or **1:1**, while you resize it. **Free** lets you choose any shape.
- **Left**, **Top**, **Width**, and **Height** show the frame in pixels of the uploaded picture. Type into them for an exact crop, or to crop without a mouse.
- **Whole picture** removes the crop.

The small previews below show how a wide, a square, and a tall cut of your crop would look.

After saving, the lists under **Assets**, the picture in **Image** fields, and your site show the cropped picture. A crop applies everywhere the picture is used; to show different parts of one picture in different places, upload it twice.

SVG files and GIFs can't be cropped.

> [!NOTE]
> The file's own address, shown under **File** and opened by **Open file**, still delivers the uncropped upload. Your site shows the crop wherever a template uses the `image` function, as the stock templates do. See [Smaller and cropped pictures](site.md#smaller-and-cropped-pictures).

## Set a picture's focal point

The focal point is the most important spot of a picture, such as a face. Wherever your site crops the picture to another shape, that spot stays in view.

1. Open the picture and, if **Crop** is selected, select **Focal point**.
2. Click the spot in the large preview. A dot marks it, and the three small previews below show how a wide, a square, and a tall crop would look.
3. Select **Save**.

With the preview focused, the arrow keys move the point by 1 %, and by 10 % with <kbd>Shift</kbd>. **Back to the middle** resets it; a new picture starts with its focal point in the middle. On a cropped picture the focal point stays inside the crop.

Whether a crop appears on your site depends on its templates: the focal point is used when a template asks for a picture in a fixed shape. See [Smaller and cropped pictures](site.md#smaller-and-cropped-pictures). The stock templates show pictures in their own shape, so there the focal point changes nothing.

Under **File** you also find the picture's **Dimensions** in pixels, and the size of its **Crop** if it has one.

## Use a picture in an entry

An entry's **Image** field offers two ways to fill it:

- **Upload image** takes a new picture from your computer. It's added to the **Assets** container as well.
- **Choose from assets** opens a panel with the pictures of all containers. Type into **Search** to narrow them down by name, and select a picture to use it.

So one picture can appear in as many entries as you like without being uploaded again. The entry remembers the picture itself, not its address, so renaming or moving the picture changes nothing for the entry. See [Pictures](entries.md#pictures).

## Link to a file

Every file has an address on your website. Open the file and look under **File**:

- **Open file** at the top right shows it in a new tab.
- **Copy address** puts its address on your clipboard, for example to link a PDF or a video from a text or a [menu](navigation.md#a-link-to-any-address).

To offer files for download on a page, give the collection a [**Files** field](entries.md#galleries-and-downloads).

## Replace a file

When a picture or a document has a newer version, put it in the old one's place instead of uploading it as a new file:

1. Open the file.
2. Under **File**, select **Replace file** and choose the new one.

The file keeps its address, its name, its description, its tags, and its place in every entry that shows it. The new file has to be of the same type as the old one, such as a PNG for a PNG; otherwise you see **Choose a file of the same type as the one it replaces.**

A picture's crop and focal point are reset, because they described the old picture. The smaller copies your site shows are made again and get new addresses, so visitors see the new picture right away. The file itself keeps its address, so a browser that loaded it before may show the old one for a while.

## See where a file is used

Open a file. **Used in** lists the entries that show it in an **Image**, **Images**, or **Files** field or as a picture in a **Rich text** field; select one to open it. Global sets that show it aren't listed, and neither are links to the file's address written into a text or a menu.

## Delete a file

1. Open the file.
2. Select **Delete file** and confirm.

The file is removed from its storage for good. If entries still show it, the confirmation says how many: their pages are left without that picture until you choose another one there. Removing a picture from an entry, or deleting the entry, doesn't delete the file.

## Containers

Each container keeps its files in a folder on a *disk*, a storage location ferrotta knows:

| Disk | Where the files are |
| --- | --- |
| `public` | On your server, in `storage/app/public`, served under `/storage/` |
| `s3` | In an S3 bucket, or in any storage that speaks the S3 protocol. It appears once [S3 is set up](#keep-files-in-an-s3-bucket) |

The container **Assets** (handle `main`) always exists. It uses the `public` disk and the folder `uploads` until you change that.

### Create a container

1. Under **Assets**, select **New container**.
2. Give it a **Name** in English and, if you like, in German.
3. Check the **Handle**, which identifies the container. It's suggested from the name, consists of lowercase letters, digits, and underscores, and can't be changed later.
4. Choose the **Disk**.
5. Type the **Folder on the disk** the files go into, such as `downloads` or `media/press`.
6. Select **Create container**.

Two containers on the same disk can't use the same folder, or a folder inside the other's.

### Private files

A container can keep its files away from visitors. Turn on **Private files** while you create it; this can't be changed afterwards. Such a container lives on the server's own disk, in `storage/app/private` under the folder you name, so you don't choose a **Disk**.

- A private file has no address on your site. Only people who are signed in to the admin can open it.
- A field that holds a private file shows nothing on the site, and the [API](api.md) leaves it out.
- To give a file to someone without an account, open it and select **Copy a link to pass on**. The link works for anyone for 7 days and can't be withdrawn earlier. Open the file again for a new link.

Private files are part of your [backups](deployment.md#back-up-your-site). A private file is marked **Private** next to its name.

### Change or delete a container

Open the container and select **Container settings**.

- The name can always be changed.
- **Disk** and **Folder on the disk** can only be changed while the container holds no files, because ferrotta doesn't move files between storage locations.
- **Delete container** is available for a container without files. The **Assets** container can't be deleted.

Deleting a container doesn't delete anything from the disk.

### Keep files in an S3 bucket

Add your bucket to the `.env` file of your installation and restart ferrotta:

```ini
AWS_ACCESS_KEY_ID=your-key
AWS_SECRET_ACCESS_KEY=your-secret
AWS_DEFAULT_REGION=eu-central-1
AWS_BUCKET=your-bucket
```

For a provider other than Amazon, such as Cloudflare R2, DigitalOcean Spaces, or MinIO, also set its endpoint:

```ini
AWS_ENDPOINT=https://objects.example.com
AWS_USE_PATH_STYLE_ENDPOINT=false
```

Set `AWS_USE_PATH_STYLE_ENDPOINT=true` if your provider asks for path-style addresses, as MinIO does. If the files are delivered from another address, such as a CDN, name it:

```ini
AWS_URL=https://cdn.example.com
```

After the restart, `s3` can be chosen as a container's **Disk**.

- The bucket must allow public reading. Your website links to the files directly, and ferrotta doesn't change the bucket's access rules.
- To move the **Assets** container itself to S3, change its disk in **Container settings** while it's still empty.

### Where containers are stored

Each container you create or change is a YAML file in `content/assets`, named after its handle, so it can be versioned along with your collections:

```yaml
title:
  en: Press
  de: Presse
disk: s3
path: media/press
```

Folders, tags, names, descriptions, crops, and focal points are in the database. Include the database, the `content` folder, and `storage/app/public` in your backups; files in a bucket are backed up with your storage provider. The smaller copies in `storage/app/private/asset-variants` need no backup.

If a container's file is removed while it still has assets, those assets show **The container “…” no longer exists** and their pictures are missing from your site. Creating a container with the same handle, disk, and folder brings them back.

## Change the largest upload

The limit is set in the `.env` file, in megabytes, and takes effect after a restart:

```ini
ASSETS_MAX_UPLOAD_MB=50
```

It applies to the **Assets** page and to the **Image**, **Images**, and **Files** fields of entries. A web server in front of ferrotta, such as nginx, has a limit of its own that must be at least as high.

## Set up the AI service

ferrotta can ask an AI service what a picture shows, and have it [write texts for the fields of entries](entries.md#let-an-ai-service-write-a-text). This is optional, and nothing is sent anywhere until you set it up. Any service that offers OpenAI's chat API works. For descriptions of pictures its model has to be one that can look at pictures; for texts any model will do.

Add the service to the `.env` file of your installation and restart ferrotta:

```ini
AI_API_URL=https://api.openai.com/v1
AI_API_KEY=your-key
AI_MODEL=gpt-4o-mini
```

| Setting | What it holds |
| --- | --- |
| `AI_API_URL` | The address of the service's API up to its version, without `/chat/completions` |
| `AI_API_KEY` | The key the service gave you. Leave it empty for a service that needs none, such as a model on your own computer |
| `AI_MODEL` | The name of the model, which is used for both descriptions and texts. Choose one that understands pictures if you want descriptions |
| `AI_TIMEOUT` | How many seconds the service gets to answer; 120 unless you set it |

Some addresses to start from; your provider's documentation lists the current address and the models that understand pictures:

| Service | `AI_API_URL` |
| --- | --- |
| OpenAI | `https://api.openai.com/v1` |
| Mistral | `https://api.mistral.ai/v1` |
| mittwald AI hosting | `https://llm.aihosting.mittwald.de/v1` |
| Ollama on your own computer | `http://localhost:11434/v1` |

Good to know:

- Each suggestion sends a copy of the picture, at most 1024 pixels wide, and a short instruction to the service. Nothing else about your site is sent. Check that this fits your privacy rules before you set up a service outside your own computers.
- Each text that's written sends what the person typed about it, the entry's title, the field's label, and a short instruction to the service. What the entry's fields hold isn't sent.
- The service may charge for each suggestion and each text.
- A suggestion is only made when someone selects **Suggest a description**, and a text only when someone asks for one in a field; ferrotta never does either on its own.
- With `AI_API_URL` or `AI_MODEL` empty, both features are off and their buttons are hidden.

## Add files that are already on the disk

Files that were put into a container's folder without ferrotta, or uploaded with a version before the asset library existed, are not listed under **Assets**. Add them from the terminal:

```sh
cargo run -- assets:import
```

The command looks through every container, adds each accepted file that isn't listed yet, and says how many it added. Subfolders on the disk become folders under **Assets**. Entries from an earlier version that still remember a picture by its address are pointed to the picture in the library, and pictures whose dimensions aren't known yet are measured. Such a picture is also measured when you open it under **Assets**. Running the command again does no harm.

## What isn't possible yet

- Different crops of one picture for different places, and rotating or mirroring a picture.
- Changing the uploaded file itself. A crop is applied to the copies your site shows.
- Smaller copies of SVG files and GIFs. Uploading AVIF pictures isn't possible either; your site's templates can [ask for copies in AVIF](site.md#smaller-and-cropped-pictures).
- Describing pictures without being asked, such as on upload or for many pictures at once. A description is suggested for one picture at a time.
- Other file types, such as Word documents or audio.
- Choosing which container a field uploads to. Uploads from an entry go to the **Assets** container.
- Moving a file to another container.
- Replacing a file with one of another type, such as a JPEG with a PNG.
- Private files in an S3 bucket, and making an existing container private or public.
- Showing a private file on the site to visitors who are signed in there. The site has no accounts for visitors.
