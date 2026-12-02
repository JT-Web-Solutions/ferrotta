import type { Collection, Entry } from '@/types';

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

/** The entry's page on the site, which only a published entry of a collection with an address has. */
export function pageUrl(collection: Collection, entry: Pick<Entry, 'slug' | 'published'>) {
    if (!collection.route || !entry.published) {
        return null;
    }

    return isHome(collection, entry) ? '/' : collection.route.replace('{slug}', entry.slug);
}
