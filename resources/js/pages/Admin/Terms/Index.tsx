import { Head, Link, router, useForm } from '@inertiajs/react';
import { ExternalLinkIcon, PencilIcon, PlusIcon, SlidersHorizontalIcon } from 'lucide-react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import { useWebsite } from '@/lib/site';
import type { Paginator, Taxonomy, Term } from '@/types';

interface Props {
    taxonomy: Taxonomy;
    terms: Paginator<Term>;
    /** The text the list is filtered by, if any. */
    search: string | null;
}

export default function Index({ taxonomy, terms, search }: Props) {
    const { t, message } = useTranslation();
    const can = useCan();
    const administrator = can('taxonomies.manage');
    const editor = can('taxonomies.edit');
    const website = useWebsite();
    const termsUrl = `/admin/taxonomies/${taxonomy.handle}/terms`;
    const [sought, setSought] = useState(search ?? '');
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);
    const form = useForm({ title: '' });

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching terms once typing pauses. */
    function searchFor(next: string) {
        setSought(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get(termsUrl, next.trim() ? { search: next.trim() } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 250);
    }

    function add(event: FormEvent) {
        event.preventDefault();
        form.post(termsUrl, { preserveScroll: true, onSuccess: () => form.reset() });
    }

    const error = form.errors.title ?? (form.errors as Record<string, string | undefined>).slug;

    return (
        <AdminLayout title={t('taxonomies.title')}>
            <Head title={taxonomy.title} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{taxonomy.title}</h2>
                    <p className="text-sm text-muted-foreground">{t('terms.count', { count: terms.total })}</p>
                </div>
                {administrator && (
                    <Button
                        variant="outline"
                        nativeButton={false}
                        render={<Link href={`/admin/taxonomies/${taxonomy.handle}/edit`} />}
                    >
                        <SlidersHorizontalIcon />
                        {t('taxonomies.settings')}
                    </Button>
                )}
            </div>

            <form onSubmit={add} className={cn('flex w-full max-w-xl flex-col gap-2', !editor && 'hidden')}>
                <div className="flex gap-3">
                    <Input
                        aria-label={t('terms.add.label')}
                        placeholder={t('terms.add.label')}
                        aria-invalid={error !== undefined}
                        value={form.data.title}
                        onChange={(event) => form.setData('title', event.target.value)}
                    />
                    <Button type="submit" disabled={form.processing || form.data.title.trim() === ''}>
                        <PlusIcon />
                        {t('terms.add')}
                    </Button>
                </div>
                {error && <p className="text-sm text-destructive">{message(error)}</p>}
            </form>

            {(terms.total > 0 || search) && <SearchField value={sought} onChange={searchFor} />}

            {terms.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search ? 'terms.search.empty' : 'terms.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('collections.name')}</TableHead>
                                    <TableHead>{t('entries.slug')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {terms.data.map((term) => (
                                    <TableRow key={term.id}>
                                        <TableCell>
                                            <Link
                                                href={`${termsUrl}/${term.id}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {term.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="font-mono text-muted-foreground">{term.slug}</TableCell>
                                        <TableCell className="w-px text-right whitespace-nowrap">
                                            {taxonomy.route && (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    nativeButton={false}
                                                    render={
                                                        <a
                                                            href={
                                                                website.url +
                                                                taxonomy.route.replace('{slug}', term.slug)
                                                            }
                                                            target="_blank"
                                                            rel="noreferrer"
                                                        />
                                                    }
                                                >
                                                    <ExternalLinkIcon />
                                                    {t('entries.view')}
                                                </Button>
                                            )}
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                nativeButton={false}
                                                render={<Link href={`${termsUrl}/${term.id}/edit`} />}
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

            <Pagination paginator={terms} />
        </AdminLayout>
    );
}
