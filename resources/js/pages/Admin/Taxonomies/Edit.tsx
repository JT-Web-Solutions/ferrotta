import { Head, Link, router } from '@inertiajs/react';
import { TagsIcon, Trash2Icon } from 'lucide-react';

import { TaxonomyForm, type TaxonomyValues } from '@/components/taxonomy-form';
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
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';

interface Props {
    taxonomy: TaxonomyValues;
    /** How many terms the taxonomy holds, which deleting it would remove. */
    terms: number;
}

export default function Edit({ taxonomy, terms }: Props) {
    const { t, locale } = useTranslation();
    const title = taxonomy.title[locale] || taxonomy.title.en;
    const editor = useCan()('taxonomies.edit');

    return (
        <AdminLayout title={t('taxonomies.title')}>
            <Head title={title} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
                    <p className="text-sm text-muted-foreground">{t('taxonomies.settings')}</p>
                </div>
                {editor && (
                    <Button
                        variant="outline"
                        nativeButton={false}
                        render={<Link href={`/admin/taxonomies/${taxonomy.handle}/terms`} />}
                    >
                        <TagsIcon />
                        {t('taxonomies.show_terms')}
                    </Button>
                )}
            </div>

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('taxonomies.settings')}</CardTitle>
                    <CardDescription>{t('taxonomies.settings.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <TaxonomyForm
                        // A saved taxonomy comes back cleaned up, so the form starts over from it.
                        key={JSON.stringify(taxonomy)}
                        taxonomy={taxonomy}
                        submitLabel={t('common.save')}
                        actions={
                            <AlertDialog>
                                <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                    <Trash2Icon />
                                    {t('taxonomies.delete')}
                                </AlertDialogTrigger>
                                <AlertDialogContent>
                                    <AlertDialogHeader>
                                        <AlertDialogTitle>{t('taxonomies.delete.title')}</AlertDialogTitle>
                                        <AlertDialogDescription>
                                            {t('taxonomies.delete.description', { title, count: terms })}
                                        </AlertDialogDescription>
                                    </AlertDialogHeader>
                                    <AlertDialogFooter>
                                        <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                        <AlertDialogAction
                                            variant="destructive"
                                            onClick={() => router.delete(`/admin/taxonomies/${taxonomy.handle}`)}
                                        >
                                            {t('taxonomies.delete')}
                                        </AlertDialogAction>
                                    </AlertDialogFooter>
                                </AlertDialogContent>
                            </AlertDialog>
                        }
                    />
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
