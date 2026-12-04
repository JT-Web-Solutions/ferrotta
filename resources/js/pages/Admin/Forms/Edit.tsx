import { Head, router, usePage } from '@inertiajs/react';
import { ExternalLinkIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { BlueprintEditor } from '@/components/blueprint-editor';
import { FormSettings } from '@/components/form-settings';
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
import type { FormBlueprint, FormSettings as Settings, SharedProps } from '@/types';

interface Props {
    form: FormBlueprint;
    /** Whether a CAPTCHA service is set up in `.env`. */
    captcha_ready: boolean;
}

export default function Edit({ form, captcha_ready }: Props) {
    // A saved form comes back cleaned up, so the editor starts over from it.
    return <Editor key={JSON.stringify(form)} form={form} captcha_ready={captcha_ready} />;
}

function Editor({ form, captcha_ready }: Props) {
    const { t, locale } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    const title = form.title[locale] || form.title.en;
    const { handle: _handle, title: _title, tabs, ...saved } = form;
    const [settings, setSettings] = useState<Settings>(saved);
    const emailFields = tabs
        .flatMap((tab) => tab.fields)
        .filter((field) => field.type === 'email')
        .map((field) => ({ handle: field.handle, label: field.label[locale] || field.label.en || field.handle }));

    return (
        <AdminLayout title={t('forms.title')}>
            <Head title={title} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{title}</h2>
                    <p className="text-sm text-muted-foreground">{t('forms.edit.description')}</p>
                </div>
                <Button
                    variant="outline"
                    nativeButton={false}
                    render={<a href={`/forms/${form.handle}`} target="_blank" rel="noreferrer" />}
                >
                    <ExternalLinkIcon />
                    {t('forms.view')}
                </Button>
            </div>

            <BlueprintEditor
                collection={form}
                collections={[]}
                kind="form"
                payload={settings}
                actions={
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                            <Trash2Icon />
                            {t('forms.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('forms.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('forms.delete.description', { title })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction
                                    variant="destructive"
                                    onClick={() => router.delete(`/admin/forms/${form.handle}`)}
                                >
                                    {t('forms.delete')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                }
            >
                {(errors) => (
                    <FormSettings
                        settings={settings}
                        emailFields={emailFields}
                        locales={locales}
                        captchaReady={captcha_ready}
                        errors={errors}
                        onChange={setSettings}
                    />
                )}
            </BlueprintEditor>
        </AdminLayout>
    );
}
