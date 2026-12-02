import type { Collection, Entry } from '@/types';

/** The slug of the entry that answers `/` in a collection whose entries sit at the top of the site. */
const home = 'home';

/** The entry's page on the site, which only a published entry of a collection with an address has. */
export function pageUrl(collection: Collection, entry: Pick<Entry, 'slug' | 'published'>) {
    if (!collection.route || !entry.published) {
        return null;
    }

    return collection.route === '/{slug}' && entry.slug === home ? '/' : collection.route.replace('{slug}', entry.slug);
}
