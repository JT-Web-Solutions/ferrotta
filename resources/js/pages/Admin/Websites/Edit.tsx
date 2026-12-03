import { router } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';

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
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { WebsiteForm, type WebsiteValues } from '@/components/website-form';
import { useTranslation } from '@/lib/i18n';

interface Props {
    website: WebsiteValues & { entries: number };
}

export default function Edit({ website }: Props) {
    const { t } = useTranslation();

    return (
        <SettingsPage title={website.name}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{website.name}</CardTitle>
                    <CardDescription className="font-mono">{website.handle}</CardDescription>
                </CardHeader>
                <CardContent>
                    <WebsiteForm
                        website={website}
                        submitLabel={t('common.save')}
                        actions={
                            !website.is_default && (
                                <AlertDialog>
                                    <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                        <Trash2Icon />
                                        {t('websites.delete')}
                                    </AlertDialogTrigger>
                                    <AlertDialogContent>
                                        <AlertDialogHeader>
                                            <AlertDialogTitle>{t('websites.delete.title')}</AlertDialogTitle>
                                            <AlertDialogDescription>
                                                {t('websites.delete.description', {
                                                    name: website.name,
                                                    count: website.entries,
                                                })}
                                            </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                            <AlertDialogAction
                                                variant="destructive"
                                                onClick={() =>
                                                    router.delete(`/admin/settings/websites/${website.handle}`)
                                                }
                                            >
                                                {t('websites.delete')}
                                            </AlertDialogAction>
                                        </AlertDialogFooter>
                                    </AlertDialogContent>
                                </AlertDialog>
                            )
                        }
                    />
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
