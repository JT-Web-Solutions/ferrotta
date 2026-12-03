import { Head, Link } from '@inertiajs/react';
import { PlusIcon, SlidersHorizontalIcon } from 'lucide-react';
import { useState } from 'react';

import { SearchField } from '@/components/search-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    collections: { handle: string; title: string; fields: number; entries: number }[];
}

export default function Index({ collections }: Props) {
    const { t } = useTranslation();
    const administrator = useCan()('collections.manage');
    const [search, setSearch] = useState('');
    const term = search.trim().toLowerCase();
    const matching = collections.filter(
        (collection) => collection.title.toLowerCase().includes(term) || collection.handle.includes(term),
    );

    const createButton = administrator && (
        <Button nativeButton={false} render={<Link href="/admin/collections/create" />}>
            <PlusIcon />
            {t('collections.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('collections.title')}>
            <Head title={t('collections.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('collections.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('collections.description')}</p>
                </div>
                {collections.length > 0 && createButton}
            </div>

            {collections.length > 0 && <SearchField value={search} onChange={setSearch} />}

            {collections.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('collections.empty.title')}</CardTitle>
                        <CardDescription>{t('collections.empty.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>{createButton}</CardContent>
                </Card>
            ) : matching.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('collections.search.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('collections.name')}</TableHead>
                                    <TableHead>{t('collections.handle')}</TableHead>
                                    <TableHead className="text-right">{t('collections.fields')}</TableHead>
                                    <TableHead className="text-right">{t('collections.entries')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {matching.map((collection) => (
                                    <TableRow key={collection.handle}>
                                        <TableCell>
                                            <Link
                                                href={`/admin/collections/${collection.handle}/entries`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {collection.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="font-mono text-muted-foreground">
                                            {collection.handle}
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">{collection.fields}</TableCell>
                                        <TableCell className="text-right tabular-nums">{collection.entries}</TableCell>
                                        <TableCell className="text-right">
                                            {administrator && (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    render={
                                                        <Link href={`/admin/collections/${collection.handle}/edit`} />
                                                    }
                                                >
                                                    <SlidersHorizontalIcon />
                                                    {t('collections.edit')}
                                                </Button>
                                            )}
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
