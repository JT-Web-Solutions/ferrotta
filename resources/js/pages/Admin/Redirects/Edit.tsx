import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

import { RedirectForm } from '@/components/redirect-form';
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
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { SiteRedirect } from '@/types';

interface Props {
    redirect: SiteRedirect;
}

export default function Edit({ redirect }: Props) {
    const { t } = useTranslation();
    const viewOnly = !useCan()('redirects.edit');

    return (
        <AdminLayout title={t('redirects.title')} viewOnly={viewOnly}>
            <Head title={redirect.source} />

            <div className="flex flex-col gap-1">
                <h2 className="font-mono text-2xl font-semibold tracking-tight">{redirect.source}</h2>
                <p className="text-sm text-muted-foreground">
                    {redirect.automatic ? t('redirects.automatic.description') : t('redirects.edit.description')}
                </p>
            </div>

            <RedirectForm
                // A saved redirect comes back cleaned up, so the form starts over from it.
                key={JSON.stringify([redirect.source, redirect.target, redirect.status])}
                redirect={redirect}
                submitLabel={t('common.save')}
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('redirects.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('redirects.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('redirects.delete.description', { source: redirect.source })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={() => router.delete(`/admin/redirects/${redirect.id}`)}
                                >
                                    {t('redirects.delete')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            />
        </AdminLayout>
    );
}
