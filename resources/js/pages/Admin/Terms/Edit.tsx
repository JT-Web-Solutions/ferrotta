import { Head, Link, router, useForm } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';
import type { FormEvent } from 'react';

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
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { Taxonomy, Term } from '@/types';

interface Props {
    taxonomy: Taxonomy;
    term: Term;
    /** The websites that may call the term differently: every one but the default website. */
    websites: { handle: string; name: string }[];
}

export default function Edit({ taxonomy, term, websites }: Props) {
    const { t } = useTranslation();
    const can = useCan();
    const termsUrl = `/admin/taxonomies/${taxonomy.handle}/terms`;
    const form = useForm<{ title: string; slug: string; titles: Record<string, string> }>({
        title: term.title,
        slug: term.slug,
        titles: Object.fromEntries(websites.map((website) => [website.handle, term.titles[website.handle] ?? ''])),
    });
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`${termsUrl}/${term.id}`, { preserveScroll: true });
    }

    return (
        <AdminLayout title={t('taxonomies.title')} viewOnly={!can('taxonomies.edit')}>
            <Head title={term.title} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{term.title}</h2>
                <p className="text-sm text-muted-foreground">
                    {t('terms.edit.description', { taxonomy: taxonomy.title })}
                </p>
            </div>

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('terms.edit')}</CardTitle>
                    <CardDescription>{t('terms.slug.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} data-save className="flex flex-col gap-5">
                        <FormField
                            label={t('collections.name')}
                            name="title"
                            required
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            error={errors.title}
                        />
                        <FormField
                            label={t('entries.slug')}
                            name="slug"
                            className="font-mono"
                            required
                            value={form.data.slug}
                            onChange={(event) => form.setData('slug', event.target.value)}
                            error={errors.slug}
                        />

                        {websites.length > 0 && (
                            <div className="flex flex-col gap-4 border-t pt-5">
                                <p className="text-sm text-muted-foreground">{t('terms.titles.description')}</p>
                                {websites.map((website) => (
                                    <FormField
                                        key={website.handle}
                                        label={t('terms.titles.on', { website: website.name })}
                                        name={`titles-${website.handle}`}
                                        placeholder={form.data.title}
                                        value={form.data.titles[website.handle] ?? ''}
                                        onChange={(event) =>
                                            form.setData('titles', {
                                                ...form.data.titles,
                                                [website.handle]: event.target.value,
                                            })
                                        }
                                        error={errors[`titles.${website.handle}`]}
                                    />
                                ))}
                            </div>
                        )}

                        <div className="flex flex-wrap gap-3">
                            <Button type="submit" disabled={form.processing}>
                                {t('common.save')}
                                <ShortcutHint shortcut="s" />
                            </Button>
                            <Button variant="outline" nativeButton={false} render={<Link href={termsUrl} />}>
                                {t('terms.back')}
                            </Button>
                            <div className="ml-auto">
                                <AlertDialog>
                                    <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                        <Trash2Icon />
                                        {t('terms.delete')}
                                    </AlertDialogTrigger>
                                    <AlertDialogContent>
                                        <AlertDialogHeader>
                                            <AlertDialogTitle>{t('terms.delete.title')}</AlertDialogTitle>
                                            <AlertDialogDescription>
                                                {t('terms.delete.description', { title: term.title })}
                                            </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                            <AlertDialogAction
                                                variant="destructive"
                                                onClick={() => router.delete(`${termsUrl}/${term.id}`)}
                                            >
                                                {t('terms.delete')}
                                            </AlertDialogAction>
                                        </AlertDialogFooter>
                                    </AlertDialogContent>
                                </AlertDialog>
                            </div>
                        </div>
                    </form>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
