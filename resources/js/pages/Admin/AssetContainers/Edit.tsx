import { Head, router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

import { AssetContainerForm } from '@/components/asset-container-form';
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
import { useTranslation } from '@/lib/i18n';
import type { Texts } from '@/types';

interface Props {
    container: {
        handle: string;
        title: Texts;
        disk: string;
        private: boolean;
        path: string;
        /** How many assets the container holds. */
        assets: number;
        /** Whether this is the container that always exists. */
        main: boolean;
    };
    disks: string[];
}

export default function Edit({ container, disks }: Props) {
    const { t, locale } = useTranslation();
    const name = container.title[locale] || container.title.en || container.handle;

    return (
        <AdminLayout title={t('nav.assets')}>
            <Head title={name} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{name}</CardTitle>
                    <CardDescription>
                        {t('assets.containers.edit.description', { handle: container.handle })}
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <AssetContainerForm container={container} disks={disks} />
                </CardContent>
            </Card>

            {!container.main && (
                <Card className="w-full max-w-xl">
                    <CardHeader>
                        <CardTitle>{t('assets.containers.delete')}</CardTitle>
                        <CardDescription>
                            {t(
                                container.assets > 0
                                    ? 'assets.containers.not_empty'
                                    : 'assets.containers.delete.description',
                            )}
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <AlertDialog>
                            <AlertDialogTrigger
                                render={<Button type="button" variant="outline" disabled={container.assets > 0} />}
                            >
                                <Trash2Icon />
                                {t('assets.containers.delete')}
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>{t('assets.containers.delete.title')}</AlertDialogTitle>
                                    <AlertDialogDescription>
                                        {t('assets.containers.delete.confirm', { name })}
                                    </AlertDialogDescription>
                                </AlertDialogHeader>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                    <AlertDialogAction
                                        variant="destructive"
                                        onClick={() => router.delete(`/admin/asset-containers/${container.handle}`)}
                                    >
                                        {t('assets.containers.delete')}
                                    </AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                    </CardContent>
                </Card>
            )}
        </AdminLayout>
    );
}
