import { Head } from '@inertiajs/react';

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { UserForm } from '@/components/user-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { RoleOption } from '@/types';

interface Props {
    roles: RoleOption[];
}

export default function Create({ roles }: Props) {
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
                    <UserForm roles={roles} submitLabel={t('users.invite.submit')} />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
