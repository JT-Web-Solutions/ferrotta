# Search engines

ferrotta tells search engines and social networks what each page of your site is about. Most of it happens without you doing anything. This page shows what your pages say about themselves, and how you change it for a single entry.

## What every page says about itself

The layout ferrotta comes with writes this into the head of every page:

| What | What it's for |
| --- | --- |
| Title and description | What a search result shows. See [Set what search engines see](globals.md#set-what-search-engines-see) |
| The page's one address (`rel="canonical"`) | Search engines count a page once, even when a link added something like `?utm_source=…` to its address. Every part of a list, such as `/blog?page=2`, has its own address |
| Open Graph and X card details | The title, description, picture, address, and language that social networks and messengers show for a shared link. The picture comes with its size and its description from **Assets** |
| Structured data (JSON-LD) | Describes the website with its search, the page itself, and the way to it from the home page, so a search engine can show more than a title and a text. Entries of a collection with a list or a feed are described as articles with the dates they were published and last changed, everything else as a web page |
| Who runs the website | With a name or a logo set under **Globals**, the structured data names the organization behind the site, its profiles elsewhere, and the publisher of each article |
| Icon and verification codes | The icon for browser tabs and search results, and the codes that prove to Google and Bing that the site is yours, once you set them under **Globals** |
| Other languages (`hreflang`) | Where the same entry is on your other [websites](websites.md) |

Addresses are written with `APP_URL` from `.env`. Enter the address your visitors use there, such as `https://example.com`.

A page that's hidden from search engines says so, and leaves out the structured data.

If you replaced `resources/views/site/layout.html` with a layout of your own, see [Search engine settings in templates](globals.md#search-engine-settings-in-templates) for the values you can write out.

## Set what search engines see for one entry

Every entry of a collection with an address has a **SEO** tab next to its fields:

1. Open the entry and select **SEO**.
2. Fill in what this page should say differently from the rest of the site:

    | Field | What it does |
    | --- | --- |
    | **Title for search engines** | Replaces the entry's title in search results and in the browser's tab. The site's name follows it |
    | **Description** | One or two sentences shown below the title in search results. Left empty, the site's description is used |
    | **Picture for shared links** | The picture social networks and messengers show for this page. 1200 × 630 pixels works best. Left empty, the site's picture is used |
    | **Hide from search engines** | Asks search engines to leave this page out, and keeps it out of the sitemap, the site's search, and feeds |

3. Select **Save**.

The site-wide values are set under **Globals**, **Search engines**; see [Globals](globals.md#set-what-search-engines-see).

Collections without an address have no **SEO** tab, since their entries have no pages.

The [API](api.md) returns these values with an entry's other fields, under `meta_title`, `meta_description`, `og_image`, and `noindex`. A [CSV import](import.md) can fill them through columns with these names.

### The search result preview

Above the fields, **Search result preview** shows roughly how a search engine lists the page: its address, its title with the site's name, and its description. It changes while you type.

Below it, ferrotta counts the characters. Search engines show about 60 characters of a title and about 160 of a description, and cut off what's longer. The count turns amber when a text is longer than that. You can still save it.

Search engines decide for themselves what they show. They may shorten a text or pick another passage from the page.

### Collections that already had these fields

Before the **SEO** tab existed, a collection needed fields with the handles `meta_title`, `meta_description`, `og_image`, or `noindex` in its blueprint. A collection that still has one keeps it where you put it, with your label, and the **SEO** tab shows only the others. To move a field to the **SEO** tab, remove it from the blueprint.

> [!WARNING]
> Removing a field from the blueprint leaves its values in the entries, and the **SEO** tab picks them up, as long as the type matches: a text for the title and the description, an image, and a toggle.

## Find pictures without a description

A picture's description is its alternative text on the site. Visitors who can't see the picture hear it read out, and search engines use it to understand the picture.

1. Select **Assets**.
2. Select **Pictures without alternative text** above the list. The number says how many there are in this container.
3. Open a picture, fill in **Description of the picture**, and select **Save**. See [Rename a file and describe a picture](assets.md#rename-a-file-and-describe-a-picture).

The list shows the pictures of every folder. Select the filter again to go back to the folders. It isn't shown when every picture has a description.

## Find addresses that lead nowhere

A link to a page that no longer exists costs you visitors, and search engines stop following it. ferrotta notes every address visitors asked for that has neither a page nor a redirect. See [Addresses that lead nowhere](redirects.md#addresses-that-lead-nowhere) for how to send them somewhere useful.

## Pictures that load fast

Fast pages rank better, and pictures are usually the heaviest part of a page. The `picture()` function of the site's templates writes a picture so that every visitor's browser loads a copy that fits its screen, in WebP, with its size so the page doesn't jump, and only once the visitor scrolls near it. See [The right size for every screen](site.md#the-right-size-for-every-screen).

For the large picture at the top of a page, set `loading="eager"`. The browser then fetches it before everything else.

## What isn't possible yet

- Other kinds of structured data, such as products, events, recipes, or questions and answers. A template can write its own `<script type="application/ld+json">`.
- Pictures in AVIF.
- Scripts for advertising or a tag manager. Add them to your layout. Matomo, Fathom Analytics, and Google Analytics are set up under [Tracking and consent](tracking.md).
- Scores or advice for a text, such as checking for a keyword.
- Seeing how a shared link looks on a social network.
- A separate title and description for social networks.
- Pages for search engines that the site's own search and feeds still show: **Hide from search engines** leaves a page out of all of them.
- An address for search engines that differs from the page's own.
