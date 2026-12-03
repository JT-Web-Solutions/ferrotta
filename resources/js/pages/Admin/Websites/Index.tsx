import { Link } from '@inertiajs/react';
import { PencilIcon, PlusIcon } from 'lucide-react';

import { SettingsPage } from '@/components/settings-page';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslation } from '@/lib/i18n';

interface Props {
    websites: { handle: string; name: string; lang: string; url: string; entries: number; is_default: boolean }[];
}

export default function Index({ websites }: Props) {
    const { t } = useTranslation();

    return (
        <SettingsPage title={t('websites.title')}>
            <div className="flex flex-wrap items-center justify-between gap-4">
                <p className="max-w-2xl text-sm text-muted-foreground">{t('websites.description')}</p>
                <Button nativeButton={false} render={<Link href="/admin/settings/websites/create" />}>
                    <PlusIcon />
                    {t('websites.create')}
                </Button>
            </div>

            <Card className="py-0">
                <CardContent className="px-0">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{t('websites.name')}</TableHead>
                                <TableHead>{t('websites.lang')}</TableHead>
                                <TableHead>{t('websites.url')}</TableHead>
                                <TableHead className="text-right">{t('websites.entries')}</TableHead>
                                <TableHead />
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {websites.map((website) => (
                                <TableRow key={website.handle}>
                                    <TableCell>
                                        <Link
                                            href={`/admin/settings/websites/${website.handle}/edit`}
                                            className="font-medium underline-offset-4 hover:underline"
                                        >
                                            {website.name}
                                        </Link>
                                        {website.is_default && (
                                            <Badge variant="secondary" className="ml-3">
                                                {t('websites.default')}
                                            </Badge>
                                        )}
                                    </TableCell>
                                    <TableCell className="font-mono text-muted-foreground">{website.lang}</TableCell>
                                    <TableCell className="font-mono text-muted-foreground">{website.url}</TableCell>
                                    <TableCell className="text-right tabular-nums">{website.entries}</TableCell>
                                    <TableCell className="text-right">
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            render={<Link href={`/admin/settings/websites/${website.handle}/edit`} />}
                                        >
                                            <PencilIcon />
                                            {t('users.edit')}
                                        </Button>
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
