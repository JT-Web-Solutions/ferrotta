import { Head } from '@inertiajs/react';

import { RedirectForm } from '@/components/redirect-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** The address the redirect is for, when it comes from the list of pages that weren't found. */
    source: string | null;
}

export default function Create({ source }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('redirects.title')}>
            <Head title={t('redirects.create')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('redirects.create')}</h2>
                <p className="text-sm text-muted-foreground">{t('redirects.create.description')}</p>
            </div>

            <RedirectForm source={source ?? undefined} submitLabel={t('redirects.create.submit')} />
        </AdminLayout>
    );
}
