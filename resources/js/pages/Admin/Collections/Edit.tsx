import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

import { BlueprintEditor } from '@/components/blueprint-editor';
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
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { Blueprint } from '@/types';

interface Props {
    collection: Blueprint;
    /** How many entries the collection holds, which deleting it would remove. */
    entries: number;
    /** The collections an `entries` field can link to. */
    collections: { handle: string; title: string }[];
}

export default function Edit({ collection, entries, collections }: Props) {
    const { t, locale } = useTranslation();
    const title = collection.title[locale] || collection.title.en;

    return (
        <AdminLayout title={t('collections.title')}>
            <Head title={title} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
                <p className="text-sm text-muted-foreground">{t('collections.edit')}</p>
            </div>

            <BlueprintEditor
                // A saved collection comes back cleaned up, so the editor starts over from it.
                key={JSON.stringify(collection)}
                collection={collection}
                collections={collections}
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('collections.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('collections.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('collections.delete.description', { title, count: entries })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={() => router.delete(`/admin/collections/${collection.handle}`)}
                                >
                                    {t('collections.delete')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            />
        </AdminLayout>
    );
}
