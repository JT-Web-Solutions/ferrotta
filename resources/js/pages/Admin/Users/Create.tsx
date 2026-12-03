import { Head } from '@inertiajs/react';

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { UserForm } from '@/components/user-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

export default function Create() {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('users.title')}>
            <Head title={t('users.invite')} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('users.invite')}</CardTitle>
                    <CardDescription>{t('users.invite.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <UserForm submitLabel={t('users.invite.submit')} />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
