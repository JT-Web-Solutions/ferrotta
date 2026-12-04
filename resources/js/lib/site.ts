import { usePage } from '@inertiajs/react';

import type { Collection, Entry, SharedProps, Website } from '@/types';

/** The slug of the entry that answers `/` in a collection whose entries sit at the top of the site. */
const home = 'home';

/** Whether one of the collection's entries can be the site's home page: its entries sit at the top of the site. */
export function hasHome(collection: Collection) {
    return collection.route === '/{slug}';
}

/** Whether the entry is the site's home page, which is the one with the slug `home`. */
export function isHome(collection: Collection, entry: Pick<Entry, 'slug'>) {
    return hasHome(collection) && entry.slug === home;
}

/** The slug that makes an entry the home page. */
export const homeSlug = home;

/**
 * The entry's page on the site, which only a published entry of a collection with an address has.
 * `base` is what the addresses of the entry's website start with, such as `/en`.
 */
export function pageUrl(collection: Collection, entry: Pick<Entry, 'slug' | 'published' | 'path'>, base = '') {
    if (!collection.route || !entry.published) {
        return null;
    }

    // In a tree, the address holds the slugs of the pages above the entry.
    const slugs = (collection.tree && entry.path) || entry.slug;

    return isHome(collection, entry) ? base || '/' : base + collection.route.replace('{slug}', slugs);
}

/** The website being worked on in the admin. */
export function useWebsite(): Website {
    const { websites, website } = usePage<SharedProps>().props;

    return (
        websites.find((option) => option.handle === website) ??
        websites[0] ?? { handle: 'default', name: '', lang: 'en', url: '' }
    );
}
