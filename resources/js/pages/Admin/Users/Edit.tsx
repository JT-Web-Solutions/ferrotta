import { Head, router, usePage } from '@inertiajs/react';
import { ShieldOffIcon, Trash2Icon, VenetianMaskIcon } from 'lucide-react';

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
import { UserForm } from '@/components/user-form';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { RoleOption, SharedProps, User } from '@/types';

interface Props {
    user: User;
    roles: RoleOption[];
    /** Whether the signed-in user may sign in as this one. */
    impersonable: boolean;
}

export default function Edit({ user, roles, impersonable }: Props) {
    const { t } = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const isMe = auth.user?.id === user.id;

    return (
        <AdminLayout title={t('users.title')}>
            <Head title={user.name} />

            <Card className="w-full max-w-xl">
                <CardHeader className="flex flex-wrap items-center justify-between gap-3">
                    <CardTitle>{user.name}</CardTitle>
                    {impersonable && (
                        <Button
                            type="button"
                            variant="outline"
                            onClick={() => router.post(`/admin/users/${user.id}/impersonation`)}
                        >
                            <VenetianMaskIcon />
                            {t('users.impersonate')}
                        </Button>
                    )}
                </CardHeader>
                <CardContent>
                    <UserForm
                        user={user}
                        roles={roles}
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

            {user.two_factor && (
                <Card className="w-full max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('two_factor.title')}</CardTitle>
                        <CardDescription>{t('users.two_factor.description', { name: user.name })}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <AlertDialog>
                            <AlertDialogTrigger render={<Button type="button" variant="outline" />}>
                                <ShieldOffIcon />
                                {t('two_factor.turn_off')}
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>{t('two_factor.turn_off')}</AlertDialogTitle>
                                    <AlertDialogDescription>
                                        {t('users.two_factor.confirm', { name: user.name })}
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                    <AlertDialogAction
                                        variant="destructive"
                                        onClick={() => router.delete(`/admin/users/${user.id}/two-factor`)}
                                    >
                                        {t('two_factor.turn_off')}
                                    </AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                    </CardContent>
                </Card>
            )}
        </AdminLayout>
    );
}
