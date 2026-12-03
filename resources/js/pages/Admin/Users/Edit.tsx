import { Head, router, usePage } from '@inertiajs/react';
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
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { UserForm } from '@/components/user-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, User } from '@/types';

interface Props {
    user: User;
}

export default function Edit({ user }: Props) {
    const { t } = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const isMe = auth.user?.id === user.id;

    return (
        <AdminLayout title={t('users.title')}>
            <Head title={user.name} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{user.name}</CardTitle>
                </CardHeader>
                <CardContent>
                    <UserForm
                        user={user}
                        roleLocked={isMe}
                        submitLabel={t('common.save')}
                        actions={
                            !isMe && (
                                <AlertDialog>
                                    <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                        <Trash2Icon />
                                        {t('users.delete')}
                                    </AlertDialogTrigger>
                                    <AlertDialogContent>
                                        <AlertDialogHeader>
                                            <AlertDialogTitle>{t('users.delete.title')}</AlertDialogTitle>
                                            <AlertDialogDescription>
                                                {t('users.delete.description', { name: user.name })}
                                            </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                            <AlertDialogAction
                                                variant="destructive"
                                                onClick={() => router.delete(`/admin/users/${user.id}`)}
                                            >
                                                {t('users.delete')}
                                            </AlertDialogAction>
                                        </AlertDialogFooter>
                                    </AlertDialogContent>
                                </AlertDialog>
                            )
                        }
                    />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
