import { Head, Link, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { toHandle } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts } from '@/types';

export default function Create() {
    const { t } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    // The handle follows the English name until it's typed by hand.
    const [handleEdited, setHandleEdited] = useState(false);
    const form = useForm<{ handle: string; title: Texts }>({ handle: '', title: { en: '', de: '' } });
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/navigation');
    }

    return (
        <AdminLayout title={t('navigation.title')}>
            <Head title={t('navigation.create')} />

            <Card className="w-full max-w-xl">
                <CardHeader>
                    <CardTitle>{t('navigation.create')}</CardTitle>
                    <CardDescription>{t('navigation.create.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} data-save className="flex flex-col gap-5">
                        {locales.map((language) => (
                            <FormField
                                key={language}
                                label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                                name={`title-${language}`}
                                required={language === 'en'}
                                autoFocus={language === 'en'}
                                value={form.data.title[language]}
                                onChange={(event) =>
                                    form.setData({
                                        title: { ...form.data.title, [language]: event.target.value },
                                        handle:
                                            language === 'en' && !handleEdited
                                                ? toHandle(event.target.value)
                                                : form.data.handle,
                                    })
                                }
                                error={errors[`title.${language}`]}
                            />
                        ))}

                        <div className="flex flex-col gap-2">
                            <FormField
                                label={t('collections.handle')}
                                name="handle"
                                className="font-mono"
                                required
                                value={form.data.handle}
                                onChange={(event) => {
                                    setHandleEdited(true);
                                    form.setData('handle', event.target.value);
                                }}
                                error={errors.handle}
                            />
                            <p className="text-sm text-muted-foreground">{t('navigation.handle.description')}</p>
                        </div>

                        <div className="flex gap-3">
                            <Button type="submit" disabled={form.processing}>
                                {t('navigation.create.submit')}
                                <ShortcutHint shortcut="s" />
                            </Button>
                            <Button variant="outline" nativeButton={false} render={<Link href="/admin/navigation" />}>
                                {t('common.cancel')}
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
