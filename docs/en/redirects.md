# Redirects

A redirect sends visitors who ask for one address on to another. Use it when a page moved, when you took a page down and want its visitors to land somewhere useful, or to give a long address a short one. Search engines follow redirects too, so a moved page keeps what it earned.

Open **Redirects** in the sidebar to see the redirects of the [website](websites.md) you're working on. You need the permission **Manage redirects**; see [Users](users.md#what-a-role-can-allow). The editor role that comes with ferrotta doesn't have it.

## Create a redirect

1. Select **Redirects** in the sidebar, then **New redirect**.
2. Under **From**, enter the address visitors ask for, such as `/old-page`. It starts with `/` and is an address of the website you're working on.
3. Under **To**, enter where they should land: an address of the same website, such as `/new-page`, or a whole URL, such as `https://example.com/shop`.
4. Choose the **Kind**; see [Permanent or temporary](#permanent-or-temporary).
5. Select **Create redirect**.

The redirect works right away. A slash at the end makes no difference: `/old-page` also covers `/old-page/`.

What follows a `?` in the address a visitor asks for goes along to the new address, so `/old-page?ref=mail` leads to `/new-page?ref=mail`. If **To** has a `?` of its own, only that one counts.

### Redirect everything below an address

End **From** with `/*` to cover every address below it. `/blog/*` stands for `/blog/first`, `/blog/2026/second`, and so on, but not for `/blog` itself; give that a redirect of its own if you need one.

A `*` in **To** stands for whatever the `*` in **From** stood for:

| From | To | A visitor of | lands on |
| --- | --- | --- | --- |
| `/blog/*` | `/articles/*` | `/blog/first` | `/articles/first` |
| `/shop/*` | `https://shop.example.com/*` | `/shop/shoes/red` | `https://shop.example.com/shoes/red` |
| `/events/*` | `/calendar` | `/events/2025/fair` | `/calendar` |

When several redirects fit an address, the one for exactly that address wins, then the one with the longest **From**.

### Permanent or temporary

- **Permanent (301)** says the old address is gone for good. Search engines replace it with the new one, and browsers remember the redirect. This is the right kind for a page that moved.
- **Temporary (302)** says the old address will come back, such as during a campaign. Search engines keep the old address.

Because browsers remember permanent redirects, a visitor who followed one may keep landing on the new address for a while after you changed or deleted it.

## A page wins over a redirect

A redirect only works where your site has nothing to show. If an entry, a list, a term, a feed, or the search has a page at the address, visitors see that page and the redirect waits. Take the page down, or change its address, and the redirect takes over.

Addresses below `/admin` can't be redirected.

## Redirects ferrotta creates for you

When you change the slug of a published entry, its address changes with it. ferrotta then creates a permanent redirect from the old address to the new one, marked **Automatic** in the list, so links and bookmarks keep working. This needs a collection with an [address on the site](site.md#give-a-collection-an-address).

- Redirects that led to the old address now lead straight to the new one.
- A redirect away from the new address is removed, since the entry's page is there now.
- With [versions](versions.md), the redirect is created when the changed slug goes live, not while it's a draft.

An automatic redirect is a redirect like any other: change or delete it whenever you like. Once you save it, it loses the **Automatic** mark.

Nothing is created when a draft's slug changes, since nobody could have visited its page.

In a [page tree](tree.md), the same happens to every published page whose address changes: when you move it in the tree, when the slug of a page above it changes, when a page above it is deleted, and when the tree is turned on or off.

## See how redirects are used

The list shows for each redirect how often visitors followed it under **Visits**, and when someone last did under **Last visit**. A redirect nobody has followed for a long time may no longer be needed.

To find a redirect, type part of either address into **Search** above the list.

## Addresses that lead nowhere

ferrotta notes every address visitors asked for that has neither a page nor a redirect. Such an address often comes from an old link on another site, a bookmark, or a page you deleted.

1. Select **Redirects**, then **Pages not found**. The number on the button says how many addresses there are.
2. The list shows each address with how often it was asked for under **Visits** and when last under **Last visit**. The most wanted address comes first.
3. Select **Create redirect** next to an address that matters. The form opens with the address filled in; enter where it should lead and select **Create redirect**.

An address with a redirect leaves the list. **Remove** drops an address you don't care about, and **Clear list** drops all of them. An address that's asked for again comes back.

Many addresses in the list were never yours: programs that look for weak spots ask every site for addresses like `/wp-login.php`. Ignore those.

The list belongs to the [website](websites.md) chosen at the top of the admin. It keeps the 500 addresses asked for most recently, and no address longer than 255 characters.

## Change or delete a redirect

Select a redirect in the list, change its values, and select **Save**. To remove it, select **Delete redirect** on the same page. Visitors of its address then see **Page not found** again, unless a page is there.

## What isn't possible yet

- Seeing where the visitors of an address that leads nowhere came from.
- A redirect when a collection's address or a term's slug changes, or when an entry is unpublished or deleted. Create these by hand.
- Patterns other than `/*` at the end of an address, such as a `*` in the middle or regular expressions.
- Redirects that depend on the domain, the language of the visitor, or what follows the `?`.
- Importing and exporting redirects as a file.
