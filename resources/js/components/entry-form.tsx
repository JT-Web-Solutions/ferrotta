import { Link, useForm } from '@inertiajs/react';
import { PanelRightIcon, SendIcon, UploadIcon } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { FieldGrid } from '@/components/entry-field';
import { WrittenFor } from '@/components/text-generator';
import { EntryLivePreview } from '@/components/entry-live-preview';
import { FormField } from '@/components/form-field';
import { SeoPreview } from '@/components/seo-preview';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { emptyValue } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import { hasHome, homeSlug, isHome } from '@/lib/site';
import type { Collection, Entry, EntryVersions, Field, FieldValue, SearchResult } from '@/types';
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
    /** The entry's versions, in a collection that keeps them. A new entry only says whether publishing needs approval. */
    versions?: Pick<EntryVersions, 'needs_approval' | 'review'> | null;
    /** Where the form's values are drawn as the entry's page, for an entry that has one. */
    previewUrl?: string;
    /** What search engines show of a page that says nothing about itself, for an entry that has a page. */
    searchResult?: SearchResult;
    /** In a tree: the page a new entry will be below. */
    parent?: { id: number; title: string; path: string };
}

/** A page of the form. The one for search engines is the form's own and comes with a preview. */
interface FormTab {
    title: string;
    fields: Field[];
    seo?: boolean;
}

/** The labels and hints of the fields for search engines, which the form brings along. */
const seoTexts = {
    meta_title: ['seo.fields.meta_title', 'seo.fields.meta_title.instructions'],
    meta_description: ['seo.fields.meta_description', 'seo.fields.meta_description.instructions'],
    og_image: ['seo.fields.og_image', 'seo.fields.og_image.instructions'],
    noindex: ['seo.fields.noindex', 'seo.fields.noindex.instructions'],
} as const;

