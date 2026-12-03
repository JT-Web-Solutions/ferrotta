import { Head, Link, router, usePage } from '@inertiajs/react';
import { ExternalLinkIcon, PlusIcon, SlidersHorizontalIcon } from 'lucide-react';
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
import { isHome, pageUrl, useWebsite } from '@/lib/site';
import type { Collection, Entry, Paginator, SharedProps } from '@/types';

interface Props {
    collection: Collection;
    entries: Paginator<Omit<Entry, 'data'>>;
    /** The text the list is filtered by, if any. */
    search: string | null;
    /** Entries of the default website that the website being worked on doesn't have yet. */
    missing: { id: number; title: string; published: boolean }[];
}

export default function Index({ collection, entries, search, missing }: Props) {
    const { t, locale } = useTranslation();
    const administrator = useCan()('collections.manage');
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;
    const website = useWebsite();
    const { websites } = usePage<SharedProps>().props;
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const [term, setTerm] = useState(search ?? '');
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching entries once typing pauses. */
    function searchFor(next: string) {
        setTerm(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get(entriesUrl, next.trim() ? { search: next.trim() } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 250);
    }

    return (
        <AdminLayout title={collection.title}>
            <Head title={collection.title} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="flex flex-wrap items-center gap-3 text-2xl font-semibold tracking-tight">
                        {collection.title}
                        {websites.length > 1 && <Badge variant="outline">{website.name}</Badge>}
                    </h2>
                    <p className="text-sm text-muted-foreground">
                        {t('collections.entries_count', { count: entries.total })}
                    </p>
                </div>
                <div className="flex flex-wrap gap-3">
                    {collection.list_url && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<a href={website.url + collection.list_url} target="_blank" rel="noreferrer" />}
                        >
                            <ExternalLinkIcon />
                            {t('entries.view_list')}
                        </Button>
                    )}
                    {administrator && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<Link href={`/admin/collections/${collection.handle}/edit`} />}
                        >
                            <SlidersHorizontalIcon />
                            {t('collections.edit')}
                        </Button>
                    )}
                    <Button nativeButton={false} render={<Link href={`${entriesUrl}/create`} />}>
                        <PlusIcon />
                        {t('entries.create')}
                    </Button>
                </div>
            </div>

            {(entries.total > 0 || search) && <SearchField value={term} onChange={searchFor} />}

            {entries.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search ? 'entries.search.empty' : 'entries.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('entries.title')}</TableHead>
                                    <TableHead>{t('entries.slug')}</TableHead>
                                    <TableHead>{t('entries.status')}</TableHead>
                                    <TableHead className="text-right">{t('entries.updated_at')}</TableHead>
                                    {collection.route && (
                                        <TableHead>
                                            <span className="sr-only">{t('entries.view')}</span>
                                        </TableHead>
                                    )}
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {entries.data.map((entry) => {
                                    const url = pageUrl(collection, entry, website.url);

                                    return (
                                        <TableRow key={entry.id}>
                                            <TableCell>
                                                <Link
                                                    href={`${entriesUrl}/${entry.id}/edit`}
                                                    className="font-medium underline-offset-4 hover:underline"
                                                >
                                                    {entry.title}
                                                </Link>
                                                {isHome(collection, entry) && (
                                                    <Badge variant="secondary" className="ml-3">
                                                        {t('entries.home')}
                                                    </Badge>
                                                )}
                                            </TableCell>
                                            <TableCell className="font-mono text-muted-foreground">
                                                {entry.slug}
                                            </TableCell>
                                            <TableCell>
                                                {entry.published ? (
                                                    <Badge>{t('entries.published')}</Badge>
                                                ) : entry.publish_at ? (
                                                    <Badge variant="outline">
                                                        {t('entries.scheduled_for', {
                                                            date: dates.format(new Date(entry.publish_at)),
                                                        })}
                                                    </Badge>
                                                ) : (
                                                    <Badge variant="secondary">{t('entries.draft')}</Badge>
                                                )}
                                            </TableCell>
                                            <TableCell className="text-right text-muted-foreground tabular-nums">
                                                {dates.format(new Date(entry.updated_at))}
                                            </TableCell>
                                            {collection.route && (
                                                <TableCell className="w-px text-right whitespace-nowrap">
                                                    {url && (
                                                        <Button
                                                            variant="outline"
                                                            size="sm"
                                                            nativeButton={false}
                                                            render={<a href={url} target="_blank" rel="noreferrer" />}
                                                        >
                                                            <ExternalLinkIcon />
                                                            {t('entries.view')}
                                                        </Button>
                                                    )}
                                                </TableCell>
                                            )}
                                        </TableRow>
                                    );
                                })}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <Pagination paginator={entries} />

            {missing.length > 0 && (
                <div className="flex flex-col gap-3">
                    <div className="flex flex-col gap-1">
                        <h3 className="text-lg font-semibold tracking-tight">
                            {t('entries.missing.title', { website: website.name })}
                        </h3>
                        <p className="text-sm text-muted-foreground">{t('entries.missing.description')}</p>
                    </div>
                    <Card className="py-0">
                        <CardContent className="px-0">
                            <Table>
                                <TableBody>
                                    {missing.map((entry) => (
                                        <TableRow key={entry.id}>
                                            <TableCell className="font-medium">{entry.title}</TableCell>
                                            <TableCell className="w-px text-right whitespace-nowrap">
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    size="sm"
                                                    onClick={() =>
                                                        router.post(`${entriesUrl}/${entry.id}/localizations`, {
                                                            website: website.handle,
                                                        })
                                                    }
                                                >
                                                    <PlusIcon />
                                                    {t('entries.websites.create')}
                                                </Button>
                                            </TableCell>
                                        </TableRow>
                                    ))}
                                </TableBody>
                            </Table>
                        </CardContent>
                    </Card>
                </div>
            )}
        </AdminLayout>
    );
}
