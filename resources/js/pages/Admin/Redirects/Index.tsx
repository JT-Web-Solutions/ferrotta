import { Head, Link, router } from '@inertiajs/react';
import { ArrowRightIcon, EyeIcon, PencilIcon, PlusIcon, SearchXIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { Paginator, SiteRedirect } from '@/types';

interface Props {
    redirects: Paginator<SiteRedirect>;
    /** The text the list is filtered by, if any. */
    search: string | null;
    /** How many addresses visitors asked for in vain. */
    missing: number;
}

export default function Index({ redirects, search, missing }: Props) {
    const { t, locale } = useTranslation();
    const editor = useCan()('redirects.edit');
    const [sought, setSought] = useState(search ?? '');
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching redirects once typing pauses. */
    function searchFor(next: string) {
        setSought(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get('/admin/redirects', next.trim() ? { search: next.trim() } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 250);
    }

    return (
        <AdminLayout title={t('redirects.title')}>
            <Head title={t('redirects.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('redirects.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('redirects.description')}</p>
                </div>
                <div className="flex flex-wrap items-center gap-3">
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/redirects/missing" />}>
                        <SearchXIcon />
                        {t('redirects.missing.link', { count: missing })}
                    </Button>
                    {editor && (
                        <Button nativeButton={false} render={<Link href="/admin/redirects/create" />}>
                            <PlusIcon />
                            {t('redirects.create')}
                        </Button>
                    )}
                </div>
            </div>

            {(redirects.total > 0 || search) && <SearchField value={sought} onChange={searchFor} />}

            {redirects.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search ? 'redirects.search.empty' : 'redirects.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('redirects.source')}</TableHead>
                                    <TableHead>{t('redirects.target')}</TableHead>
                                    <TableHead>{t('redirects.status')}</TableHead>
                                    <TableHead className="text-right">{t('redirects.hits')}</TableHead>
                                    <TableHead>{t('redirects.last_hit')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {redirects.data.map((redirect) => (
                                    <TableRow key={redirect.id}>
                                        <TableCell>
                                            <Link
                                                href={`/admin/redirects/${redirect.id}/edit`}
                                                className="font-mono font-medium underline-offset-4 hover:underline"
                                            >
                                                {redirect.source}
                                            </Link>
                                            {redirect.automatic && (
                                                <Badge variant="secondary" className="ml-2">
                                                    {t('redirects.automatic')}
                                                </Badge>
                                            )}
                                        </TableCell>
                                        <TableCell className="max-w-xs truncate font-mono text-muted-foreground">
                                            <ArrowRightIcon className="mr-2 inline size-3.5" aria-hidden />
                                            {redirect.target}
                                        </TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {t(`redirects.status.short.${redirect.status}`)}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">
                                            {redirect.hits.toLocaleString(locale)}
                                        </TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {redirect.last_hit_at
                                                ? new Date(redirect.last_hit_at).toLocaleDateString(locale, {
                                                      dateStyle: 'medium',
                                                  })
                                                : '–'}
                                        </TableCell>
                                        <TableCell className="w-px text-right whitespace-nowrap">
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                nativeButton={false}
                                                render={<Link href={`/admin/redirects/${redirect.id}/edit`} />}
                                            >
                                                {editor ? <PencilIcon /> : <EyeIcon />}
                                                {t(editor ? 'navigation.edit' : 'common.view')}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <Pagination paginator={redirects} />
        </AdminLayout>
    );
}
