import { Head, router, usePage } from '@inertiajs/react';
import { Trash2Icon, Undo2Icon } from 'lucide-react';

import { type Menu, NavigationEditor, type Target } from '@/components/navigation-editor';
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
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { useWebsite } from '@/lib/site';
import type { SharedProps } from '@/types';

interface Props {
    menu: Menu;
    /** The collections whose entries an item can lead to. */
    collections: Target[];
    /**
     * On another website than the default one: whether it has a menu of its own. Without one it
     * shows the default website's until this one is saved. Nothing on the default website.
     */
    own: boolean | null;
}

export default function Edit({ menu, collections, own }: Props) {
    const { t, locale } = useTranslation();
    const title = menu.title[locale] || menu.title.en;
    const can = useCan();
    const administrator = can('navigation.manage');
    const website = useWebsite();
    const { websites } = usePage<SharedProps>().props;

    return (
        <AdminLayout title={t('navigation.title')} viewOnly={!can('navigation.edit')}>
            <Head title={title} />

            <h2 className="flex flex-wrap items-center gap-3 text-2xl font-semibold tracking-tight">
                {title}
                {websites.length > 1 && <Badge variant="outline">{website.name}</Badge>}
            </h2>

            {own !== null && (
                <div className="flex flex-wrap items-center gap-x-4 gap-y-2 rounded-lg border border-dashed px-4 py-3 text-sm text-muted-foreground">
                    <p className="max-w-3xl">
                        {t(own ? 'navigation.own.yes' : 'navigation.own.no', { website: website.name })}
                    </p>
                    {own && (
                        <Button
                            type="button"
                            variant="outline"
                            size="sm"
                            className="ml-auto"
                            onClick={() =>
                                router.delete(`/admin/navigation/${menu.handle}/own`, { preserveScroll: true })
                            }
                        >
                            <Undo2Icon />
                            {t('navigation.own.remove')}
                        </Button>
                    )}
                </div>
            )}

            <NavigationEditor
                // A saved menu comes back cleaned up, so the editor starts over from it.
                key={JSON.stringify([menu, own])}
                menu={menu}
                collections={collections}
                actions={
                    administrator && (
                        <AlertDialog>
                            <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                <Trash2Icon />
                                {t('navigation.delete')}
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>{t('navigation.delete.title')}</AlertDialogTitle>
                                    <AlertDialogDescription>
                                        {t('navigation.delete.description', { title })}
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                    <AlertDialogAction
                                        variant="destructive"
                                        onClick={() => router.delete(`/admin/navigation/${menu.handle}`)}
                                    >
                                        {t('navigation.delete')}
                                    </AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                    )
                }
            />
        </AdminLayout>
    );
}
