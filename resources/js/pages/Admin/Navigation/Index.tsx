import { Head, Link } from '@inertiajs/react';
import { PencilIcon, PlusIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    menus: { handle: string; title: string; items: number }[];
}

export default function Index({ menus }: Props) {
    const { t } = useTranslation();
    const administrator = useCan()('navigation.manage');

    const createButton = administrator && (
        <Button nativeButton={false} render={<Link href="/admin/navigation/create" />}>
            <PlusIcon />
            {t('navigation.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('navigation.title')}>
            <Head title={t('navigation.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('navigation.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('navigation.description')}</p>
                </div>
                {menus.length > 0 && createButton}
            </div>

            {menus.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('navigation.empty.title')}</CardTitle>
                        <CardDescription>{t('navigation.empty.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>{createButton}</CardContent>
                </Card>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('collections.name')}</TableHead>
                                    <TableHead>{t('collections.handle')}</TableHead>
                                    <TableHead className="text-right">{t('navigation.items')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {menus.map((menu) => (
                                    <TableRow key={menu.handle}>
                                        <TableCell>
                                            <Link
                                                href={`/admin/navigation/${menu.handle}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {menu.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="font-mono text-muted-foreground">{menu.handle}</TableCell>
                                        <TableCell className="text-right tabular-nums">{menu.items}</TableCell>
                                        <TableCell className="text-right">
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                nativeButton={false}
                                                render={<Link href={`/admin/navigation/${menu.handle}/edit`} />}
                                            >
                                                <PencilIcon />
                                                {t('navigation.edit')}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}
        </AdminLayout>
    );
}
