import { Link, router, usePage } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import {
    BlueprintFields,
    type EditorField,
    type Errors,
    errorsBelow,
    toEditorField,
} from '@/components/blueprint-fields';
import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { useTranslation } from '@/lib/i18n';
import type { Blueprint, SharedProps, Texts } from '@/types';
import { cn } from 'cn';

interface EditorTab {
    key: string;
    title: Texts;
    fields: EditorField[];
}

interface Props {
    collection: Blueprint;
    /** The collections an `entries` field can link to. */
    collections: { handle: string; title: string }[];
    /** Extra actions next to the save button, such as deleting the collection. */
    actions?: ReactNode;
    /**
     * What is edited. A global set has a name and fields like a collection, but no entries and no
     * address on the site. A form has questions for visitors, and its tabs are the pages it asks them on.
     */
    kind?: 'collection' | 'globals' | 'form';
    /** What is saved along with the name and the fields, such as a form's settings. */
    payload?: object;
    /** More cards between the fields and the save button, given the messages of the last save. */
    children?: (errors: Errors) => ReactNode;
}

/** What the server stores of a field: everything but the editor's own bookkeeping. */
function toSaved(field: EditorField): object {
    return {
        handle: field.handle,
        type: field.type,
        label: field.label,
        instructions: field.instructions,
        required: field.required,
        options: field.options.map((option) => ({ value: option.value, label: option.label })),
        width: field.width,
        collection: field.collection,
        taxonomy: field.taxonomy,
        max: field.max,
        fields: field.fields.map(toSaved),
        sets: field.sets.map((set) => ({ handle: set.handle, label: set.label, fields: set.fields.map(toSaved) })),
        show_if: field.show_if,
    };
}

