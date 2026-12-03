import { Head, Link } from '@inertiajs/react';
import { PencilIcon, PlusIcon, UsersIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    roles: { handle: string; title: string; users: number; fixed: boolean }[];
}

export default function Index({ roles }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('roles.title')}>
            <Head title={t('roles.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div>
                    <h2 className="text-2xl font-semibold tracking-tight">{t('roles.title')}</h2>
                    <p className="text-muted-foreground">{t('roles.description')}</p>
                </div>
                <div className="flex gap-2">
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/users" />}>
                        <UsersIcon />
                        {t('users.title')}
                    </Button>
                    <Button nativeButton={false} render={<Link href="/admin/roles/create" />}>
                        <PlusIcon />
                        {t('roles.create')}
                    </Button>
                </div>
            </div>

            <Card className="py-0">
                <CardContent className="px-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{t('collections.name')}</TableHead>
                                <TableHead>{t('collections.handle')}</TableHead>
                                <TableHead className="text-right">{t('users.title')}</TableHead>
                                <TableHead />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {roles.map((role) => (
                                <TableRow key={role.handle}>
                                    <TableCell>
                                        {role.fixed ? (
                                            <span className="font-medium">{role.title}</span>
                                        ) : (
                                            <Link
                                                href={`/admin/roles/${role.handle}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {role.title}
                                            </Link>
                                        )}
                                    </TableCell>
                                    <TableCell className="font-mono text-muted-foreground">{role.handle}</TableCell>
                                    <TableCell className="text-right tabular-nums">{role.users}</TableCell>
                                    <TableCell className="text-right">
                                        {role.fixed ? (
                                            <span className="text-sm text-muted-foreground">{t('roles.fixed')}</span>
                                        ) : (
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                render={<Link href={`/admin/roles/${role.handle}/edit`} />}
                                            >
                                                <PencilIcon />
                                                {t('users.edit')}
                                            </Button>
                                        )}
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
