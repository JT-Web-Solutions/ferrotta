import { Head, Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    workflows: { handle: string; title: string; steps: number; collections: string[] }[];
}

export default function Index({ workflows }: Props) {
    const { t } = useTranslation();

    const createButton = (
        <Button nativeButton={false} render={<Link href="/admin/workflows/create" />}>
            <PlusIcon />
            {t('workflows.create')}
        </Button>
    );

    return (
        <AdminLayout title={t('workflows.title')}>
            <Head title={t('workflows.title')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('workflows.title')}</h2>
                    <p className="text-sm text-muted-foreground">{t('workflows.description')}</p>
                </div>
                {workflows.length > 0 && createButton}
            </div>

            {workflows.length === 0 ? (
                <Card className="max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('workflows.empty.title')}</CardTitle>
                        <CardDescription>{t('workflows.empty.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>{createButton}</CardContent>
                </Card>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('collections.name')}</TableHead>
                                    <TableHead className="text-right">{t('workflows.steps')}</TableHead>
                                    <TableHead>{t('workflows.collections')}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {workflows.map((workflow) => (
                                    <TableRow key={workflow.handle}>
                                        <TableCell>
                                            <Link
                                                href={`/admin/workflows/${workflow.handle}/edit`}
                                                className="font-medium underline-offset-4 hover:underline"
                                            >
                                                {workflow.title}
                                            </Link>
                                        </TableCell>
                                        <TableCell className="text-right tabular-nums">{workflow.steps}</TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {workflow.collections.length > 0
                                                ? workflow.collections.join(', ')
                                                : t('workflows.unused')}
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
