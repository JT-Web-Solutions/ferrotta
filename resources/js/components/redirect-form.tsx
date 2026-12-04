import { Link, useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { useTranslation } from '@/lib/i18n';
import type { SiteRedirect } from '@/types';

interface Props {
    /** The redirect being edited. Without one, the form creates a redirect. */
    redirect?: SiteRedirect;
    /** The address a new redirect starts out with. */
    source?: string;
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

/** Sets where an address of the website sends its visitors. */
export function RedirectForm({ redirect, source, submitLabel, actions }: Props) {
    const { t, message } = useTranslation();
    const form = useForm({
        source: redirect?.source ?? source ?? '',
        target: redirect?.target ?? '',
        status: redirect?.status ?? 301,
    });
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();

        if (redirect) {
            form.put(`/admin/redirects/${redirect.id}`, { preserveScroll: true });
        } else {
            form.post('/admin/redirects');
        }
    }

    return (
        <form onSubmit={submit} data-save className="flex max-w-2xl flex-col gap-6">
            <Card>
                <CardContent className="flex flex-col gap-5">
                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('redirects.source')}
                            name="source"
                            className="font-mono"
                            placeholder={t('redirects.source.placeholder')}
                            required
                            autoFocus={!redirect}
                            value={form.data.source}
                            onChange={(event) => form.setData('source', event.target.value)}
                            error={errors.source}
                        />
                        <p className="text-sm text-muted-foreground">{t('redirects.source.description')}</p>
                    </div>

                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('redirects.target')}
                            name="target"
                            className="font-mono"
                            placeholder={t('redirects.target.placeholder')}
                            required
                            value={form.data.target}
                            onChange={(event) => form.setData('target', event.target.value)}
                            error={errors.target}
                        />
                        <p className="text-sm text-muted-foreground">{t('redirects.target.description')}</p>
                    </div>

                    <div className="flex flex-col gap-2">
                        <Label htmlFor="status">{t('redirects.status')}</Label>
                        <NativeSelect
                            id="status"
                            className="w-full sm:w-80"
                            aria-invalid={errors.status !== undefined}
                            value={form.data.status}
                            onChange={(event) => form.setData('status', Number(event.target.value) as 301 | 302)}
                        >
                            <NativeSelectOption value={301}>{t('redirects.status.301')}</NativeSelectOption>
                            <NativeSelectOption value={302}>{t('redirects.status.302')}</NativeSelectOption>
                        </NativeSelect>
                        {errors.status && <p className="text-sm text-destructive">{message(errors.status)}</p>}
                        <p className="text-sm text-muted-foreground">{t('redirects.status.description')}</p>
                    </div>
                </CardContent>
            </Card>

            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="ghost" nativeButton={false} render={<Link href="/admin/redirects" />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
