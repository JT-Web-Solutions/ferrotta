import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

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
import { Button } from '@/components/ui/button';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    menu: Menu;
    /** The collections whose entries an item can lead to. */
    collections: Target[];
}

export default function Edit({ menu, collections }: Props) {
    const { t, locale } = useTranslation();
    const title = menu.title[locale] || menu.title.en;
    const administrator = useCan()('navigation.manage');

    return (
        <AdminLayout title={t('navigation.title')}>
            <Head title={title} />

            <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>

            <NavigationEditor
                // A saved menu comes back cleaned up, so the editor starts over from it.
                key={JSON.stringify(menu)}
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
