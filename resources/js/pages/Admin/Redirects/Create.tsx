import { Head } from '@inertiajs/react';

import { RedirectForm } from '@/components/redirect-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

export default function Create() {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('redirects.title')}>
            <Head title={t('redirects.create')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('redirects.create')}</h2>
                <p className="text-sm text-muted-foreground">{t('redirects.create.description')}</p>
            </div>

            <RedirectForm submitLabel={t('redirects.create.submit')} />
        </AdminLayout>
    );
}
