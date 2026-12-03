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
    forms: { handle: string; title: string; fields: number; pages: number; submissions: number }[];
}

export default function Index({ forms }: Props) {
    const { t } = useTranslation();
    const can = useCan();
    const manages = can('forms.manage');
    const reads = can('forms.submissions');
    const [search, setSearch] = useState('');
    const term = search.trim().toLowerCase();
    const matching = forms.filter((form) => form.title.toLowerCase().includes(term) || form.handle.includes(term));

    const createButton = manages && (
        <Button nativeButton={false} render={<Link href="/admin/forms/create" />}>
            <PlusIcon />
            {t('forms.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('forms.title')}>
            <Head title={t('forms.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('forms.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('forms.description')}</p>
                </div>
                {forms.length > 0 && createButton}
            </div>

            {forms.length > 0 && <SearchField value={search} onChange={setSearch} />}

            {forms.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('forms.empty.title')}</CardTitle>
                        <CardDescription>{t('forms.empty.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>{createButton}</CardContent>
                </Card>
            ) : matching.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('forms.search.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('forms.name')}</TableHead>
                                    <TableHead>{t('forms.handle')}</TableHead>
                                    <TableHead className="text-right">{t('forms.fields')}</TableHead>
                                    <TableHead className="text-right">{t('forms.pages')}</TableHead>
                                    <TableHead className="text-right">{t('forms.submissions')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {matching.map((form) => (
                                    <TableRow key={form.handle}>
                                        <TableCell>
                                            <Link
                                                href={
                                                    reads
                                                        ? `/admin/forms/${form.handle}/submissions`
                                                        : `/admin/forms/${form.handle}/edit`
                                                }
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {form.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="font-mono text-muted-foreground">{form.handle}</TableCell>
                                        <TableCell className="text-right tabular-nums">{form.fields}</TableCell>
                                        <TableCell className="text-right tabular-nums">{form.pages}</TableCell>
                                        <TableCell className="text-right tabular-nums">{form.submissions}</TableCell>
                                        <TableCell className="text-right">
                                            {manages && (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    render={<Link href={`/admin/forms/${form.handle}/edit`} />}
                                                >
                                                    <SlidersHorizontalIcon />
                                                    {t('forms.edit')}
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
