import { Head, Link, router, usePage } from '@inertiajs/react';
import { PencilIcon, PlusIcon, ShieldIcon, VenetianMaskIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { RoleOption, SharedProps, User } from '@/types';

interface Props {
    users: User[];
    roles: RoleOption[];
    /** The ids of the users the signed-in user may sign in as. */
    impersonable: number[];
}

export default function Index({ users, roles, impersonable }: Props) {
    const { t } = useTranslation();
    const { auth } = usePage<SharedProps>().props;

    return (
        <AdminLayout title={t('users.title')}>
            <Head title={t('users.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h2 className="text-2xl font-semibold tracking-tight">{t('users.title')}</h2>
                    <p className="text-muted-foreground">{t('users.description')}</p>
                </div>
                <div className="flex gap-2">
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/roles" />}>
                        <ShieldIcon />
                        {t('roles.title')}
                    </Button>
                    <Button nativeButton={false} render={<Link href="/admin/users/create" />}>
                        <PlusIcon />
                        {t('users.invite')}
                    </Button>
                </div>
            </div>

            <Card className="py-0">
                <CardContent className="px-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{t('users.name')}</TableHead>
                                <TableHead>{t('users.email')}</TableHead>
                                <TableHead>{t('users.role')}</TableHead>
                                <TableHead />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {users.map((user) => (
                                <TableRow key={user.id}>
                                    <TableCell>
                                        <Link
                                            href={`/admin/users/${user.id}/edit`}
                                            className="font-medium underline-offset-4 hover:underline"
                                        >
                                            {user.name}
                                        </Link>
                                        {user.id === auth.user?.id && (
                                            <span className="ml-2 text-muted-foreground">{t('users.you')}</span>
                                        )}
                                    </TableCell>
                                    <TableCell className="text-muted-foreground">{user.email}</TableCell>
                                    <TableCell>
                                        <Badge variant={user.role === 'admin' ? 'default' : 'secondary'}>
                                            {roles.find((role) => role.handle === user.role)?.title ?? user.role}
                                        </Badge>
                                    </TableCell>
                                    <TableCell className="text-right">
                                        {impersonable.includes(user.id) && (
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                onClick={() => router.post(`/admin/users/${user.id}/impersonation`)}
                                            >
                                                <VenetianMaskIcon />
                                                {t('users.impersonate.short')}
                                            </Button>
                                        )}
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            render={<Link href={`/admin/users/${user.id}/edit`} />}
                                        >
                                            <PencilIcon />
                                            {t('users.edit')}
                                        </Button>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
