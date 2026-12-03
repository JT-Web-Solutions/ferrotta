import { Head, Link, useForm } from '@inertiajs/react';
import { SlidersHorizontalIcon } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { FieldGrid } from '@/components/entry-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { emptyValue } from '@/lib/field-types';
import { useAdministrator } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { FieldValue, GlobalSet } from '@/types';
import { cn } from 'cn';

interface Props {
    set: GlobalSet;
}

export default function Edit({ set }: Props) {
    const { t } = useTranslation();
    const administrator = useAdministrator();
    const blueprintUrl = `/admin/globals/${set.handle}/blueprint`;

    const form = useForm({
        data: Object.fromEntries(
            set.tabs
                .flatMap((tab) => tab.fields)
                .filter((field) => field.type !== 'section')
                .map((field) => [field.handle, set.data[field.handle] ?? emptyValue(field)]),
        ) as Record<string, FieldValue>,
    });

    // Field errors arrive under `data.{handle}`, which the form's own types don't describe.
    const errors = form.errors as Record<string, string | undefined>;
    const [activeTab, setActiveTab] = useState(0);
    const hasFields = set.tabs.some((tab) => tab.fields.length > 0);

    /** Whether any field on a tab, or anything inside one, has a validation message. */
    function tabHasErrors(tab: GlobalSet['tabs'][number]) {
        return tab.fields.some((field) =>
            Object.keys(errors).some(
                (path) => path === `data.${field.handle}` || path.startsWith(`data.${field.handle}.`),
            ),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put(`/admin/globals/${set.handle}`, { preserveScroll: true });
    }

    return (
        <AdminLayout title={t('globals.title')}>
            <Head title={set.title} />

            <div className="flex flex-wrap items-center gap-3">
                <h2 className="text-2xl font-semibold tracking-tight">{set.title}</h2>
                {administrator && (
                    <Button
                        variant="outline"
                        className="ml-auto"
                        nativeButton={false}
                        render={<Link href={blueprintUrl} />}
                    >
                        <SlidersHorizontalIcon />
                        {t('globals.edit_fields')}
                    </Button>
                )}
            </div>

            {/* No browser validation: the server checks every field, including those on tabs that aren't showing. */}
            <form onSubmit={submit} data-save noValidate className="flex flex-col gap-6">
                {/* The list of an entries field's matches reaches past the card's edge. */}
                <Card className="max-w-4xl overflow-visible">
                    <CardHeader>
                        <CardTitle>{t('globals.values')}</CardTitle>
                        <CardDescription>{t('globals.template_hint', { handle: set.handle })}</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        {set.tabs.length > 1 && (
                            <div className="flex flex-wrap gap-1 border-b" role="tablist">
                                {set.tabs.map((tab, index) => (
                                    <button
                                        key={tab.title}
                                        type="button"
                                        role="tab"
                                        aria-selected={index === activeTab}
                                        onClick={() => setActiveTab(index)}
                                        className={cn(
                                            '-mb-px flex items-center gap-2 border-b-2 border-transparent px-3 py-2.5 text-sm font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50',
                                            index === activeTab && 'border-primary text-foreground',
                                        )}
                                    >
                                        {tab.title}
                                        {tabHasErrors(tab) && <span className="size-2 rounded-full bg-destructive" />}
                                    </button>
                                ))}
                            </div>
                        )}

                        {set.tabs.map((tab, index) => (
                            // Every tab stays mounted so that what was typed on one survives a visit to another.
                            <div key={tab.title} role="tabpanel" hidden={index !== activeTab}>
                                <FieldGrid
                                    fields={tab.fields}
                                    path="data"
                                    values={form.data.data}
                                    errors={errors}
                                    onChange={(handle, value) =>
                                        form.setData('data', { ...form.data.data, [handle]: value })
                                    }
                                />
                            </div>
                        ))}

                        {!hasFields && <p className="text-sm text-muted-foreground">{t('globals.no_fields')}</p>}
                    </CardContent>
                </Card>

                <div className="flex flex-wrap items-center gap-3">
                    <Button type="submit" disabled={form.processing || !hasFields}>
                        {t('common.save')}
                        <ShortcutHint shortcut="s" />
                    </Button>
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/globals" />}>
                        {t('common.cancel')}
                    </Button>
                </div>
            </form>
        </AdminLayout>
    );
}
