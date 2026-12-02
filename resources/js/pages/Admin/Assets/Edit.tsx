import { Form, Head, Link, router } from '@inertiajs/react';
import { CheckIcon, CopyIcon, ExternalLinkIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { AssetThumbnail } from '@/components/asset-thumbnail';
import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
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
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { fileSize } from '@/lib/assets';
import { useTranslation } from '@/lib/i18n';
import type { Asset } from '@/types';

interface Usage {
    id: number;
    title: string;
    collection: string;
    collection_title: string;
}

interface Props {
    asset: Asset;
    /** The entries that show the asset. */
    entries: Usage[];
}

export default function Edit({ asset, entries }: Props) {
    const { t, locale } = useTranslation();
    const [copied, setCopied] = useState(false);
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });

    async function copy() {
        await navigator.clipboard.writeText(asset.url);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    return (
        <AdminLayout title={t('nav.assets')}>
            <Head title={asset.name} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <h2 className="min-w-0 truncate text-2xl font-semibold tracking-tight">{asset.name}</h2>
                <Button
                    variant="outline"
                    nativeButton={false}
                    render={<a href={asset.url} target="_blank" rel="noreferrer" />}
                >
                    <ExternalLinkIcon />
                    {t('assets.open')}
                </Button>
            </div>

            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <div className="flex flex-col gap-6">
                    <AssetThumbnail asset={asset} className="max-h-[28rem] min-h-48 rounded-lg border" />

                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.usage')}</CardTitle>
                            <CardDescription>
                                {t(entries.length > 0 ? 'assets.usage.description' : 'assets.usage.empty')}
                            </CardDescription>
                        </CardHeader>
                        {entries.length > 0 && (
                            <CardContent>
                                <ul className="flex flex-col divide-y">
                                    {entries.map((entry) => (
                                        <li key={entry.id} className="flex items-center gap-3 py-2">
                                            <Link
                                                href={`/admin/collections/${entry.collection}/entries/${entry.id}/edit`}
                                                className="min-w-0 truncate font-medium underline-offset-4 hover:underline"
                                            >
                                                {entry.title}
                                            </Link>
                                            <span className="ml-auto text-sm text-muted-foreground">
                                                {entry.collection_title}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            </CardContent>
                        )}
                    </Card>
                </div>

                <div className="flex flex-col gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.details')}</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <Form
                                action={`/admin/assets/${asset.id}`}
                                method="put"
                                data-save
                                options={{ preserveScroll: true }}
                                className="flex flex-col gap-4"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <div className="flex flex-col gap-2">
                                            <FormField
                                                label={t('assets.name')}
                                                name="name"
                                                defaultValue={asset.name}
                                                required
                                                error={errors.name}
                                            />
                                            <p className="text-sm text-muted-foreground">
                                                {t('assets.name.description')}
                                            </p>
                                        </div>
                                        {asset.image && (
                                            <div className="flex flex-col gap-2">
                                                <FormField
                                                    label={t('assets.alt')}
                                                    name="alt"
                                                    defaultValue={asset.alt}
                                                    error={errors.alt}
                                                />
                                                <p className="text-sm text-muted-foreground">
                                                    {t('assets.alt.description')}
                                                </p>
                                            </div>
                                        )}
                                        <div className="flex flex-wrap items-center gap-3">
                                            <Button type="submit" disabled={processing}>
                                                {t('common.save')}
                                                <ShortcutHint shortcut="s" />
                                            </Button>
                                            <Button
                                                variant="outline"
                                                nativeButton={false}
                                                render={<Link href="/admin/assets" />}
                                            >
                                                {t('assets.back')}
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.file')}</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2 text-sm">
                                <dt className="text-muted-foreground">{t('assets.type')}</dt>
                                <dd className="font-mono">{asset.mime}</dd>
                                <dt className="text-muted-foreground">{t('assets.size')}</dt>
                                <dd>{fileSize(asset.size, locale)}</dd>
                                <dt className="text-muted-foreground">{t('assets.uploaded_at')}</dt>
                                <dd>{dates.format(new Date(asset.created_at))}</dd>
                                <dt className="text-muted-foreground">{t('assets.url')}</dt>
                                <dd className="truncate font-mono" title={asset.url}>
                                    {asset.url}
                                </dd>
                            </dl>
                            <div className="flex flex-wrap items-center gap-3">
                                <Button type="button" variant="outline" onClick={() => void copy()}>
                                    {copied ? <CheckIcon /> : <CopyIcon />}
                                    {t(copied ? 'assets.url.copied' : 'assets.url.copy')}
                                </Button>
                                <AlertDialog>
                                    <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                        <Trash2Icon />
                                        {t('assets.delete')}
                                    </AlertDialogTrigger>
                                    <AlertDialogContent>
                                        <AlertDialogHeader>
                                            <AlertDialogTitle>{t('assets.delete.title')}</AlertDialogTitle>
                                            <AlertDialogDescription>
                                                {t(
                                                    entries.length > 0
                                                        ? 'assets.delete.used'
                                                        : 'assets.delete.description',
                                                    { name: asset.name, count: entries.length },
                                                )}
                                            </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                            <AlertDialogAction
                                                variant="destructive"
                                                onClick={() => router.delete(`/admin/assets/${asset.id}`)}
                                            >
                                                {t('assets.delete')}
                                            </AlertDialogAction>
                                        </AlertDialogFooter>
                                    </AlertDialogContent>
                                </AlertDialog>
                            </div>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </AdminLayout>
    );
}
