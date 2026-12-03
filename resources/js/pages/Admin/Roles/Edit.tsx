import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

import { RoleForm, type RoleValues } from '@/components/role-form';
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
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    role: RoleValues & { users: number };
    collections: { handle: string; title: string }[];
    every_website: { handle: string; name: string }[];
}

export default function Edit({ role, collections, every_website }: Props) {
    const { t, locale } = useTranslation();
    const title = role.title[locale] || role.title.en;

    return (
        <AdminLayout title={t('roles.title')}>
            <Head title={title} />

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{title}</CardTitle>
                    <CardDescription>{t('roles.edit.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <RoleForm
                        role={role}
                        collections={collections}
                        everyWebsite={every_website}
                        submitLabel={t('common.save')}
                        actions={
                            <AlertDialog>
                                <AlertDialogTrigger
                                    render={<Button type="button" variant="ghost" disabled={role.users > 0} />}
                                >
                                    <Trash2Icon />
                                    {t('roles.delete')}
                                </AlertDialogTrigger>
                                <AlertDialogContent>
                                    <AlertDialogHeader>
                                        <AlertDialogTitle>{t('roles.delete.title')}</AlertDialogTitle>
                                        <AlertDialogDescription>
                                            {t('roles.delete.description', { title })}
                                        </AlertDialogDescription>
                                    </AlertDialogHeader>
                                    <AlertDialogFooter>
                                        <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                        <AlertDialogAction
                                            variant="destructive"
                                            onClick={() => router.delete(`/admin/roles/${role.handle}`)}
                                        >
                                            {t('roles.delete')}
                                        </AlertDialogAction>
                                    </AlertDialogFooter>
                                </AlertDialogContent>
                            </AlertDialog>
                        }
                    />
                    {role.users > 0 && (
                        <p className="mt-3 text-right text-sm text-muted-foreground">{t('roles.in_use')}</p>
                    )}
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
