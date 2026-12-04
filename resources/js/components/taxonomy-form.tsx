import { Link, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { toHandle } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts } from '@/types';

export interface TaxonomyValues {
    handle: string;
    title: Texts;
    /** Where the terms' pages live on the site, such as `/topics/{slug}`. */
    route: string | null;
}

interface Props {
    /** The taxonomy being edited. Without one, the form creates a taxonomy. */
    taxonomy?: TaxonomyValues;
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

/** The name, handle, and address of a taxonomy. */
export function TaxonomyForm({ taxonomy, submitLabel, actions }: Props) {
    const { t } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    // The handle follows the English name until it's typed by hand.
    const [handleEdited, setHandleEdited] = useState(false);
    const form = useForm<{ handle: string; title: Texts; route: string }>({
        handle: taxonomy?.handle ?? '',
        title: taxonomy?.title ?? { en: '', de: '' },
        route: taxonomy?.route ?? '',
    });
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();

        if (taxonomy) {
            form.put(`/admin/taxonomies/${taxonomy.handle}`);
        } else {
            form.post('/admin/taxonomies');
        }
    }

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-5">
            {locales.map((language) => (
                <FormField
                    key={language}
                    label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                    name={`title-${language}`}
                    required={language === 'en'}
                    autoFocus={language === 'en' && !taxonomy}
                    value={form.data.title[language]}
                    onChange={(event) =>
                        form.setData({
                            ...form.data,
                            title: { ...form.data.title, [language]: event.target.value },
                            handle:
                                language === 'en' && !taxonomy && !handleEdited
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
                    disabled={taxonomy !== undefined}
                    value={form.data.handle}
                    onChange={(event) => {
                        setHandleEdited(true);
                        form.setData('handle', event.target.value);
                    }}
                    error={errors.handle}
                />
                <p className="text-sm text-muted-foreground">{t('taxonomies.handle.description')}</p>
            </div>

            <div className="flex flex-col gap-2">
                <FormField
                    label={t('collections.route')}
                    name="route"
                    className="font-mono"
                    placeholder="/topics/{slug}"
                    value={form.data.route}
                    onChange={(event) => form.setData('route', event.target.value)}
                    error={errors.route}
                />
                <p className="text-sm text-muted-foreground">{t('taxonomies.route.description')}</p>
            </div>

            <div className="flex flex-wrap gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/taxonomies" />}>
                    {t(taxonomy ? 'taxonomies.back' : 'common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
