import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeftIcon, CornerUpRightIcon, Trash2Icon } from 'lucide-react';

import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { MissingPage, Paginator } from '@/types';

interface Props {
    pages: Paginator<MissingPage>;
}

export default function Missing({ pages }: Props) {
    const { t, locale } = useTranslation();
    const editor = useCan()('redirects.edit');

    return (
        <AdminLayout title={t('redirects.title')}>
            <Head title={t('redirects.missing.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('redirects.missing.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('redirects.missing.description')}</p>
                </div>
                <div className="flex flex-wrap items-center gap-3">
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/redirects" />}>
                        <ArrowLeftIcon />
                        {t('redirects.title')}
                    </Button>
                    {editor && pages.total > 0 && (
                        <Button
                            variant="outline"
                            onClick={() => router.delete('/admin/redirects/missing', { preserveScroll: true })}
                        >
                            <Trash2Icon />
                            {t('redirects.missing.clear')}
                        </Button>
                    )}
                </div>
            </div>

            {pages.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('redirects.missing.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('redirects.source')}</TableHead>
                                    <TableHead className="text-right">{t('redirects.hits')}</TableHead>
                                    <TableHead>{t('redirects.last_hit')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {pages.data.map((page) => (
                                    <TableRow key={page.id}>
                                        <TableCell className="max-w-md truncate font-mono font-medium">
                                            {page.path}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {page.hits.toLocaleString(locale)}
                                        </TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {new Date(page.last_hit_at).toLocaleDateString(locale, {
                                                dateStyle: 'medium',
                                            })}
                                        </TableCell>
                                        <TableCell
                                            className={cn('w-px text-right whitespace-nowrap', !editor && 'hidden')}
                                        >
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                nativeButton={false}
                                                render={
                                                    <Link
                                                        href={`/admin/redirects/create?${new URLSearchParams({ source: page.path })}`}
                                                    />
                                                }
                                            >
                                                <CornerUpRightIcon />
                                                {t('redirects.missing.redirect')}
                                            </Button>
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                onClick={() =>
                                                    router.delete(`/admin/redirects/missing/${page.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                            >
                                                <Trash2Icon />
                                                {t('redirects.missing.forget')}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <Pagination paginator={pages} />
        </AdminLayout>
    );
}
