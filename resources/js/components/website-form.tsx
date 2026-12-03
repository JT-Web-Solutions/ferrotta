import { Link, useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { toHandle } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';

export interface WebsiteValues {
    handle: string;
    name: string;
    lang: string;
    url: string;
    is_default: boolean;
}

interface Props {
    /** The website being edited. Without one, the form creates a website. */
    website?: WebsiteValues;
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

export function WebsiteForm({ website, submitLabel, actions }: Props) {
    const { t } = useTranslation();
    const form = useForm({
        handle: website?.handle ?? '',
        name: website?.name ?? '',
        lang: website?.lang ?? '',
        url: website?.url ?? '',
    });
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();

        if (website) {
            form.put(`/admin/settings/websites/${website.handle}`);
        } else {
            form.post('/admin/settings/websites');
        }
    }

    /** Until the handle was typed by hand, it follows the name. */
    function rename(name: string) {
        const follows = !website && form.data.handle === toHandle(form.data.name);

        form.setData({ ...form.data, name, handle: follows ? toHandle(name) : form.data.handle });
    }

    return (
        <form onSubmit={submit} data-save noValidate className="flex flex-col gap-5">
            <div className="flex flex-col gap-2">
                <FormField
                    label={t('websites.name')}
                    name="name"
                    required
                    value={form.data.name}
                    onChange={(event) => rename(event.target.value)}
                    error={errors.name}
                />
                <p className="text-sm text-muted-foreground">{t('websites.name.description')}</p>
            </div>

            {!website && (
                <div className="flex flex-col gap-2">
                    <FormField
                        label={t('collections.handle')}
                        name="handle"
                        required
                        className="font-mono"
                        value={form.data.handle}
                        onChange={(event) => form.setData('handle', event.target.value)}
                        error={errors.handle}
                    />
                    <p className="text-sm text-muted-foreground">{t('websites.handle.description')}</p>
                </div>
            )}

            <div className="flex flex-col gap-2">
                <FormField
                    label={t('websites.lang')}
                    name="lang"
                    required
                    className="font-mono"
                    placeholder="en"
                    value={form.data.lang}
                    onChange={(event) => form.setData('lang', event.target.value)}
                    error={errors.lang}
                />
                <p className="text-sm text-muted-foreground">{t('websites.lang.description')}</p>
            </div>

            {website?.is_default ? (
                <p className="text-sm text-muted-foreground">{t('websites.default.description')}</p>
            ) : (
                <div className="flex flex-col gap-2">
                    <FormField
                        label={t('websites.url')}
                        name="url"
                        required
                        className="font-mono"
                        placeholder="/en"
                        value={form.data.url}
                        onChange={(event) => form.setData('url', event.target.value)}
                        error={errors.url}
                    />
                    <p className="text-sm text-muted-foreground">{t('websites.url.description')}</p>
                </div>
            )}

            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/settings/websites" />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
