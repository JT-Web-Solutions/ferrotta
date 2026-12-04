import { Head, Link, useForm } from '@inertiajs/react';
import { FileUpIcon } from 'lucide-react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { Collection } from '@/types';

interface Props {
    collection: Collection;
    /** The names a column of the file can have: `title`, `slug`, `published`, and one per field. */
    columns: string[];
    /** What kept the last file from being imported. */
    problems: { line: number | null; column: string | null; message: string }[];
}

export default function Import({ collection, columns, problems }: Props) {
    const { t, message } = useTranslation();
    const form = useForm<{ file: File | null }>({ file: null });
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post(`/admin/collections/${collection.handle}/import`, { forceFormData: true });
    }

    return (
        <AdminLayout title={collection.title}>
            <Head title={t('imports.title')} />

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('imports.title')}</CardTitle>
                    <CardDescription>{t('imports.description', { collection: collection.title })}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-6">
                    <div className="flex flex-col gap-2 text-sm">
                        <p>{t('imports.columns')}</p>
                        <p className="flex flex-wrap gap-1.5">
                            {columns.map((column) => (
                                <code key={column} className="rounded bg-muted px-1.5 py-0.5 font-mono text-xs">
                                    {column}
                                </code>
                            ))}
                        </p>
                        <p className="text-muted-foreground">{t('imports.columns.hint')}</p>
                    </div>

                    <form onSubmit={submit} noValidate className="flex flex-col gap-3">
                        <Label htmlFor="file">{t('imports.file')}</Label>
                        <Input
                            id="file"
                            type="file"
                            accept=".csv,text/csv"
                            aria-invalid={form.errors.file ? true : undefined}
                            onChange={(event) => form.setData('file', event.target.files?.[0] ?? null)}
                        />
                        {form.errors.file && <p className="text-sm text-destructive">{message(form.errors.file)}</p>}

                        <div className="mt-2 flex flex-wrap gap-3">
                            <Button type="submit" disabled={form.processing || !form.data.file}>
                                <FileUpIcon />
                                {t('imports.submit')}
                            </Button>
                            <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                                {t('common.cancel')}
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>

            {problems.length > 0 && (
                <Card className="w-full max-w-2xl" role="alert">
                    <CardHeader>
                        <CardTitle>{t('imports.problems')}</CardTitle>
                        <CardDescription>{t('imports.problems.description')}</CardDescription>
                    </CardHeader>
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('imports.problems.line')}</TableHead>
                                    <TableHead>{t('imports.problems.column')}</TableHead>
                                    <TableHead>{t('imports.problems.problem')}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {problems.map((problem, index) => (
                                    <TableRow key={index}>
                                        <TableCell className="tabular-nums">{problem.line ?? '–'}</TableCell>
                                        <TableCell className="font-mono text-xs">{problem.column ?? '–'}</TableCell>
                                        <TableCell className="whitespace-normal">{message(problem.message)}</TableCell>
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
