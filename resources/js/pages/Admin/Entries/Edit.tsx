import { Head, Link, router } from '@inertiajs/react';
import { CheckIcon, ExternalLinkIcon, EyeIcon, PlusIcon, Share2Icon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { EntryForm } from '@/components/entry-form';
import { EntryVersions } from '@/components/entry-versions';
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
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { pageUrl, useWebsite } from '@/lib/site';
import type { Collection, Entry, EntryVersions as Versions, FieldValue, SearchResult } from '@/types';

interface Props {
    collection: Collection;
    entry: Entry;
    /** The templates the entry's page can use, by name. */
    templates: string[];
    /** The entry of the default website this one was made from, whose values it takes over. */
    origin: { id: number; title: string; data: Record<string, FieldValue> } | null;
    /** Where the same entry stands on each website. Empty for an entry that exists on one website only. */
    counterparts: { website: string; name: string; entry: number | null; origin: number }[];
    /** The entry's versions, in a collection that keeps them. */
    versions: Versions | null;
    /** Whether previews open on a site that's built elsewhere, which shows entries of every collection. */
    previews_elsewhere: boolean;
    /** A link that shows the entry as it is saved to anyone, and the days it works for. */
    shared_preview: { url: string; days: number } | null;
    /** What search engines show of a page that says nothing about itself. */
    search_result: SearchResult;
}

export default function Edit({
    collection,
    entry,
    templates,
    origin,
    counterparts,
    versions,
    previews_elsewhere: previewsElsewhere,
    shared_preview: sharedPreview,
    search_result: searchResult,
}: Props) {
    const [shared, setShared] = useState(false);
    const { t, locale } = useTranslation();
    const viewOnly = !useCan()(`entries:${collection.handle}`);
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const website = useWebsite();
    const url = pageUrl(collection, { ...entry, slug: versions?.live_slug ?? entry.slug }, website.url);
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;
    const entryUrl = `/admin/collections/${collection.handle}/entries/${entry.id}`;

    async function sharePreview() {
        if (!sharedPreview) {
            return;
        }

        await navigator.clipboard.writeText(sharedPreview.url);
        setShared(true);
        setTimeout(() => setShared(false), 2500);
    }

    return (
        <AdminLayout title={collection.title} viewOnly={viewOnly}>
            <Head title={entry.title} />

            <EntryForm
                // A saved entry comes back with its cleaned values, so the form starts over from them.
                key={entry.updated_at}
                collection={collection}
                entry={entry}
                templates={templates}
                searchResult={searchResult}
                origin={origin ?? undefined}
                versions={versions}
                // The live preview draws the site's own templates, which a site built elsewhere doesn't use.
                previewUrl={collection.route && !previewsElsewhere ? `${entryUrl}/preview` : undefined}
                aside={
                    <>
                        {versions && (
                            <EntryVersions
                                entryUrl={entryUrl}
                                entry={entry}
                                versions={versions}
                                fields={[...collection.tabs.flatMap((tab) => tab.fields), ...collection.seo]}
                            />
                        )}
                        {counterparts.length > 1 && (
                            <Card>
                                <CardHeader>
                                    <CardTitle>{t('websites.title')}</CardTitle>
                                    <CardDescription>
                                        {t(origin ? 'entries.websites.inherits' : 'entries.websites.description')}
                                    </CardDescription>
                                </CardHeader>
                                <CardContent className="flex flex-col gap-2">
                                    {counterparts.map((counterpart) => (
                                        <div key={counterpart.website} className="flex min-h-10 items-center gap-3">
                                            <span className="truncate text-sm font-medium">{counterpart.name}</span>
                                            <span className="ml-auto">
                                                {counterpart.entry === entry.id ? (
                                                    <Badge variant="secondary">{t('entries.websites.current')}</Badge>
                                                ) : counterpart.entry !== null ? (
                                                    <Button
                                                        variant="outline"
                                                        size="sm"
                                                        nativeButton={false}
                                                        render={
                                                            <Link href={`${entriesUrl}/${counterpart.entry}/edit`} />
                                                        }
                                                    >
                                                        {t('entries.websites.open')}
                                                    </Button>
                                                ) : (
                                                    <Button
                                                        type="button"
                                                        variant="outline"
                                                        size="sm"
                                                        onClick={() =>
                                                            router.post(
                                                                `${entriesUrl}/${counterpart.origin}/localizations`,
                                                                { website: counterpart.website },
                                                            )
                                                        }
                                                    >
                                                        <PlusIcon />
                                                        {t('entries.websites.create')}
                                                    </Button>
                                                )}
                                            </span>
                                        </div>
                                    ))}
                                </CardContent>
                            </Card>
                        )}
                    </>
                }
                heading={
                    <>
                        <h2 className="text-2xl font-semibold tracking-tight">{entry.title}</h2>
                        {entry.published ? (
                            <Badge variant="success">{t('entries.published')}</Badge>
                        ) : entry.publish_at ? (
                            <Badge variant="outline">
                                {t('entries.scheduled_for', { date: dates.format(new Date(entry.publish_at)) })}
                            </Badge>
                        ) : (
                            <Badge variant="warning">{t('entries.draft')}</Badge>
                        )}
                        {versions?.review ? (
                            <Badge variant="outline">{t('entries.in_review')}</Badge>
                        ) : (
                            versions?.changed && <Badge variant="outline">{t('entries.changed')}</Badge>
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
                        ) : null}
                        {/* Changes that aren't live are only seen in the preview. */}
                        {(previewsElsewhere || (collection.route && (!url || versions?.changed))) && (
                            <Button
                                variant="outline"
                                nativeButton={false}
                                render={<a href={`${entryUrl}/preview`} target="_blank" rel="noreferrer" />}
                            >
                                <EyeIcon />
                                {t('entries.preview')}
                            </Button>
                        )}
                        {sharedPreview && (
                            <Button
                                type="button"
                                variant="outline"
                                title={t('entries.preview.share.description', { days: sharedPreview.days })}
                                onClick={() => void sharePreview()}
                            >
                                {shared ? <CheckIcon /> : <Share2Icon />}
                                {t(shared ? 'entries.preview.share.copied' : 'entries.preview.share', {
                                    days: sharedPreview.days,
                                })}
                            </Button>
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
