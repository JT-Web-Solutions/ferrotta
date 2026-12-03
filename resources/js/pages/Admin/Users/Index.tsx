import { Head, Link, usePage } from '@inertiajs/react';
import { PencilIcon, PlusIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, User } from '@/types';

interface Props {
    users: User[];
}

export default function Index({ users }: Props) {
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
                <Button nativeButton={false} render={<Link href="/admin/users/create" />}>
                    <PlusIcon />
                    {t('users.invite')}
                </Button>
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
                                            {t(`users.roles.${user.role}`)}
                                        </Badge>
                                    </TableCell>
                                    <TableCell className="text-right">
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
