import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { WorkflowForm } from '@/components/workflow-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { WorkflowValues } from '@/types';

interface Props {
    workflow: WorkflowValues;
    /** The names of the collections whose entries pass the workflow. */
    collections: string[];
    roles: { handle: string; title: string }[];
    users: { id: number; name: string; email: string }[];
}

export default function Edit({ workflow, collections, roles, users }: Props) {
    const { t, locale } = useTranslation();
    const title = workflow.title[locale] || workflow.title.en;

    return (
        <AdminLayout title={t('workflows.title')}>
            <Head title={title} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
                <p className="text-sm text-muted-foreground">
                    {collections.length > 0
                        ? t('workflows.used_by', { collections: collections.join(', ') })
                        : t('workflows.unused')}
                </p>
            </div>

            <WorkflowForm
                // A saved workflow comes back cleaned up, so the form starts over from it.
                key={JSON.stringify(workflow)}
                workflow={workflow}
                roles={roles}
                users={users}
                submitLabel={t('common.save')}
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('workflows.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('workflows.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('workflows.delete.description', { title })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={() => router.delete(`/admin/workflows/${workflow.handle}`)}
                                >
                                    {t('workflows.delete')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            />
        </AdminLayout>
    );
}
