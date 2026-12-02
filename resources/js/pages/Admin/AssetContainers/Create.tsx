import { Head } from '@inertiajs/react';

import { AssetContainerForm } from '@/components/asset-container-form';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

export default function Create({ disks }: { disks: string[] }) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('nav.assets')}>
            <Head title={t('assets.containers.create')} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('assets.containers.create')}</CardTitle>
                    <CardDescription>{t('assets.containers.create.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <AssetContainerForm disks={disks} />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
