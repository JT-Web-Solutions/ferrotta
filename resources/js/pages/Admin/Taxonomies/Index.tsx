import { Head, Link } from '@inertiajs/react';
import { PlusIcon, SlidersHorizontalIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    taxonomies: { handle: string; title: string; terms: number }[];
}

export default function Index({ taxonomies }: Props) {
    const { t } = useTranslation();
    const can = useCan();
    const administrator = can('taxonomies.manage');
    const editor = can('taxonomies.edit');

    const createButton = administrator && (
        <Button nativeButton={false} render={<Link href="/admin/taxonomies/create" />}>
            <PlusIcon />
            {t('taxonomies.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('taxonomies.title')}>
            <Head title={t('taxonomies.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('taxonomies.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('taxonomies.description')}</p>
                </div>
                {taxonomies.length > 0 && createButton}
            </div>

            {taxonomies.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('taxonomies.empty.title')}</CardTitle>
                        <CardDescription>{t('taxonomies.empty.description')}</CardDescription>
                    </CardHeader>
                    {createButton && <CardContent>{createButton}</CardContent>}
                </Card>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('collections.name')}</TableHead>
                                    <TableHead>{t('collections.handle')}</TableHead>
                                    <TableHead className="text-right">{t('taxonomies.terms')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {taxonomies.map((taxonomy) => {
                                    const home = editor
                                        ? `/admin/taxonomies/${taxonomy.handle}/terms`
                                        : `/admin/taxonomies/${taxonomy.handle}/edit`;

                                    return (
                                        <TableRow key={taxonomy.handle}>
                                            <TableCell>
                                                <Link
                                                    href={home}
                                                    className="font-medium underline-offset-4 hover:underline"
                                                >
                                                    {taxonomy.title}
                                                </Link>
                                            </TableCell>
                                            <TableCell className="font-mono text-muted-foreground">
                                                {taxonomy.handle}
                                            </TableCell>
                                            <TableCell className="text-right tabular-nums">{taxonomy.terms}</TableCell>
                                            <TableCell className="text-right">
                                                {administrator && (
                                                    <Button
                                                        variant="ghost"
                                                        size="sm"
                                                        nativeButton={false}
                                                        render={
                                                            <Link href={`/admin/taxonomies/${taxonomy.handle}/edit`} />
                                                        }
                                                    >
                                                        <SlidersHorizontalIcon />
                                                        {t('taxonomies.settings')}
                                                    </Button>
                                                )}
                                            </TableCell>
                                        </TableRow>
                                    );
                                })}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}
        </AdminLayout>
    );
}