/** A moment in time as a `datetime-local` input expects it: local time, to the minute. */
function toLocalInput(timestamp: string | null) {
    if (timestamp === null) {
        return '';
    }

    const date = new Date(timestamp);
    const pad = (part: number) => String(part).padStart(2, '0');

    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}T${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

const PREVIEWING = 'entries.live-preview';

/** A field's value as text, or nothing for a field that holds something else. */
function text(value: FieldValue | undefined) {
    return typeof value === 'string' ? value.trim() : '';
}

export function EntryForm({
    collection,
    entry,
    templates,
    heading,
    links,
    actions,
    origin,
    aside,
    versions,
    previewUrl,
    searchResult,
    parent,
}: Props) {
    const { t, message } = useTranslation();
    const seoFields = collection.seo.map((field) => {
        const texts = seoTexts[field.handle as keyof typeof seoTexts];

        return texts ? { ...field, label: t(texts[0]), instructions: t(texts[1]) } : field;
    });
    const tabs: FormTab[] =
        collection.route && searchResult
            ? [
                  // Next to the page for search engines, a form's only page needs a name too.
                  ...collection.tabs.map((tab) => ({ ...tab, title: tab.title || t('entries.fields') })),
                  { title: t('seo.tab'), fields: seoFields, seo: true },
              ]
            : collection.tabs;
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;
    // With versions, saving keeps a draft and publishing is a step of its own.
    const versioned = collection.revisions;
    const review = versions?.review ?? null;
    // While an entry waits for approval, only those who may give it change the entry.
    const locked = review !== null && !review.may_decide;

    const form = useForm({
        title: entry?.title ?? '',
        slug: entry?.slug ?? '',
        // A scheduled entry isn't live yet, but the form shows what was asked for: published, on a date.
        published: entry ? entry.published || entry.publish_at !== null : false,
        publish_at: toLocalInput(review?.publish_at ?? entry?.publish_at ?? null),
        template: entry?.template ?? '',
        data: Object.fromEntries(
            [...collection.tabs.flatMap((tab) => tab.fields), ...collection.seo]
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
        const field = tabs.flatMap((tab) => tab.fields).find((field) => field.handle === handle);

        setOwn(wanted ? [...own, handle] : own.filter((other) => other !== handle));

        // A field that goes back to taking its value over shows that value again.
        if (!wanted && field) {
            form.setData('data', { ...form.data.data, [handle]: origin?.data[handle] ?? emptyValue(field) });
        }
    }

    const home = isHome(collection, form.data);
    // In a tree, the address starts with the slugs of the pages above the entry.
    const above = collection.tree ? (parent?.path ?? entry?.path?.split('/').slice(0, -1).join('/') ?? '') : '';
    const slugs = above ? `${above}/${form.data.slug}` : form.data.slug;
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
    function tabHasErrors(tab: FormTab) {
        return tab.fields.some((field) =>
            Object.keys(errors).some(
                (path) => path === `data.${field.handle}` || path.startsWith(`data.${field.handle}.`),
            ),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        save(versioned ? false : form.data.published);
    }

    /** What the form holds, as it's sent to the server. */
    function values(data: typeof form.data, published: boolean) {
        return {
            ...data,
            parent: parent?.id,
            // Only the values the entry has of its own are stored; the others stay with the origin.
            data: origin
                ? Object.fromEntries(Object.entries(data.data).filter(([handle]) => own.includes(handle)))
                : data.data,
            published,
            // The browser edits the date in local time; the server stores a moment in time.
            publish_at: published && data.publish_at ? new Date(data.publish_at).toISOString() : null,
        };
    }

    /** Whether the entry's page is shown next to the form. The choice is kept for the next entry. */
    const [previewing, setPreviewing] = useState(() => localStorage.getItem(PREVIEWING) === 'on');

    function preview(wanted: boolean) {
        localStorage.setItem(PREVIEWING, wanted ? 'on' : 'off');
        setPreviewing(wanted);
    }

    function save(published: boolean) {
        form.transform((data) => values(data, published));

        if (entry) {
            form.put(`${entriesUrl}/${entry.id}`, { preserveScroll: true });
        } else {
            form.post(entriesUrl);
        }
    }

    /** The buttons that save: one without versions, a draft and a publishing one with them. */
    function saveButtons(hint: boolean) {
        if (locked) {
            return null;
        }

        if (!versioned || review) {
            return (
                <Button type="submit" disabled={form.processing}>
                    {t('common.save')}
                    {hint && <ShortcutHint shortcut="s" />}
                </Button>
            );
        }

        return (
            <>
                <Button type="submit" variant="outline" disabled={form.processing}>
                    {t('entries.versions.save_draft')}
                    {hint && <ShortcutHint shortcut="s" />}
                </Button>
                <Button type="button" disabled={form.processing} onClick={() => save(true)}>
                    {versions?.needs_approval ? <SendIcon /> : <UploadIcon />}
                    {t(versions?.needs_approval ? 'entries.versions.submit' : 'entries.versions.publish')}
                </Button>
            </>
        );
    }

    return (
        // No browser validation: the server checks every field, including those on tabs that aren't showing.
        <form onSubmit={submit} data-save noValidate className="flex flex-col gap-6">
            <div className="flex flex-wrap items-center gap-3">
                {heading}
                {/* Long entries are saved from here without scrolling to the end. */}
                <div className="ml-auto flex flex-wrap items-center gap-3">
                    {previewUrl && (
                        <Button
                            type="button"
                            variant={previewing ? 'secondary' : 'outline'}
                            aria-pressed={previewing}
                            onClick={() => preview(!previewing)}
                        >
                            <PanelRightIcon />
                            {t('entries.live_preview')}
                        </Button>
                    )}
                    {links}
                    <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                        {t('common.cancel')}
                    </Button>
                    {saveButtons(false)}
                </div>
            </div>

            {errors.review && (
                <p role="alert" className="text-sm text-destructive">
                    {message(errors.review)}
                </p>
            )}

            <div className={cn(previewUrl && previewing && 'grid items-start gap-6 xl:grid-cols-2')}>
                <div
                    className={cn(
                        'grid items-start gap-6',
                        !(previewUrl && previewing) && 'lg:grid-cols-[minmax(0,1fr)_20rem]',
                    )}
                >
                    {/* The list of an entries field's matches reaches past the card's edge. */}
                    <Card className="overflow-visible">
                        <CardHeader>
                            <CardTitle>{t('entries.fields')}</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-5" inert={locked}>
                            <FormField
                                label={t('entries.title')}
                                name="title"
                                required
                                value={form.data.title}
                                onChange={(event) => form.setData('title', event.target.value)}
                                error={errors.title}
                            />

                            {tabs.length > 1 && (
                                <div className="flex flex-wrap gap-1 border-b" role="tablist">
                                    {tabs.map((tab, index) => (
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
                                            {tabHasErrors(tab) && (
                                                <span className="size-2 rounded-full bg-destructive" />
                                            )}
                                        </button>
                                    ))}
                                </div>
                            )}

                            {tabs.map((tab, index) => (
                                // Every tab stays mounted so that what was typed on one survives a visit to another.
                                <div
                                    key={tab.title}
                                    role="tabpanel"
                                    hidden={index !== activeTab}
                                    className={cn(tab.seo && 'flex flex-col gap-6')}
                                >
                                    {tab.seo && searchResult && (
                                        <SeoPreview
                                            defaults={searchResult}
                                            title={text(form.data.data.meta_title) || form.data.title}
                                            description={text(form.data.data.meta_description)}
                                            path={home ? '/' : (collection.route ?? '').replace('{slug}', slugs)}
                                            hidden={form.data.data.noindex === true}
                                        />
                                    )}
                                    <WrittenFor value={form.data.title}>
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
                                    </WrittenFor>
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
                            <CardContent className="flex flex-col gap-5" inert={locked}>
                                {!versioned && (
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
                                )}

                                {(versioned || form.data.published) && (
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
                                            {t(
                                                versioned
                                                    ? 'entries.versions.publish_at.description'
                                                    : 'entries.publish_at.description',
                                            )}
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
                                    {collection.tree && !home && above && (
                                        <p className="text-sm text-muted-foreground">
                                            {t('entries.tree.below', { path: `/${above}` })}
                                        </p>
                                    )}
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
                {previewUrl && previewing && <EntryLivePreview url={previewUrl} values={values(form.data, false)} />}
            </div>

            <div className="flex flex-wrap items-center gap-3">
                {saveButtons(true)}
                <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
