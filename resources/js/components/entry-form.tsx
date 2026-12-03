import { Link, useForm } from '@inertiajs/react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { FieldGrid } from '@/components/entry-field';
import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { emptyValue } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import { hasHome, homeSlug, isHome } from '@/lib/site';
import type { Collection, Entry, FieldValue } from '@/types';
import { cn } from 'cn';

interface Props {
    collection: Collection;
    /** The entry being edited, or nothing while creating one. */
    entry?: Entry;
    /** The templates the entry's page can use, by name. */
    templates: string[];
    /** What stands above the form: the page's heading, next to which the form repeats its buttons. */
    heading: ReactNode;
    /** Links shown before the buttons above the form, such as the one to the entry's page. */
    links?: ReactNode;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
    /** The entry this one was made from. Fields without a value of their own show and keep its values. */
    origin?: { data: Record<string, FieldValue> };
    /** What stands below the settings, such as where the entry is on other websites. */
    aside?: ReactNode;
}

/** A moment in time as a `datetime-local` input expects it: local time, to the minute. */
function toLocalInput(timestamp: string | null) {
    if (timestamp === null) {
        return '';
    }

    const date = new Date(timestamp);
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

export function EntryForm({ collection, entry, templates, heading, links, actions, origin, aside }: Props) {
    const { t, message } = useTranslation();
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;

    const form = useForm({
        title: entry?.title ?? '',
        slug: entry?.slug ?? '',
        // A scheduled entry isn't live yet, but the form shows what was asked for: published, on a date.
        published: entry ? entry.published || entry.publish_at !== null : false,
        publish_at: toLocalInput(entry?.publish_at ?? null),
        template: entry?.template ?? '',
        data: Object.fromEntries(
            collection.tabs
                .flatMap((tab) => tab.fields)
                .filter((field) => field.type !== 'section')
                .map((field) => [
                    field.handle,
                    entry?.data[field.handle] ?? origin?.data[field.handle] ?? emptyValue(field),
                ]),
        ) as Record<string, FieldValue>,
    });

    /** The fields that have a value of their own, in an entry that takes the others over. */
    const [own, setOwn] = useState(() => Object.keys(entry?.data ?? {}));

    function inherit(handle: string, wanted: boolean) {
        const field = collection.tabs.flatMap((tab) => tab.fields).find((field) => field.handle === handle);

        setOwn(wanted ? [...own, handle] : own.filter((other) => other !== handle));

        // A field that goes back to taking its value over shows that value again.
        if (!wanted && field) {
            form.setData('data', { ...form.data.data, [handle]: origin?.data[handle] ?? emptyValue(field) });
        }
    }

    const home = isHome(collection, form.data);
    /** The slug the entry had before it became the home page, to go back to. */
    const [ownSlug, setOwnSlug] = useState(entry && !isHome(collection, entry) ? entry.slug : '');

    // The home page is the entry with the slug `home`, so the switch sets and frees that slug.
    function makeHome(wanted: boolean) {
        if (wanted) {
            setOwnSlug(form.data.slug);
        }

        form.setData('slug', wanted ? homeSlug : ownSlug);
    }

    // Field errors arrive under `data.{handle}`, which the form's own types don't describe.
    const errors = form.errors as Record<string, string | undefined>;
    const [activeTab, setActiveTab] = useState(0);
    const hasFields = collection.tabs.some((tab) => tab.fields.length > 0);

    /** Whether any field on a tab, or anything inside one, has a validation message. */
    function tabHasErrors(tab: Collection['tabs'][number]) {
        return tab.fields.some((field) =>
            Object.keys(errors).some(
                (path) => path === `data.${field.handle}` || path.startsWith(`data.${field.handle}.`),
            ),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        // The browser edits the date in local time; the server stores a moment in time.
        form.transform((data) => ({
            ...data,
            // Only the values the entry has of its own are stored; the others stay with the origin.
            data: origin
                ? Object.fromEntries(Object.entries(data.data).filter(([handle]) => own.includes(handle)))
                : data.data,
            publish_at: data.published && data.publish_at ? new Date(data.publish_at).toISOString() : null,
        }));

        if (entry) {
            form.put(`${entriesUrl}/${entry.id}`, { preserveScroll: true });
        } else {
            form.post(entriesUrl);
        }
    }

    return (
        // No browser validation: the server checks every field, including those on tabs that aren't showing.
        <form onSubmit={submit} data-save noValidate className="flex flex-col gap-6">
            <div className="flex flex-wrap items-center gap-3">
                {heading}
                {/* Long entries are saved from here without scrolling to the end. */}
                <div className="ml-auto flex flex-wrap items-center gap-3">
                    {links}
                    <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                        {t('common.cancel')}
                    </Button>
                    <Button type="submit" disabled={form.processing}>
                        {t('common.save')}
                    </Button>
                </div>
            </div>

            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_20rem]">
                {/* The list of an entries field's matches reaches past the card's edge. */}
                <Card className="overflow-visible">
                    <CardHeader>
                        <CardTitle>{t('entries.fields')}</CardTitle>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        <FormField
                            label={t('entries.title')}
                            name="title"
                            required
                            value={form.data.title}
                            onChange={(event) => form.setData('title', event.target.value)}
                            error={errors.title}
                        />

                        {collection.tabs.length > 1 && (
                            <div className="flex flex-wrap gap-1 border-b" role="tablist">
                                {collection.tabs.map((tab, index) => (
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

                        {collection.tabs.map((tab, index) => (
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
                                    inheritance={origin ? { own, onChange: inherit } : undefined}
                                />
                            </div>
                        ))}

                        {!hasFields && <p className="text-sm text-muted-foreground">{t('entries.no_fields')}</p>}
                    </CardContent>
                </Card>

                <div className="flex flex-col gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>{t('entries.settings')}</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-5">
                            <div className="flex flex-col gap-2">
                                <div className="flex items-center gap-3">
                                    <Switch
                                        id="published"
                                        checked={form.data.published}
                                        onCheckedChange={(published) => form.setData('published', published)}
                                        aria-describedby="published-hint"
                                    />
                                    <Label htmlFor="published">{t('entries.published')}</Label>
                                </div>
                                <p id="published-hint" className="text-sm text-muted-foreground">
                                    {t('entries.published.description')}
                                </p>
                            </div>

                            {form.data.published && (
                                <div className="flex flex-col gap-2">
                                    <FormField
                                        label={t('entries.publish_at')}
                                        name="publish_at"
                                        type="datetime-local"
                                        value={form.data.publish_at}
                                        onChange={(event) => form.setData('publish_at', event.target.value)}
                                        error={errors.publish_at}
                                    />
                                    <p className="text-sm text-muted-foreground">
                                        {t('entries.publish_at.description')}
                                    </p>
                                </div>
                            )}

                            <div className="flex flex-col gap-2">
                                <FormField
                                    label={t('entries.slug')}
                                    name="slug"
                                    value={form.data.slug}
                                    onChange={(event) => form.setData('slug', event.target.value)}
                                    error={errors.slug}
                                    readOnly={home}
                                />
                                <p className="text-sm text-muted-foreground">
                                    {t(home ? 'entries.home.slug' : 'entries.slug.description')}
                                </p>
                            </div>

                            {hasHome(collection) && (
                                <div className="flex flex-col gap-2">
                                    <div className="flex h-10 items-center gap-3">
                                        <Switch
                                            id="home"
                                            checked={home}
                                            onCheckedChange={makeHome}
                                            aria-describedby="home-description"
                                        />
                                        <Label htmlFor="home">{t('entries.home')}</Label>
                                    </div>
                                    <p id="home-description" className="text-sm text-muted-foreground">
                                        {t('entries.home.description')}
                                    </p>
                                </div>
                            )}

                            {collection.route && (
                                <div className="flex flex-col gap-2">
                                    <Label htmlFor="template">{t('entries.template')}</Label>
                                    <NativeSelect
                                        id="template"
                                        name="template"
                                        className="w-full"
                                        value={form.data.template}
                                        onChange={(event) => form.setData('template', event.target.value)}
                                        aria-invalid={errors.template !== undefined}
                                        aria-describedby="template-hint"
                                    >
                                        <NativeSelectOption value="">
                                            {t('entries.template.default')}
                                        </NativeSelectOption>
                                        {templates.map((template) => (
                                            <NativeSelectOption key={template} value={template}>
                                                {template}
                                            </NativeSelectOption>
                                        ))}
                                    </NativeSelect>
                                    {errors.template && (
                                        <p className="text-sm text-destructive">{message(errors.template)}</p>
                                    )}
                                    <p id="template-hint" className="text-sm text-muted-foreground">
                                        {t('entries.template.description')}
                                    </p>
                                </div>
                            )}
                        </CardContent>
                    </Card>
                    {aside}
                </div>
            </div>

            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" disabled={form.processing}>
                    {t('common.save')}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
