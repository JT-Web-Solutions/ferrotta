# Taxonomies

A taxonomy sorts entries by something they have in common: the topics of a blog, the tags of a recipe, the departments of a team. It is a list of terms, such as "Rust" or "Dessert". Editors give an entry its terms, and your site can show them, link them, and list every entry that holds a term.

Open **Taxonomies** in the sidebar to see the taxonomies of your site and how many terms each has.

## Create a taxonomy

You need the permission **Manage taxonomies**; see [Users](users.md#what-a-role-can-allow).

1. Open **Taxonomies** and select **New taxonomy**.
2. Enter a **Name**, in English and, if you like, in German. The admin shows the name in the language it's used in.
3. Check the **Handle**. It is the taxonomy's name in templates and files, made from the English name, and can't be changed later. It takes lowercase letters, digits, and underscores, and starts with a letter.
4. To give the terms pages on your site, enter an **Address on the site**, such as `/topics/{slug}`; see [Pages for terms](#pages-for-terms). Leave it empty for terms that only label entries.
5. Select **Create taxonomy**.

ferrotta then shows the taxonomy's terms, where you add the first ones.

To change the name or the address later, open **Taxonomies** and select **Settings** next to the taxonomy.

## Add and change terms

You need the permission **Edit terms**.

1. Open **Taxonomies** and select a taxonomy.
2. Type the name of a new term into the box at the top and select **Add term**.

A term has a name and a slug. The slug is the term's name in addresses and templates; ferrotta makes it from the name, so "Web Design" becomes `web-design`. Two terms of a taxonomy can't share a slug.

To rename a term or change its slug, select its name, change it, and select **Save**. Entries hold on to the term through the change. Changing the slug changes the address of the term's page, so links from other sites to the old address stop working.

Once a taxonomy has many terms, the search box above the list finds a term by its name or slug.

### Terms on several websites

Terms are shared by all your [websites](websites.md). A term keeps its slug everywhere, but each website other than the default one may call it differently: open the term and fill in **Name on "…"** for that website. A website without a name of its own shows the term's usual name.

### Delete a term

Open the term, select **Delete term**, and confirm. The term is gone for good. Entries that held it stay as they are and simply stop showing it.

## Give entries terms

Entries get terms through a field:

1. Open the collection's blueprint and add a field of the type **Terms**; see [Collections](collections.md#field-types).
2. Under **Taxonomy**, choose the taxonomy the field takes its terms from. To limit how many terms an entry may hold, such as one category, enter a **Maximum number of terms**.
3. Save the blueprint.

In an entry, the field is a search box. Type to find a term and select it; the terms an entry holds appear above the box, in the order they were chosen, each with a button to remove it. If you may edit terms, typing a word the taxonomy doesn't have yet offers to add it, so you don't have to leave the entry.

A collection can have several **Terms** fields, for the same taxonomy or for different ones, and so can a [global set](globals.md), a repeating group, and a content block.

## Pages for terms

A taxonomy with an **Address on the site** has pages of its own. With `/topics/{slug}`:

- `/topics/rust` is the page of the term with the slug `rust`. It lists the published entries that hold the term, newest first and ten to a page, from every collection that has a **Terms** field for the taxonomy.
- `/topics` lists all terms of the taxonomy by name, each linked to its page.

The address needs a folder in front of `{slug}`, so `/{slug}` alone isn't possible, and it can't be one a collection or another taxonomy already has.

Things to know:

- Only fields that stand directly in a collection count for a term's page. A **Terms** field inside a repeating group or a content block shows its terms, but doesn't put the entry on their pages.
- On another website than the default one, the pages live under that website's address, such as `/de/topics/rust`, and list that website's entries.
- The [sitemap](site.md#sitemap-and-robotstxt) names the list of terms and the page of every term that at least one published entry holds.
- The pages ferrotta comes with show an entry's terms as links to their pages.

To change how these pages look, or to show terms elsewhere, see [Taxonomies in templates](site.md#taxonomies-in-templates).

## Delete a taxonomy

Open **Taxonomies**, select **Settings** next to the taxonomy, then **Delete taxonomy**, and confirm. The taxonomy and all of its terms are removed for good. Entries stay, but no longer show the terms. A **Terms** field that still names the taxonomy stays in its blueprint and shows nothing until you remove it or point it to another taxonomy.

## Where taxonomies are stored

Each taxonomy is a file in `content/taxonomies`, named after its handle, such as `content/taxonomies/topics.yaml`. Keep these files in version control with the rest of `content`. The terms themselves live in the database, like entries.

## What isn't possible yet

- Fields for terms, such as a description or a picture. A term has a name and a slug.
- Terms below other terms, such as a category with subcategories.
- Filtering the list of entries in the admin by a term.
- Counting how many entries hold a term.
- Merging two terms into one.
