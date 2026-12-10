# Finding your way around

After you [sign in](signing-in.md), you work in the admin. This page explains what's on screen and how to change the language.

## The sidebar

The sidebar on the left is how you move between the areas of the admin. It's grouped into three sections:

| Section | Area | What it's for | Status |
| --- | --- | --- | --- |
| **Overview** | **Dashboard** | Your starting page | Available |
| **Content** | **Collections** | [Entries](entries.md) such as pages or articles | Available |
| | **Taxonomies** | [Topics, tags, and other terms](taxonomies.md) that sort entries | Available |
| | **Navigation** | [Your site's menus](navigation.md) | Available |
| | **Assets** | Images and files | Available |
| | **Globals** | [Values the whole site shares](globals.md), such as search engine settings | Available |
| | **Forms** | [Forms for your visitors](forms.md), and what they sent | Available |
| | **Redirects** | [Addresses that send visitors on](redirects.md) to another one | Available |
| **System** | **Approvals** | [Workflows](versions.md#set-up-an-approval-workflow) that have entries approved before they're published | Available |
| | **Users** | [People who can sign in](users.md), and their roles | Available |
| | **Settings** | [The page cache, email, and the system](settings.md) | Available |

The sidebar shows the areas your role allows. An administrator sees all of them; the editor role that comes with ferrotta sees those under **Overview** and **Content**; see [Roles](users.md#roles).

At the top of the sidebar, your site's name takes you back to the dashboard. At the bottom, your name opens a menu where you can [change your password](passwords.md#change-your-password) and [sign out](signing-in.md#sign-out).

### Make more room

To collapse the sidebar to a narrow strip of icons, select the button at the top left of the page, next to the page title, or press <kbd>Ctrl</kbd> + <kbd>B</kbd> (<kbd>⌘</kbd> + <kbd>B</kbd> on a Mac). Do the same to expand it again. While it's collapsed, hover over an icon to see its name.

On a phone or a narrow window, the sidebar is hidden. The same button slides it in over the page.

## The footer

At the bottom of every page, the footer shows the copyright notice and the version of the CMS you're running. Mention the version when you report a problem.

## Messages

When you save, create, or delete something, a short message appears at the bottom right of the window and disappears again after five seconds. A green check mark confirms that it worked. A red mark means nothing was saved because something is missing or not valid; the fields to correct are marked in the form.

When a page was open for too long, your next step isn't carried out and the message **This page has expired** appears. It stays until you select **Reload the page**; then repeat your last step. What you had typed is lost on reloading, so copy it first if you need it.

## Error pages

When a page can't be shown, ferrotta explains why on a page of its own, with the error's number above the explanation:

| Number | Page | What it means |
| --- | --- | --- |
| 403 | **You don't have access to this page** | Your [role](users.md#roles) doesn't include this area |
| 404 | **This page doesn't exist** | The address is wrong, or what it led to was deleted |
| 429 | **Too many requests** | Too much happened in a short time, such as several sign-in attempts. Wait a moment |
| 500 | **Something went wrong** | The server couldn't finish the request. The cause is in the log under `storage/logs` |
| 503 | **Back in a moment** | The site is being worked on |

**Go back** returns to where you came from, **To the dashboard** opens the dashboard. Visitors of your website see the same pages, with **To the home page** instead. A visitor who sends a form that was open for too long sees **This page has expired** under the number 403, with **Reload the page**.

While `APP_DEBUG` is `true`, as it is during development, a server error shows a technical page with the cause instead of **Something went wrong**.

## Keyboard shortcuts

| Shortcut on Windows and Linux | Shortcut on a Mac | What it does |
| --- | --- | --- |
| <kbd>Ctrl</kbd> + <kbd>S</kbd> | <kbd>⌘</kbd> + <kbd>S</kbd> | Saves the page you're editing, like its **Save** button |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | <kbd>⌘</kbd> + <kbd>F</kbd> | Moves to the [search of the admin](#search-the-admin) in the header |
| <kbd>Ctrl</kbd> + <kbd>K</kbd> | <kbd>⌘</kbd> + <kbd>K</kbd> | Opens or closes the [documentation](#get-help) |
| <kbd>Ctrl</kbd> + <kbd>B</kbd> | <kbd>⌘</kbd> + <kbd>B</kbd> | Collapses or expands the sidebar |

The buttons and the search box show their shortcut, so you don't have to remember them.

Saving works on every page with a form: entries, blueprints, a new collection, and your password. On pages without a form, its shortcut does what your browser normally does with it. Searching works on every page of the admin, so the shortcut no longer searches the page's text; use your browser's menu for that.

## Search the admin

The search field in the middle of the header finds things anywhere in the admin. Type at least two letters, and a list below the field shows what fits:

- **Entries** of every collection, by their title, their address, and the text of their fields. Drafts, unpublished changes, and entries without a page on the site are found too.
- **Terms** of your taxonomies, **files** by their name, alternative text, tags, and folder, and **users** by their name and email address.
- **Collections**, **taxonomies**, **global sets**, and **forms** by their names. These come first and take you to their entries, terms, values, or submissions.

Select a result to open it, or move with the arrow keys and press <kbd>Enter</kbd>. <kbd>Esc</kbd> closes the list.

Every word you type has to appear, in any order; upper and lower case make no difference. You only find what your [role](users.md) lets you open, and entries only of the websites you work on. The list shows up to ten entries, terms, files, and users, the best matches first.

The search follows every change made in the admin. After changes made by hand in the database, rebuild it together with the site's search; see [Keep the search up to date](search.md#keep-the-search-up-to-date). With a [search service](search.md#use-a-search-service), the admin's search uses it too, with an index of its own.

The list shows the ten best matches. Its last line, **Show all results**, opens a page with up to 50 of them. There, each result shows the text around the place that was found, with the words you searched for marked.

Not possible yet: more than 50 results, filtering the results by kind, and searching what visitors sent through forms, menus, and the text inside files such as PDFs.

## Get help

Select **Documentation** at the top right of any page, or press <kbd>Ctrl</kbd> + <kbd>K</kbd> (<kbd>⌘</kbd> + <kbd>K</kbd> on a Mac). This documentation opens in a panel beside the page, starting with the topic that fits what you're working on. Links between topics stay in the panel, and **All topics** takes you to the overview.

The page behind the panel stays as it is, so you can look something up while editing without losing unsaved changes. Close the panel with the button at its top right, with <kbd>Esc</kbd>, or with the shortcut again.

To find something, type into **Search the documentation** at the top of the panel. The cursor is already there when the panel opens, so you can start typing right away. ferrotta lists every section that contains all the words you typed, with the topic it belongs to; select one to open it at that section. Upper and lower case make no difference. Empty the box to return to the topic you were reading.

The documentation follows the admin's language: it is in German when the admin is in German, and in English otherwise. The search looks through the language you're reading.

## The dashboard

The dashboard is the first page you see. It shows a card for each main area: select **Open** on the **Collections** card to go to your content. When entries wait for an [approval](versions.md#approve-or-reject-an-entry) you may give, the dashboard lists them under **Waiting for your approval**. An overview of your content will follow.

## Change the language

The admin is available in English and German.

1. Select the language button at the top right of any page. It shows the current language.
2. Choose **English** or **Deutsch**.

The page switches right away, and your choice is kept after you sign out. You can also change the language on the sign-in page, before signing in.

Until you choose a language yourself, the admin is in the language the [installation was set up in](installation.md#choose-the-language), which is English unless German was chosen then.

> [!NOTE]
> Your choice is remembered by the browser you made it in, not by your account. On another device or browser, choose it once more.