/** Edits the name, tabs, and fields of a collection or a global set; fields are reordered by dragging. */
export function BlueprintEditor({ collection, collections, actions, kind = 'collection', payload, children }: Props) {
    const globalSet = kind === 'globals';
    const form = kind === 'form';
    const home = ({ collection: 'collections', globals: 'globals', form: 'forms' } as const)[kind];
    const { t, locale, message } = useTranslation();
    const { locales } = usePage<SharedProps>().props;

    // Fields nest inside groups, which Inertia's form helper can't describe, so the editor keeps its own state.
    const [title, setTitle] = useState(collection.title);
    const [route, setRoute] = useState(collection.route ?? '');
    const [list, setList] = useState(collection.list ?? false);
    const [feed, setFeed] = useState(collection.feed ?? false);
    const [tree, setTree] = useState(collection.tree ?? false);
    const [revisions, setRevisions] = useState(collection.revisions ?? false);
    const [workflow, setWorkflow] = useState(collection.workflow ?? '');
    const workflows = usePage<SharedProps & { workflows?: { handle: string; title: string }[] }>().props.workflows;
    // A list lives at the address's folder, which `/{slug}` doesn't have.
    const listUrl = /^\/.+\/\{slug\}$/.test(route.trim()) ? route.trim().replace(/\/\{slug\}$/, '') : null;
    // The feed lives next to the entries' pages, which every address has a place for.
    const feedUrl = route.trim().endsWith('/{slug}') ? route.trim().replace(/\{slug\}$/, 'feed.xml') : null;
    const [tabs, setTabs] = useState<EditorTab[]>(() =>
        collection.tabs.map((tab) => ({
            key: crypto.randomUUID(),
            title: tab.title,
            fields: tab.fields.map(toEditorField),
        })),
    );
    const [errors, setErrors] = useState<Errors>({});
    const [processing, setProcessing] = useState(false);
    const [activeKey, setActiveKey] = useState(tabs[0]?.key);
    const activeIndex = Math.max(
        0,
        tabs.findIndex((tab) => tab.key === activeKey),
    );
    const active = tabs[activeIndex];

    const tabName = (tab: EditorTab) => tab.title[locale] || tab.title.en || t('blueprint.tab.default');

    function changeTab(key: string, change: Partial<EditorTab>) {
        setTabs(tabs.map((tab) => (tab.key === key ? { ...tab, ...change } : tab)));
    }

    /** Messages are tied to positions, so they no longer fit once anything moves. */
    function forgetErrors() {
        setErrors({});
    }

    function addTab() {
        const key = crypto.randomUUID();

        // The first tab had no name while it was the only one.
        const named = tabs.map((tab, index) =>
            index === 0 && tab.title.en === ''
                ? { ...tab, title: { ...tab.title, en: t('blueprint.tab.default') } }
                : tab,
        );

        setTabs([...named, { key, title: { en: t('blueprint.tab.new'), de: '' }, fields: [] }]);
        setActiveKey(key);
    }

    function removeTab(key: string) {
        const index = tabs.findIndex((tab) => tab.key === key);
        const neighbor = tabs[index === 0 ? 1 : index - 1];

        forgetErrors();
        setTabs(
            tabs
                .filter((tab) => tab.key !== key)
                .map((tab) =>
                    tab.key === neighbor.key ? { ...tab, fields: [...tab.fields, ...tabs[index].fields] } : tab,
                ),
        );
        setActiveKey(neighbor.key);
    }

    function moveTab(key: string, by: -1 | 1) {
        const from = tabs.findIndex((tab) => tab.key === key);
        const next = [...tabs];

        next.splice(from + by, 0, ...next.splice(from, 1));
        forgetErrors();
        setTabs(next);
    }

    function moveFieldToTab(field: EditorField, toKey: string) {
        forgetErrors();
        setTabs(
            tabs.map((tab) => {
                const without = tab.fields.filter((other) => other.key !== field.key);

                return { ...tab, fields: tab.key === toKey ? [...without, field] : without };
            }),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        const saved = { title, tabs: tabs.map((tab) => ({ title: tab.title, fields: tab.fields.map(toSaved) })) };
        const blueprint =
            kind === 'collection'
                ? {
                      ...saved,
                      route,
                      list: list && listUrl !== null,
                      feed: feed && feedUrl !== null,
                      tree: tree && route.trim() !== '',
                      revisions: revisions || workflow !== '',
                      workflow,
                  }
                : { ...saved, ...payload };
        const url = globalSet ? `/admin/globals/${collection.handle}/blueprint` : `/admin/${home}/${collection.handle}`;

        router.put(url, blueprint as Parameters<typeof router.put>[1], {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: () => setErrors({}),
            onError: setErrors,
        });
    }

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-6">
            <Card>
                <CardHeader>
                    <CardTitle>{t(`${home}.settings`)}</CardTitle>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-3">
                    {locales.map((language) => (
                        <FormField
                            key={language}
                            label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                            name={`title-${language}`}
                            required={language === 'en'}
                            value={title[language]}
                            onChange={(event) => setTitle({ ...title, [language]: event.target.value })}
                            error={errors[`title.${language}`]}
                        />
                    ))}
                    <FormField
                        label={t('collections.handle')}
                        name="handle"
                        className="font-mono"
                        value={collection.handle}
                        disabled
                        readOnly
                    />
                    {globalSet && (
                        <p className="text-sm text-muted-foreground sm:col-span-3">
                            {t('globals.template_hint', { handle: collection.handle })}
                        </p>
                    )}
                    {form && (
                        <p className="text-sm text-muted-foreground sm:col-span-3">
                            {t('forms.template_hint', { handle: collection.handle })}
                        </p>
                    )}
                    {kind === 'collection' && (
                        <>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <FormField
                                    label={t('collections.route')}
                                    name="route"
                                    className="font-mono"
                                    placeholder="/blog/{slug}"
                                    value={route}
                                    onChange={(event) => setRoute(event.target.value)}
                                    error={errors.route}
                                />
                                <p className="text-sm text-muted-foreground">{t('collections.route.description')}</p>
                            </div>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <div className="flex h-10 items-center gap-3">
                                    <Switch
                                        id="list"
                                        checked={list && listUrl !== null}
                                        disabled={listUrl === null}
                                        onCheckedChange={setList}
                                        aria-describedby="list-description"
                                    />
                                    <Label htmlFor="list">{t('collections.list')}</Label>
                                </div>
                                <p id="list-description" className="text-sm text-muted-foreground">
                                    {listUrl === null
                                        ? t('collections.list.unavailable')
                                        : t('collections.list.description', { url: listUrl })}
                                </p>
                                {errors.list && <p className="text-sm text-destructive">{message(errors.list)}</p>}
                            </div>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <div className="flex h-10 items-center gap-3">
                                    <Switch
                                        id="feed"
                                        checked={feed && feedUrl !== null}
                                        disabled={feedUrl === null}
                                        onCheckedChange={setFeed}
                                        aria-describedby="feed-description"
                                    />
                                    <Label htmlFor="feed">{t('collections.feed')}</Label>
                                </div>
                                <p id="feed-description" className="text-sm text-muted-foreground">
                                    {feedUrl === null
                                        ? t('collections.feed.unavailable')
                                        : t('collections.feed.description', { url: feedUrl })}
                                </p>
                                {errors.feed && <p className="text-sm text-destructive">{message(errors.feed)}</p>}
                            </div>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <div className="flex h-10 items-center gap-3">
                                    <Switch
                                        id="tree"
                                        checked={tree && route.trim() !== ''}
                                        disabled={route.trim() === ''}
                                        onCheckedChange={setTree}
                                        aria-describedby="tree-description"
                                    />
                                    <Label htmlFor="tree">{t('collections.tree')}</Label>
                                </div>
                                <p id="tree-description" className="text-sm text-muted-foreground">
                                    {t(
                                        route.trim() === ''
                                            ? 'collections.tree.unavailable'
                                            : 'collections.tree.description',
                                    )}
                                </p>
                                {errors.tree && <p className="text-sm text-destructive">{message(errors.tree)}</p>}
                            </div>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <div className="flex h-10 items-center gap-3">
                                    <Switch
                                        id="revisions"
                                        // A workflow keeps what waits for approval in the versions.
                                        checked={revisions || workflow !== ''}
                                        disabled={workflow !== ''}
                                        onCheckedChange={setRevisions}
                                        aria-describedby="revisions-description"
                                    />
                                    <Label htmlFor="revisions">{t('collections.revisions')}</Label>
                                </div>
                                <p id="revisions-description" className="text-sm text-muted-foreground">
                                    {t('collections.revisions.description')}
                                </p>
                                {errors.revisions && (
                                    <p className="text-sm text-destructive">{message(errors.revisions)}</p>
                                )}
                            </div>
                            <div className="flex flex-col gap-2 sm:col-span-3">
                                <Label htmlFor="workflow">{t('collections.workflow')}</Label>
                                <NativeSelect
                                    id="workflow"
                                    name="workflow"
                                    className="w-full sm:max-w-sm"
                                    value={workflow}
                                    onChange={(event) => setWorkflow(event.target.value)}
                                    aria-invalid={errors.workflow !== undefined}
                                    aria-describedby="workflow-description"
                                >
                                    <NativeSelectOption value="">{t('collections.workflow.none')}</NativeSelectOption>
                                    {(workflows ?? []).map((option) => (
                                        <NativeSelectOption key={option.handle} value={option.handle}>
                                            {option.title}
                                        </NativeSelectOption>
                                    ))}
                                </NativeSelect>
                                <p id="workflow-description" className="text-sm text-muted-foreground">
                                    {t('collections.workflow.description')}{' '}
                                    <Link href="/admin/workflows" className="underline underline-offset-4">
                                        {t('collections.workflow.manage')}
                                    </Link>
                                </p>
                                {errors.workflow && (
                                    <p className="text-sm text-destructive">{message(errors.workflow)}</p>
                                )}
                            </div>
                        </>
                    )}
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t(form ? 'forms.questions' : 'blueprint.fields')}</CardTitle>
                    <CardDescription>
                        {t(form ? 'forms.questions.description' : 'blueprint.fields.description')}
                    </CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-6">
                    <div
                        className="flex flex-wrap items-center gap-1 border-b"
                        role="tablist"
                        aria-label={t('blueprint.tabs')}
                    >
                        {tabs.length > 1 &&
                            tabs.map((tab, index) => (
                                <button
                                    key={tab.key}
                                    type="button"
                                    role="tab"
                                    aria-selected={tab.key === active.key}
                                    onClick={() => setActiveKey(tab.key)}
                                    className={cn(
                                        '-mb-px flex items-center gap-2 border-b-2 border-transparent px-3 py-2.5 text-sm font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50',
                                        tab.key === active.key && 'border-primary text-foreground',
                                    )}
                                >
                                    {tabName(tab)}
                                    {Object.keys(errorsBelow(errors, `tabs.${index}.`)).length > 0 && (
                                        <span className="size-2 rounded-full bg-destructive" />
                                    )}
                                </button>
                            ))}
                        <Button type="button" variant="ghost" size="sm" className="mb-1 ml-auto" onClick={addTab}>
                            <PlusIcon />
                            {t('blueprint.tab.add')}
                        </Button>
                    </div>

                    {tabs.length > 1 && (
                        <div className="flex flex-wrap items-end gap-4 rounded-lg bg-muted/40 p-4">
                            {locales.map((language) => (
                                <div key={language} className="min-w-48 flex-1">
                                    <FormField
                                        label={`${t('blueprint.tab.name')} (${t(`locales.${language}`)})`}
                                        name={`tab-${active.key}-${language}`}
                                        value={active.title[language]}
                                        onChange={(event) =>
                                            changeTab(active.key, {
                                                title: { ...active.title, [language]: event.target.value },
                                            })
                                        }
                                        error={errors[`tabs.${activeIndex}.title.${language}`]}
                                    />
                                </div>
                            ))}
                            <div className="flex gap-1">
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="icon"
                                    disabled={activeIndex === 0}
                                    aria-label={t('blueprint.tab.move_left')}
                                    title={t('blueprint.tab.move_left')}
                                    onClick={() => moveTab(active.key, -1)}
                                >
                                    <ChevronLeftIcon />
                                </Button>
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="icon"
                                    disabled={activeIndex === tabs.length - 1}
                                    aria-label={t('blueprint.tab.move_right')}
                                    title={t('blueprint.tab.move_right')}
                                    onClick={() => moveTab(active.key, 1)}
                                >
                                    <ChevronRightIcon />
                                </Button>
                                <Button
                                    type="button"
                                    variant="outline"
                                    title={t('blueprint.tab.remove.description')}
                                    onClick={() => removeTab(active.key)}
                                >
                                    <Trash2Icon />
                                    {t('blueprint.tab.remove')}
                                </Button>
                            </div>
                        </div>
                    )}

                    <BlueprintFields
                        // Each tab keeps its own open field.
                        key={active.key}
                        purpose={form ? 'form' : 'content'}
                        before={tabs.slice(0, activeIndex).flatMap((tab) => tab.fields)}
                        fields={active.fields}
                        errors={errorsBelow(errors, `tabs.${activeIndex}.fields.`)}
                        locales={locales}
                        collections={collections}
                        emptyText={t('blueprint.fields.empty')}
                        onChange={(fields) => changeTab(active.key, { fields })}
                        onReorder={forgetErrors}
                        renderExtra={
                            tabs.length > 1
                                ? (field) => (
                                      <div className="flex flex-col gap-2">
                                          <Label htmlFor={`field-${field.key}-tab`}>{t('blueprint.tab')}</Label>
                                          <NativeSelect
                                              id={`field-${field.key}-tab`}
                                              value={active.key}
                                              onChange={(event) => moveFieldToTab(field, event.target.value)}
                                          >
                                              {tabs.map((tab) => (
                                                  <NativeSelectOption key={tab.key} value={tab.key}>
                                                      {tabName(tab)}
                                                  </NativeSelectOption>
                                              ))}
                                          </NativeSelect>
                                      </div>
                                  )
                                : undefined
                        }
                    />
                </CardContent>
            </Card>

            {children?.(errors)}

            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" disabled={processing}>
                    {t('common.save')}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button
                    variant="outline"
                    nativeButton={false}
                    render={
                        <Link
                            href={
                                {
                                    collection: `/admin/collections/${collection.handle}/entries`,
                                    globals: `/admin/globals/${collection.handle}/edit`,
                                    form: `/admin/forms/${collection.handle}/submissions`,
                                }[kind]
                            }
                        />
                    }
                >
                    {t(
                        (
                            {
                                collection: 'collections.show_entries',
                                globals: 'globals.edit_values',
                                form: 'forms.show_submissions',
                            } as const
                        )[kind],
                    )}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
