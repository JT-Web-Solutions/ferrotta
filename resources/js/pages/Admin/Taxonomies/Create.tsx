import { Head } from '@inertiajs/react';

import { TaxonomyForm } from '@/components/taxonomy-form';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

export default function Create() {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('taxonomies.title')}>
            <Head title={t('taxonomies.create')} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('taxonomies.create')}</CardTitle>
                    <CardDescription>{t('taxonomies.create.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <TaxonomyForm submitLabel={t('taxonomies.create.submit')} />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
