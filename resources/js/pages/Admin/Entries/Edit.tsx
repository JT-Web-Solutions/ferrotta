import { Head, router } from '@inertiajs/react';
import { ExternalLinkIcon, EyeIcon, Trash2Icon } from 'lucide-react';

import { EntryForm } from '@/components/entry-form';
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
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import { pageUrl } from '@/lib/site';
import type { Collection, Entry } from '@/types';

interface Props {
    collection: Collection;
    entry: Entry;
    /** The templates the entry's page can use, by name. */
    templates: string[];
}

export default function Edit({ collection, entry, templates }: Props) {
    const { t, locale } = useTranslation();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const url = pageUrl(collection, entry);
    const entryUrl = `/admin/collections/${collection.handle}/entries/${entry.id}`;

    return (
        <AdminLayout title={collection.title}>
            <Head title={entry.title} />

            <EntryForm
                // A saved entry comes back with its cleaned values, so the form starts over from them.
                key={entry.updated_at}
                collection={collection}
                entry={entry}
                templates={templates}
                heading={
                    <>
                        <h2 className="text-2xl font-semibold tracking-tight">{entry.title}</h2>
                        {entry.published ? (
                            <Badge>{t('entries.published')}</Badge>
                        ) : entry.publish_at ? (
                            <Badge variant="outline">
                                {t('entries.scheduled_for', { date: dates.format(new Date(entry.publish_at)) })}
                            </Badge>
                        ) : (
                            <Badge variant="secondary">{t('entries.draft')}</Badge>
                        )}
                    </>
                }
                links={
                    <>
                        {url ? (
                            <Button
                                variant="outline"
                                nativeButton={false}
                                render={<a href={url} target="_blank" rel="noreferrer" />}
                            >
                                <ExternalLinkIcon />
                                {t('entries.view')}
                            </Button>
                        ) : (
                            collection.route && (
                                <Button
                                    variant="outline"
                                    nativeButton={false}
                                    render={<a href={`${entryUrl}/preview`} target="_blank" rel="noreferrer" />}
                                >
                                    <EyeIcon />
                                    {t('entries.preview')}
                                </Button>
                            )
                        )}
                    </>
                }
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('entries.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('entries.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('entries.delete.description', { title: entry.title })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction variant="destructive" onClick={() => router.delete(entryUrl)}>
                                    {t('entries.delete.confirm')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            />
        </AdminLayout>
    );
}
