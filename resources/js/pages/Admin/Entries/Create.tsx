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
    /** In a tree: the page the new entry will be below, if it was asked for. */
    parent: { id: number; title: string; path: string } | null;
}

export default function Create({ collection, templates, needs_approval, search_result: searchResult, parent }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={collection.title}>
            <Head title={t('entries.create')} />

            <EntryForm
                collection={collection}
                templates={templates}
                searchResult={searchResult}
                parent={parent ?? undefined}
                versions={{ needs_approval, review: null }}
                heading={
                    <div className="flex flex-col gap-1">
                        <h2 className="text-2xl font-semibold tracking-tight">{t('entries.create')}</h2>
                        {parent && (
                            <p className="text-sm text-muted-foreground">
                                {t('entries.tree.new_below', { title: parent.title })}
                            </p>
                        )}
                    </div>
                }
            />
        </AdminLayout>
    );
}
