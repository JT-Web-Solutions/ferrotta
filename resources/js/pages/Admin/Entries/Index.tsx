import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    ArrowDownIcon,
    ArrowUpIcon,
    ExternalLinkIcon,
    FileUpIcon,
    ListTreeIcon,
    PlusIcon,
    SlidersHorizontalIcon,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { Highlight } from '@/components/highlight';
import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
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
    /** The words of the search, which the list marks. */
    words: string[];
    /** What the list is narrowed down to, such as `draft`, if anything. */
    status: Status | null;
    /** What the list is ordered by, such as `title` or, turned around, `-updated_at`. */
    sort: string;
    /** Entries of the default website that the website being worked on doesn't have yet. */
    missing: { id: number; title: string; published: boolean }[];
}

type Status = 'published' | 'draft' | 'scheduled' | 'changed' | 'review';

export default function Index({ collection, entries, search, words, status, sort, missing }: Props) {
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
            show(next, sort, status);
        }, 250);
    }

    /** Asks the server for the list with a search text and an order. The usual order isn't named. */
    function show(text: string, order: string, only: Status | null) {
        const query: Record<string, string> = {};

        if (only) {
            query.status = only;
        }

        if (text.trim()) {
            query.search = text.trim();
        }

        if (order !== '-updated_at') {
            query.sort = order;
        }

        router.get(entriesUrl, query, { preserveState: true, preserveScroll: true, replace: true });
    }

    /** A column's heading that orders the list by the column, and turns the order around when chosen again. */
    function sortable(column: string, label: string, descendingFirst = false) {
        const ascending = sort === column;
        const descending = sort === `-${column}`;
        const next = ascending ? `-${column}` : descending ? column : descendingFirst ? `-${column}` : column;

        return (
            <button
                type="button"
                className="-mx-2 inline-flex h-8 items-center gap-1.5 rounded-md px-2 outline-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50"
                aria-label={t('entries.sort_by', { column: label })}
                onClick={() => show(term, next, status)}
            >
                {label}
                {ascending && <ArrowUpIcon className="size-3.5" />}
                {descending && <ArrowDownIcon className="size-3.5" />}
            </button>
        );
    }

    const sorted = (column: string) =>
        sort === column ? 'ascending' : sort === `-${column}` ? 'descending' : undefined;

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
                    <Button
                        variant="outline"
                        nativeButton={false}
                        render={<Link href={`/admin/collections/${collection.handle}/import`} />}
                    >
                        <FileUpIcon />
                        {t('imports.title')}
                    </Button>
                    {collection.tree && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<Link href={`/admin/collections/${collection.handle}/tree`} />}
                        >
                            <ListTreeIcon />
                            {t('entries.tree.title')}
                        </Button>
                    )}
                    <Button nativeButton={false} render={<Link href={`${entriesUrl}/create`} />}>
                        <PlusIcon />
                        {t('entries.create')}
                    </Button>
                </div>
            </div>

            {(entries.total > 0 || search || status) && (
                <div className="flex flex-wrap items-center gap-3">
                    <SearchField value={term} onChange={searchFor} />
                    <NativeSelect
                        aria-label={t('entries.status')}
                        value={status ?? ''}
                        onChange={(event) => show(term, sort, (event.target.value || null) as Status | null)}
                    >
                        <NativeSelectOption value="">{t('entries.filter.all')}</NativeSelectOption>
                        <NativeSelectOption value="published">{t('entries.published')}</NativeSelectOption>
                        <NativeSelectOption value="draft">{t('entries.draft')}</NativeSelectOption>
                        <NativeSelectOption value="scheduled">{t('entries.filter.scheduled')}</NativeSelectOption>
                        {collection.revisions && (
                            <>
                                <NativeSelectOption value="changed">{t('entries.changed')}</NativeSelectOption>
                                <NativeSelectOption value="review">{t('entries.in_review')}</NativeSelectOption>
                            </>
                        )}
                    </NativeSelect>
                </div>
            )}

            {entries.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search || status ? 'entries.search.empty' : 'entries.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead aria-sort={sorted('title')}>
                                        {sortable('title', t('entries.title'))}
                                    </TableHead>
                                    <TableHead aria-sort={sorted('slug')}>
                                        {sortable('slug', t('entries.slug'))}
                                    </TableHead>
                                    <TableHead>{t('entries.status')}</TableHead>
                                    <TableHead
                                        className="hidden text-right xl:table-cell"
                                        aria-sort={sorted('created_at')}
                                    >
                                        {sortable('created_at', t('entries.created_at'), true)}
                                    </TableHead>
                                    <TableHead className="text-right" aria-sort={sorted('updated_at')}>
                                        {sortable('updated_at', t('entries.updated_at'), true)}
                                    </TableHead>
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
                                                    <Highlight text={entry.title} words={words} />
                                                </Link>
                                                {isHome(collection, entry) && (
                                                    <Badge variant="secondary" className="ml-3">
                                                        {t('entries.home')}
                                                    </Badge>
                                                )}
                                                {entry.excerpt && (
                                                    <p className="mt-1 max-w-xl text-sm whitespace-normal text-muted-foreground">
                                                        <Highlight text={entry.excerpt} words={words} />
                                                    </p>
                                                )}
                                            </TableCell>
                                            <TableCell className="font-mono text-muted-foreground">
                                                <Highlight text={entry.slug} words={words} />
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
                                                {entry.in_review ? (
                                                    <Badge variant="outline" className="ml-2">
                                                        {t('entries.in_review')}
                                                    </Badge>
                                                ) : (
                                                    entry.changed && (
                                                        <Badge variant="outline" className="ml-2">
                                                            {t('entries.changed')}
                                                        </Badge>
                                                    )
                                                )}
                                            </TableCell>
                                            <TableCell className="hidden text-right text-muted-foreground tabular-nums xl:table-cell">
                                                {dates.format(new Date(entry.created_at))}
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
