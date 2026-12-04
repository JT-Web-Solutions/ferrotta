import { router } from '@inertiajs/react';
import { ArchiveIcon, DownloadIcon, RotateCcwIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { SettingsPage } from '@/components/settings-page';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { fileSize } from '@/lib/assets';
import { useTranslation } from '@/lib/i18n';

interface Backup {
    /** The file's name, which says when the backup was made. */
    name: string;
    /** The size in bytes. */
    size: number;
    created_at: string | null;
}

interface Props {
    /** The backups on the server, newest first. */
    backups: Backup[];
    /** The disk every new backup is copied to as well, if one is set. */
    disk: string | null;
    /** Whether this installation's database can be backed up from here. */
    available: boolean;
}

export default function Backups({ backups, disk, available }: Props) {
    const { t, locale } = useTranslation();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const [files, setFiles] = useState(true);
    const [working, setWorking] = useState(false);
    /** The backup a dialog asks about, and what's to happen to it. */
    const [question, setQuestion] = useState<{ backup: Backup; action: 'restore' | 'delete' } | null>(null);
    const progress = { preserveScroll: true, onStart: () => setWorking(true), onFinish: () => setWorking(false) };
    const address = (backup: Backup) => `/admin/settings/backups/${encodeURIComponent(backup.name)}`;

    function confirm() {
        if (!question) {
            return;
        }

        if (question.action === 'restore') {
            router.post(`${address(question.backup)}/restoration`, {}, progress);
        } else {
            router.delete(address(question.backup), progress);
        }

        setQuestion(null);
    }

    if (!available) {
        return (
            <SettingsPage title={t('settings.backups.title')}>
                <Card className="w-full max-w-3xl">
                    <CardHeader>
                        <CardTitle>{t('settings.backups.title')}</CardTitle>
                        <CardDescription>{t('settings.backups.unavailable')}</CardDescription>
                    </CardHeader>
                </Card>
            </SettingsPage>
        );
    }

    return (
        <SettingsPage title={t('settings.backups.title')}>
            <Card className="w-full max-w-3xl">
                <CardHeader>
                    <CardTitle>{t('settings.backups.title')}</CardTitle>
                    <CardDescription>{t('settings.backups.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    <div className="flex items-center gap-3">
                        <Switch id="files" checked={files} onCheckedChange={setFiles} />
                        <Label htmlFor="files">{t('settings.backups.files')}</Label>
                    </div>
                    <div>
                        <Button
                            type="button"
                            disabled={working}
                            onClick={() => router.post('/admin/settings/backups', { files }, progress)}
                        >
                            <ArchiveIcon />
                            {t(working ? 'settings.backups.working' : 'settings.backups.create')}
                        </Button>
                    </div>
                    <p className="text-sm text-muted-foreground">
                        {disk ? t('settings.backups.disk', { disk }) : t('settings.backups.no_disk')}
                    </p>
                </CardContent>
            </Card>

            {backups.length === 0 ? (
                <p className="w-full max-w-3xl rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('settings.backups.empty')}
                </p>
            ) : (
                <Card className="w-full max-w-3xl py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('settings.backups.made')}</TableHead>
                                    <TableHead className="text-right">{t('assets.size')}</TableHead>
                                    <TableHead>
                                        <span className="sr-only">{t('settings.backups.actions')}</span>
                                    </TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {backups.map((backup) => (
                                    <TableRow key={backup.name}>
                                        <TableCell>
                                            <span className="font-medium">
                                                {backup.created_at
                                                    ? dates.format(new Date(backup.created_at))
                                                    : backup.name}
                                            </span>
                                            <p className="font-mono text-xs text-muted-foreground">{backup.name}</p>
                                        </TableCell>
                                        <TableCell className="text-right text-muted-foreground tabular-nums">
                                            {fileSize(backup.size, locale)}
                                        </TableCell>
                                        <TableCell className="w-px whitespace-nowrap">
                                            <div className="flex justify-end gap-2">
                                                <Button
                                                    variant="outline"
                                                    size="sm"
                                                    nativeButton={false}
                                                    render={<a href={address(backup)} download />}
                                                >
                                                    <DownloadIcon />
                                                    {t('settings.backups.download')}
                                                </Button>
                                                <Button
                                                    type="button"
                                                    variant="outline"
                                                    size="sm"
                                                    disabled={working}
                                                    onClick={() => setQuestion({ backup, action: 'restore' })}
                                                >
                                                    <RotateCcwIcon />
                                                    {t('settings.backups.restore')}
                                                </Button>
                                                <Button
                                                    type="button"
                                                    variant="ghost"
                                                    size="icon-sm"
                                                    disabled={working}
                                                    aria-label={t('settings.backups.delete')}
                                                    title={t('settings.backups.delete')}
                                                    onClick={() => setQuestion({ backup, action: 'delete' })}
                                                >
                                                    <Trash2Icon />
                                                </Button>
                                            </div>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <AlertDialog open={question !== null} onOpenChange={(open) => !open && setQuestion(null)}>
                {question && (
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>
                                {t(
                                    question.action === 'restore'
                                        ? 'settings.backups.restore.title'
                                        : 'settings.backups.delete.title',
                                )}
                            </AlertDialogTitle>
                            <AlertDialogDescription>
                                {t(
                                    question.action === 'restore'
                                        ? 'settings.backups.restore.description'
                                        : 'settings.backups.delete.description',
                                    { name: question.backup.name },
                                )}
                            </AlertDialogDescription>
                        </AlertDialogHeader>
                        <AlertDialogFooter>
                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                            <AlertDialogAction variant="destructive" onClick={confirm}>
                                {t(
                                    question.action === 'restore'
                                        ? 'settings.backups.restore'
                                        : 'settings.backups.delete',
                                )}
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                )}
            </AlertDialog>
        </SettingsPage>
    );
}
