import { Head, Link } from '@inertiajs/react';
import { DownloadIcon, SlidersHorizontalIcon } from 'lucide-react';

import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { Paginator } from '@/types';

interface Props {
    form: { handle: string; title: string };
    /** The questions whose answers the list shows. */
    columns: string[];
    submissions: Paginator<{ id: number; created_at: string; values: string[] }>;
}

export default function Index({ form, columns, submissions }: Props) {
    const { t, locale } = useTranslation();
    const manages = useCan()('forms.manage');
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });

    return (
        <AdminLayout title={t('forms.title')}>
            <Head title={form.title} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{form.title}</h2>
                    <p className="text-sm text-muted-foreground">{t('forms.submissions.description')}</p>
                </div>
                <div className="flex flex-wrap gap-2">
                    {submissions.total > 0 && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            // A download isn't a page, so the browser fetches it itself.
                            render={<a href={`/admin/forms/${form.handle}/export`} download />}
                        >
                            <DownloadIcon />
                            {t('forms.export')}
                        </Button>
                    )}
                    {manages && (
                        <Button
                            variant="outline"
                            nativeButton={false}
                            render={<Link href={`/admin/forms/${form.handle}/edit`} />}
                        >
                            <SlidersHorizontalIcon />
                            {t('forms.edit')}
                        </Button>
                    )}
                </div>
            </div>

            {submissions.total === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('forms.submissions.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('forms.submitted_at')}</TableHead>
                                    {columns.map((column, index) => (
                                        <TableHead key={index}>{column}</TableHead>
                                    ))}
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {submissions.data.map((submission) => (
                                    <TableRow key={submission.id}>
                                        <TableCell className="whitespace-nowrap">
                                            <Link
                                                href={`/admin/forms/${form.handle}/submissions/${submission.id}`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {dates.format(new Date(submission.created_at))}
                                            </Link>
                                        </TableCell>
                                        {submission.values.map((value, index) => (
                                            <TableCell key={index} className="max-w-64 truncate text-muted-foreground">
                                                {value}
                                            </TableCell>
                                        ))}
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <Pagination paginator={submissions} />
        </AdminLayout>
    );
}
