import { Head, Link } from '@inertiajs/react';
import { PlusIcon, SlidersHorizontalIcon } from 'lucide-react';
import { useState } from 'react';

import { SearchField } from '@/components/search-field';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useAdministrator } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    sets: { handle: string; title: string; fields: number }[];
}

export default function Index({ sets }: Props) {
    const { t } = useTranslation();
    const administrator = useAdministrator();
    const [search, setSearch] = useState('');
    const term = search.trim().toLowerCase();
    const matching = sets.filter((set) => set.title.toLowerCase().includes(term) || set.handle.includes(term));

    const createButton = administrator && (
        <Button nativeButton={false} render={<Link href="/admin/globals/create" />}>
            <PlusIcon />
            {t('globals.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('globals.title')}>
            <Head title={t('globals.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('globals.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('globals.description')}</p>
                </div>
                {sets.length > 0 && createButton}
            </div>

            {sets.length > 0 && <SearchField value={search} onChange={setSearch} />}

            {sets.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('globals.empty.title')}</CardTitle>
                        <CardDescription>{t('globals.empty.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>{createButton}</CardContent>
                </Card>
            ) : matching.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('globals.search.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('globals.name')}</TableHead>
                                    <TableHead>{t('globals.handle')}</TableHead>
                                    <TableHead className="text-right">{t('globals.fields')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {matching.map((set) => (
                                    <TableRow key={set.handle}>
                                        <TableCell>
                                            <Link
                                                href={`/admin/globals/${set.handle}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {set.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="font-mono text-muted-foreground">{set.handle}</TableCell>
                                        <TableCell className="text-right tabular-nums">{set.fields}</TableCell>
                                        <TableCell className="text-right">
                                            {administrator && (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    render={<Link href={`/admin/globals/${set.handle}/blueprint`} />}
                                                >
                                                    <SlidersHorizontalIcon />
                                                    {t('globals.edit_fields')}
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
