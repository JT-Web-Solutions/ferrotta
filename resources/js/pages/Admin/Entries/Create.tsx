import { Head } from '@inertiajs/react';

import { EntryForm } from '@/components/entry-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { SearchResult, Collection } from '@/types';

interface Props {
    collection: Collection;
    templates: string[];
    /** Whether publishing asks the user for someone else's approval first. */
    needs_approval: boolean;
    /** What search engines show of a page that says nothing about itself. */
    search_result: SearchResult;
}

export default function Create({ collection, templates, needs_approval, search_result: searchResult }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={collection.title}>
            <Head title={t('entries.create')} />

            <EntryForm
                collection={collection}
                templates={templates}
                searchResult={searchResult}
                versions={{ needs_approval, review: null }}
                heading={<h2 className="text-2xl font-semibold tracking-tight">{t('entries.create')}</h2>}
            />
        </AdminLayout>
    );
}
