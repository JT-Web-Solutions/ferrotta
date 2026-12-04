import { Head } from '@inertiajs/react';

import { WorkflowForm } from '@/components/workflow-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    roles: { handle: string; title: string }[];
    users: { id: number; name: string; email: string }[];
}

export default function Create({ roles, users }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('workflows.title')}>
            <Head title={t('workflows.create')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('workflows.create')}</h2>
                <p className="text-sm text-muted-foreground">{t('workflows.create.description')}</p>
            </div>

            <WorkflowForm roles={roles} users={users} submitLabel={t('workflows.create.submit')} />
        </AdminLayout>
    );
}
