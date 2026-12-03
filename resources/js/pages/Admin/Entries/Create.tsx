import { Head } from '@inertiajs/react';

import { EntryForm } from '@/components/entry-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { Collection } from '@/types';

export default function Create({ collection, templates }: { collection: Collection; templates: string[] }) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={collection.title}>
            <Head title={t('entries.create')} />

            <EntryForm
                collection={collection}
                templates={templates}
                heading={<h2 className="text-2xl font-semibold tracking-tight">{t('entries.create')}</h2>}
            />
        </AdminLayout>
    );
}
