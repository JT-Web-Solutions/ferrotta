import { Head } from '@inertiajs/react';

import { RoleForm } from '@/components/role-form';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    collections: { handle: string; title: string }[];
    every_website: { handle: string; name: string }[];
}

export default function Create({ collections, every_website }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('roles.title')}>
            <Head title={t('roles.create')} />

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('roles.create')}</CardTitle>
                    <CardDescription>{t('roles.create.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <RoleForm
                        collections={collections}
                        everyWebsite={every_website}
                        submitLabel={t('roles.create.submit')}
                    />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
