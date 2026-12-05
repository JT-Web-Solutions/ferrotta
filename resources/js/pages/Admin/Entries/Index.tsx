import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    ArrowDownIcon,
    ArrowUpIcon,
    ExternalLinkIcon,
    EyeIcon,
    EyeOffIcon,
    FileUpIcon,
    FilterIcon,
    ListTreeIcon,
    PlusIcon,
    SlidersHorizontalIcon,
    Trash2Icon,
    XIcon,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { Highlight } from '@/components/highlight';
import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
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
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { isHome, pageUrl, useWebsite } from '@/lib/site';
import type { Collection, Entry, Field, Paginator, SharedProps } from '@/types';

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
    /** What else the list is narrowed down by: a field's value, and a date between two moments. */
    filter: Filter;
    /** The fields the list can be narrowed down by. */
    filterable: Field[];
    /** Entries of the default website that the website being worked on doesn't have yet. */
    missing: { id: number; title: string; published: boolean }[];
}

type Status = 'published' | 'draft' | 'scheduled' | 'changed' | 'review';

interface Filter {
    field: string | null;
    value: string | null;
    date: 'updated_at' | 'created_at' | 'publish_at' | null;
    from: string | null;
    to: string | null;
}

/** A moment as the day it lies on here, for a date input. */
function dayOf(moment: string | null) {
    if (!moment) {
        return '';
    }

    const date = new Date(moment);
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** The first or the last moment of a day here, as the server reads it. */
function momentOf(day: string, end: boolean) {
    const date = new Date(`${day}T${end ? '23:59:59.999' : '00:00:00'}`);

    return Number.isNaN(date.getTime()) ? null : date.toISOString();
}

export default function Index({
    collection,
    entries,
    search,
    words,
    status,
    sort,
    filter,
    filterable,
    missing,
}: Props) {
    const { t, locale } = useTranslation();
    const can = useCan();
    const administrator = can('collections.manage');
    const editor = can(`entries:${collection.handle}`);
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;
    const website = useWebsite();
    const { websites } = usePage<SharedProps>().props;
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const [term, setTerm] = useState(search ?? '');
    const [value, setValue] = useState(filter.value ?? '');
    const narrowed = filter.field !== null || filter.date !== null;
    const [filtering, setFiltering] = useState(narrowed);
    const [field, setField] = useState(filter.field ?? '');
    const [dated, setDated] = useState<NonNullable<Filter['date']>>(filter.date ?? 'updated_at');
    const [selected, setSelected] = useState<number[]>([]);
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);
    const chosenField = filterable.find((other) => other.handle === field);
    const shown = entries.data.map((entry) => entry.id);
    const allSelected = shown.length > 0 && shown.every((id) => selected.includes(id));

    useEffect(() => () => clearTimeout(pending.current), []);

    // Another page or another filter shows other entries, so nothing of the old choice stays.
    useEffect(() => setSelected([]), [entries]);

    /** Publishes the chosen entries, or takes them off the site. */
    function publish(published: boolean) {
        router.put(
            `/admin/collections/${collection.handle}/selected-entries`,
            { ids: selected, published },
            { preserveScroll: true },
        );
    }

    function destroy() {
        router.delete(`/admin/collections/${collection.handle}/selected-entries`, {
            data: { ids: selected },
            preserveScroll: true,
        });
    }

    function toggle(id: number, chosen: boolean) {
        setSelected((before) => (chosen ? [...before, id] : before.filter((other) => other !== id)));
    }

    /** Asks for the list narrowed down by a field's value once typing pauses. */
    function narrowBy(handle: string, wanted: string, wait = 0) {
        setField(handle);
        setValue(wanted);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            show(term, sort, status, { ...filter, field: handle || null, value: wanted || null });
        }, wait);
    }

    function between(date: NonNullable<Filter['date']>, from: string | null, to: string | null) {
        setDated(date);
        show(term, sort, status, { ...filter, field: field || null, value: value || null, date, from, to });
    }

    function clearFilters() {
        setField('');
        setValue('');
        setFiltering(false);
        show(term, sort, status, { field: null, value: null, date: null, from: null, to: null });
    }

    /** Asks the server for the matching entries once typing pauses. */
    function searchFor(next: string) {
        setTerm(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            show(next, sort, status);
        }, 250);
    }

    /** Asks the server for the list with a search text and an order. The usual order isn't named. */
    function show(text: string, order: string, only: Status | null, by: Filter = filter) {
        const query: Record<string, string> = {};

        if (by.field && by.value) {
            query.field = by.field;
            query.value = by.value;
        }

        if (by.from || by.to) {
            query.date = by.date ?? 'updated_at';

            if (by.from) {
                query.from = by.from;
            }

            if (by.to) {
                query.to = by.to;
            }
        }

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
                    {editor && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<Link href={`/admin/collections/${collection.handle}/import`} />}
                        >
                            <FileUpIcon />
                            {t('imports.title')}
                        </Button>
                    )}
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
                    {editor && (
                        <Button nativeButton={false} render={<Link href={`${entriesUrl}/create`} />}>
                            <PlusIcon />
                            {t('entries.create')}
                        </Button>
                    )}
                </div>
            </div>

            {(entries.total > 0 || search || status || narrowed) && (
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
                    <Button
                        type="button"
                        variant={filtering ? 'secondary' : 'outline'}
                        aria-expanded={filtering}
                        onClick={() => (filtering && narrowed ? clearFilters() : setFiltering(!filtering))}
                    >
                        {filtering && narrowed ? <XIcon /> : <FilterIcon />}
                        {t(filtering && narrowed ? 'entries.filter.clear' : 'entries.filter.more')}
                    </Button>
                </div>
            )}

            {filtering && (
                <div className="flex flex-wrap items-end gap-x-6 gap-y-3 rounded-lg border bg-card p-4">
                    {filterable.length > 0 && (
                        <div className="flex flex-wrap items-center gap-2">
                            <NativeSelect
                                aria-label={t('entries.filter.field')}
                                value={field}
                                onChange={(event) => narrowBy(event.target.value, '')}
                            >
                                <NativeSelectOption value="">{t('entries.filter.field')}</NativeSelectOption>
                                {filterable.map((other) => (
                                    <NativeSelectOption key={other.handle} value={other.handle}>
                                        {other.label}
                                    </NativeSelectOption>
                                ))}
                            </NativeSelect>
                            {chosenField &&
                                (chosenField.type === 'toggle' ? (
                                    <NativeSelect
                                        aria-label={t('entries.filter.value')}
                                        value={value}
                                        onChange={(event) => narrowBy(field, event.target.value)}
                                    >
                                        <NativeSelectOption value="">{t('entries.filter.any')}</NativeSelectOption>
                                        <NativeSelectOption value="true">{t('entries.filter.on')}</NativeSelectOption>
                                        <NativeSelectOption value="false">{t('entries.filter.off')}</NativeSelectOption>
                                    </NativeSelect>
                                ) : chosenField.options.length > 0 ? (
                                    <NativeSelect
                                        aria-label={t('entries.filter.value')}
                                        value={value}
                                        onChange={(event) => narrowBy(field, event.target.value)}
                                    >
                                        <NativeSelectOption value="">{t('entries.filter.any')}</NativeSelectOption>
                                        {chosenField.options.map((option) => (
                                            <NativeSelectOption key={option.value} value={option.value}>
                                                {option.label}
                                            </NativeSelectOption>
                                        ))}
                                    </NativeSelect>
                                ) : (
                                    <Input
                                        className="w-48"
                                        aria-label={t('entries.filter.value')}
                                        placeholder={t('entries.filter.value')}
                                        value={value}
                                        onChange={(event) => narrowBy(field, event.target.value, 250)}
                                    />
                                ))}
                        </div>
                    )}
                    <div className="flex flex-wrap items-center gap-2">
                        <NativeSelect
                            aria-label={t('entries.filter.date')}
                            value={dated}
                            onChange={(event) =>
                                between(event.target.value as NonNullable<Filter['date']>, filter.from, filter.to)
                            }
                        >
                            <NativeSelectOption value="updated_at">{t('entries.updated_at')}</NativeSelectOption>
                            <NativeSelectOption value="created_at">{t('entries.created_at')}</NativeSelectOption>
                            <NativeSelectOption value="publish_at">{t('entries.publish_at')}</NativeSelectOption>
                        </NativeSelect>
                        <Input
                            type="date"
                            className="w-40"
                            aria-label={t('entries.filter.from')}
                            value={dayOf(filter.from)}
                            onChange={(event) => between(dated, momentOf(event.target.value, false), filter.to)}
                        />
                        <span className="text-sm text-muted-foreground">{t('entries.filter.until')}</span>
                        <Input
                            type="date"
                            className="w-40"
                            aria-label={t('entries.filter.to')}
                            value={dayOf(filter.to)}
                            onChange={(event) => between(dated, filter.from, momentOf(event.target.value, true))}
                        />
                    </div>
                </div>
            )}

            {selected.length > 0 && (
                <div
                    role="region"
                    aria-label={t('entries.selection.title')}
                    className="flex flex-wrap items-center gap-3 rounded-lg border bg-card px-4 py-3"
                >
                    <span className="mr-auto text-sm font-medium">
                        {t('entries.selection.count', { count: selected.length })}
                    </span>
                    <Button type="button" variant="outline" size="sm" onClick={() => publish(true)}>
                        <EyeIcon />
                        {t('entries.selection.publish')}
                    </Button>
                    <Button type="button" variant="outline" size="sm" onClick={() => publish(false)}>
                        <EyeOffIcon />
                        {t('entries.selection.unpublish')}
                    </Button>
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="outline" size="sm" />}>
                            <Trash2Icon />
                            {t('entries.selection.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('entries.selection.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('entries.selection.delete.description', { count: selected.length })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction variant="destructive" onClick={destroy}>
                                    {t('entries.delete.confirm')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                </div>
            )}

            {entries.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search || status || narrowed ? 'entries.search.empty' : 'entries.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    {editor && (
                                        <TableHead className="w-px">
                                            <Checkbox
                                                aria-label={t('entries.selection.all')}
                                                checked={allSelected}
                                                onCheckedChange={(chosen) => setSelected(chosen ? shown : [])}
                                            />
                                        </TableHead>
                                    )}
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
                                            {editor && (
                                                <TableCell className="w-px">
                                                    <Checkbox
                                                        aria-label={t('entries.selection.one', { title: entry.title })}
                                                        checked={selected.includes(entry.id)}
                                                        onCheckedChange={(chosen) => toggle(entry.id, chosen)}
                                                    />
                                                </TableCell>
                                            )}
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
                                                    <Badge variant="success">{t('entries.published')}</Badge>
                                                ) : entry.publish_at ? (
                                                    <Badge variant="outline">
                                                        {t('entries.scheduled_for', {
                                                            date: dates.format(new Date(entry.publish_at)),
                                                        })}
                                                    </Badge>
                                                ) : (
                                                    <Badge variant="warning">{t('entries.draft')}</Badge>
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

            {editor && missing.length > 0 && (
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
