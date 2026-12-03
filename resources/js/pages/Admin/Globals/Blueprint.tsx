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
import type { Blueprint as BlueprintOf } from '@/types';

interface Props {
    set: BlueprintOf;
    /** The collections an `entries` field can link to. */
    collections: { handle: string; title: string }[];
}

export default function Blueprint({ set, collections }: Props) {
    const { t, locale } = useTranslation();
    const title = set.title[locale] || set.title.en;

    return (
        <AdminLayout title={t('globals.title')}>
            <Head title={title} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
                <p className="text-sm text-muted-foreground">{t('globals.blueprint.description')}</p>
            </div>

            <BlueprintEditor
                // A saved set comes back cleaned up, so the editor starts over from it.
                key={JSON.stringify(set)}
                collection={set}
                collections={collections}
                kind="globals"
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('globals.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('globals.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('globals.delete.description', { title })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={() => router.delete(`/admin/globals/${set.handle}`)}
                                >
                                    {t('globals.delete')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            />
        </AdminLayout>
    );
}
