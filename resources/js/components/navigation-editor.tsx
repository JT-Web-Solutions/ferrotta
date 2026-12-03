import { closestCenter, DndContext, type DragEndEvent, type DragMoveEvent } from '@dnd-kit/core';
import { arrayMove, SortableContext, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Link, router, usePage } from '@inertiajs/react';
import {
    ChevronDownIcon,
    FileTextIcon,
    IndentDecreaseIcon,
    IndentIncreaseIcon,
    LinkIcon,
    ListIcon,
    PlusIcon,
    Trash2Icon,
} from 'lucide-react';
import { type FormEvent, type ReactNode, useEffect, useState } from 'react';

import { DragHandle, type Errors, errorsBelow, useSortSensors } from '@/components/blueprint-fields';
import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts } from '@/types';
import { cn } from 'cn';

/** What the editor knows about the entry an item leads to. */
interface Linked {
    title: string;
    published: boolean;
    /** The name of the entry's collection. */
    collection: string | null;
    /** Whether the entry's collection gives its entries pages on the site. */
    page: boolean;
}

/** What the editor knows about the collection whose overview page an item leads to. */
interface Listed {
    title: string;
    /** The overview page's address, or nothing while the collection has none. */
    url: string | null;
}

interface SavedItem {
    /** The id of the entry the item leads to, if it leads to one. */
    entry: number | null;
    /** The handle of the collection whose overview page the item leads to, if it leads to one. */
    collection: string | null;
    /** Nothing when the collection was deleted since the item was added. */
    listed: Listed | null;
    title: string;
    url: string;
    /** Whether the item opens in a new browser tab. */
    new_tab: boolean;
    /** Nothing when the entry was deleted since the item was added. */
    linked: Linked | null;
}

export interface Menu {
    handle: string;
    title: Texts;
    items: (SavedItem & { children: SavedItem[] })[];
}

export interface Target {
    handle: string;
    title: string;
    page: boolean;
    /** The collection's overview page on the site, if it has one. */
    list_url: string | null;
}

/** An item while it's being edited. The menu is kept as a flat list, where `depth` says what's below what. */
interface EditorItem extends SavedItem {
    /** Identifies the row while it's dragged and edited; never sent to the server. */
    key: string;
    depth: 0 | 1;
}

/** How far a row moves to the right per level, and so how far to drag one to put it below another. */
const INDENT = 32;

/** An item that leads nowhere yet. */
const blank: SavedItem = {
    entry: null,
    collection: null,
    listed: null,
    title: '',
    url: '',
    new_tab: false,
    linked: null,
};

let nextKey = 0;
const newKey = () => `item-${nextKey++}`;

function toEditorItems(items: Menu['items']): EditorItem[] {
    return items.flatMap(({ children, ...item }) => [
        { ...item, key: newKey(), depth: 0 as const },
        ...children.map((child) => ({ ...child, key: newKey(), depth: 1 as const })),
    ]);
}

/** Makes the list a menu again after a change: nothing is below the first item or deeper than two levels. */
function tidy(items: EditorItem[]): EditorItem[] {
    return items.map((item, index) => (index === 0 && item.depth === 1 ? { ...item, depth: 0 } : item));
}

/** The items directly below the one at `index`. */
function childrenOf(items: EditorItem[], index: number) {
    const next = items.slice(index + 1).findIndex((item) => item.depth === 0);

    return items[index].depth === 0 ? items.slice(index + 1, next === -1 ? undefined : index + 1 + next) : [];
}

/** Where each item's values and validation messages sit in the submitted menu, such as `items.1.children.0`. */
function paths(items: EditorItem[]): Record<string, string> {
    const result: Record<string, string> = {};
    let top = -1;
    let child = 0;

    for (const item of items) {
        if (item.depth === 0) {
            top += 1;
            child = 0;
            result[item.key] = `items.${top}`;
        } else {
            result[item.key] = `items.${top}.children.${child}`;
            child += 1;
        }
    }

    return result;
}

function toSaved(items: EditorItem[]) {
    const saved: { children: object[] }[] = [];

    for (const item of items) {
        const described = {
            entry: item.entry,
            collection: item.collection,
            title: item.title,
            url: item.entry === null && item.collection === null ? item.url : '',
            new_tab: item.new_tab,
        };

        if (item.depth === 0 || saved.length === 0) {
            saved.push({ ...described, children: [] });
        } else {
            saved[saved.length - 1].children.push(described);
        }
    }

    return saved;
}

interface Props {
    menu: Menu;
    /** The collections whose entries an item can lead to. */
    collections: Target[];
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

/** Edits a menu: its name and its items, which are sorted and put below one another by dragging. */
export function NavigationEditor({ menu, collections, actions }: Props) {
    const { t } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    const sensors = useSortSensors();

    const [title, setTitle] = useState(menu.title);
    const [items, setItems] = useState<EditorItem[]>(() => toEditorItems(menu.items));
    const [errors, setErrors] = useState<Errors>({});
    const [processing, setProcessing] = useState(false);
    const [open, setOpen] = useState<string | null>(null);
    /** The item being dragged and the level it would land on. */
    const [dragged, setDragged] = useState<{ key: string; depth: 0 | 1 } | null>(null);

    const itemPaths = paths(items);
    // While an item is dragged, what's below it travels along and is hidden.
    const draggedIndex = dragged ? items.findIndex((item) => item.key === dragged.key) : -1;
    const travelling = draggedIndex === -1 ? [] : childrenOf(items, draggedIndex);
    const visible = items.filter((item) => !travelling.includes(item));

    // Messages belong to positions, which no longer fit once the items changed places.
    function change(next: EditorItem[], keepErrors = false) {
        setItems(tidy(next));

        if (!keepErrors) {
            setErrors({});
        }
    }

    function update(key: string, values: Partial<EditorItem>) {
        change(
            items.map((item) => (item.key === key ? { ...item, ...values } : item)),
            true,
        );
    }

    function remove(key: string) {
        const index = items.findIndex((item) => item.key === key);
        const below = childrenOf(items, index);

        // What was below a removed item moves up a level rather than disappearing with it.
        change(
            items
                .filter((item) => item.key !== key)
                .map((item) => (below.includes(item) ? { ...item, depth: 0 as const } : item)),
        );
    }

    /** The level an item would land on if it were dropped now. */
    function levelFor(activeKey: string, overKey: string, offset: number): 0 | 1 {
        const from = visible.findIndex((item) => item.key === activeKey);
        const to = visible.findIndex((item) => item.key === overKey);
        const moved = arrayMove(visible, from, to);
        const wanted = visible[from].depth + Math.round(offset / INDENT);
        // An item with items below it stays at the top, or the menu would get a third level.
        const allowed = to > 0 && travelling.length === 0;

        return wanted >= 1 && allowed && moved[to - 1] !== undefined ? 1 : 0;
    }

    function dragMove({ active, over, delta }: DragMoveEvent) {
        if (over) {
            setDragged({ key: String(active.id), depth: levelFor(String(active.id), String(over.id), delta.x) });
        }
    }

    function dragEnd({ active, over, delta }: DragEndEvent) {
        setDragged(null);

        if (!over) {
            return;
        }

        const from = visible.findIndex((item) => item.key === active.id);
        const to = visible.findIndex((item) => item.key === over.id);
        const depth = levelFor(String(active.id), String(over.id), delta.x);

        if (from === to && depth === visible[from].depth) {
            return;
        }

        const moved = arrayMove(visible, from, to).map((item) => (item.key === active.id ? { ...item, depth } : item));

        change(moved.flatMap((item) => (item.key === active.id ? [item, ...travelling] : [item])));
    }

    function add(item: Omit<EditorItem, 'key' | 'depth'>, edit: boolean) {
        const key = newKey();

        change([...items, { ...item, key, depth: 0 }], true);

        if (edit) {
            setOpen(key);
        }
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        const saved = { title, items: toSaved(items) };

        router.put(`/admin/navigation/${menu.handle}`, saved as Parameters<typeof router.put>[1], {
            preserveScroll: true,
            onStart: () => setProcessing(true),
            onFinish: () => setProcessing(false),
            onSuccess: () => setErrors({}),
            onError: setErrors,
        });
    }

    return (
        <form onSubmit={submit} data-save noValidate className="flex flex-col gap-6">
            <Card>
                <CardHeader>
                    <CardTitle>{t('navigation.settings')}</CardTitle>
                    <CardDescription>
                        {t('navigation.settings.description')} <code className="font-mono">nav.{menu.handle}</code>.{' '}
                        {t(
                            menu.handle === 'main'
                                ? 'navigation.settings.shown'
                                : menu.handle === 'footer'
                                  ? 'navigation.settings.shown_footer'
                                  : 'navigation.settings.not_shown',
                        )}
                    </CardDescription>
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
                        value={menu.handle}
                        disabled
                        readOnly
                    />
                </CardContent>
            </Card>

            {/* The list of found entries reaches past the card's edge. */}
            <Card className="overflow-visible">
                <CardHeader>
                    <CardTitle>{t('navigation.items')}</CardTitle>
                    <CardDescription>{t('navigation.items.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-6">
                    {items.length === 0 ? (
                        <p className="rounded-lg border border-dashed px-6 py-8 text-center text-sm text-muted-foreground">
                            {t('navigation.items.empty')}
                        </p>
                    ) : (
                        <DndContext
                            sensors={sensors}
                            collisionDetection={closestCenter}
                            onDragStart={({ active }) => {
                                const item = items.find((other) => other.key === active.id);

                                setDragged(item ? { key: item.key, depth: item.depth } : null);
                            }}
                            onDragMove={dragMove}
                            onDragEnd={dragEnd}
                            onDragCancel={() => setDragged(null)}
                        >
                            <SortableContext
                                items={visible.map((item) => item.key)}
                                strategy={verticalListSortingStrategy}
                            >
                                <ul className="flex flex-col gap-2">
                                    {visible.map((item) => {
                                        const index = items.indexOf(item);
                                        const itemErrors = errorsBelow(errors, `${itemPaths[item.key]}.`);

                                        return (
                                            <ItemRow
                                                key={item.key}
                                                item={item}
                                                depth={dragged?.key === item.key ? dragged.depth : item.depth}
                                                errors={itemErrors}
                                                open={open === item.key || Object.keys(itemErrors).length > 0}
                                                canIndent={
                                                    index > 0 &&
                                                    item.depth === 0 &&
                                                    childrenOf(items, index).length === 0
                                                }
                                                onToggle={() => setOpen(open === item.key ? null : item.key)}
                                                onChange={(values) => update(item.key, values)}
                                                onLevel={(depth) =>
                                                    change(
                                                        items.map((other) =>
                                                            other.key === item.key ? { ...other, depth } : other,
                                                        ),
                                                    )
                                                }
                                                onRemove={() => remove(item.key)}
                                            />
                                        );
                                    })}
                                </ul>
                            </SortableContext>
                        </DndContext>
                    )}

                    <AddItem
                        collections={collections}
                        onAddEntry={(entry, linked) => add({ ...blank, entry, linked }, false)}
                        onAddList={(collection, listed) => add({ ...blank, collection, listed }, false)}
                        onAddLink={() => add(blank, true)}
                    />
                </CardContent>
            </Card>

            <div className="flex flex-wrap items-center gap-3">
                <Button type="submit" disabled={processing}>
                    {t('common.save')}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/navigation" />}>
                    {t('navigation.back')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}

interface RowProps {
    item: EditorItem;
    /** The level the row is shown on, which while dragging is where it would land. */
    depth: 0 | 1;
    /** Messages for this item, keyed by what they're about, such as `url`. */
    errors: Errors;
    open: boolean;
    canIndent: boolean;
    onToggle: () => void;
    onChange: (values: Partial<EditorItem>) => void;
    onLevel: (depth: 0 | 1) => void;
    onRemove: () => void;
}

function ItemRow({ item, depth, errors, open, canIndent, onToggle, onChange, onLevel, onRemove }: RowProps) {
    const { t, message } = useTranslation();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: item.key,
    });

    const isEntry = item.entry !== null;
    const isList = item.collection !== null;
    const isLink = !isEntry && !isList;
    const name =
        item.title ||
        item.linked?.title ||
        item.listed?.title ||
        (isEntry ? `#${item.entry}` : (item.collection ?? t('navigation.item.unnamed')));
    const hasErrors = Object.values(errors).some((error) => error !== undefined);
    const Icon = isEntry ? FileTextIcon : isList ? ListIcon : LinkIcon;
    const id = (part: string) => `${item.key}-${part}`;

    // Why a visitor won't see the item, if they won't.
    let hidden: string | null = null;

    if (isEntry) {
        hidden =
            item.linked === null
                ? t('navigation.item.missing')
                : !item.linked.page
                  ? t('navigation.item.no_page')
                  : !item.linked.published
                    ? t('navigation.item.draft')
                    : null;
    } else if (isList) {
        hidden =
            item.listed === null
                ? t('navigation.item.collection_missing')
                : item.listed.url === null
                  ? t('navigation.item.no_list')
                  : null;
    }

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition, marginLeft: depth * INDENT }}
            className={cn(
                'rounded-lg border bg-card',
                isDragging && 'relative z-10 shadow-lg',
                hasErrors && 'border-destructive',
            )}
        >
            <div className="flex items-center gap-2 px-2 py-2">
                <DragHandle setRef={setActivatorNodeRef} attributes={attributes} listeners={listeners} />

                <button
                    type="button"
                    onClick={onToggle}
                    aria-expanded={open}
                    aria-label={t(open ? 'blueprint.collapse' : 'blueprint.expand')}
                    className="flex min-w-0 flex-1 items-center gap-3 rounded-md px-1 py-1 text-left outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
                >
                    <Icon className="size-4 shrink-0 text-muted-foreground" />
                    <span className="min-w-0 truncate font-medium">{name}</span>
                    <span className="hidden min-w-0 truncate text-sm text-muted-foreground sm:inline">
                        {isEntry ? item.linked?.collection : isList ? item.listed?.url : item.url}
                    </span>
                    {hidden && <Badge variant="secondary">{hidden}</Badge>}
                    <ChevronDownIcon
                        className={cn('ml-auto size-4 shrink-0 text-muted-foreground', open && 'rotate-180')}
                    />
                </button>

                {depth === 1 ? (
                    <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={t('navigation.item.outdent')}
                        title={t('navigation.item.outdent')}
                        onClick={() => onLevel(0)}
                    >
                        <IndentDecreaseIcon />
                    </Button>
                ) : (
                    <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        disabled={!canIndent}
                        aria-label={t('navigation.item.indent')}
                        title={t('navigation.item.indent')}
                        onClick={() => onLevel(1)}
                    >
                        <IndentIncreaseIcon />
                    </Button>
                )}
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={t('navigation.item.remove')}
                    title={t('navigation.item.remove')}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>

            {open && (
                <div className="grid gap-4 border-t p-4 sm:grid-cols-2">
                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t(isLink ? 'navigation.item.link_title' : 'navigation.item.title')}
                            name={id('title')}
                            required={isLink}
                            placeholder={item.linked?.title ?? item.listed?.title}
                            value={item.title}
                            onChange={(event) => onChange({ title: event.target.value })}
                            error={errors.title}
                        />
                        {isEntry && (
                            <p className="text-sm text-muted-foreground">{t('navigation.item.title.description')}</p>
                        )}
                        {isList && (
                            <p className="text-sm text-muted-foreground">
                                {t('navigation.item.title.list_description')}
                            </p>
                        )}
                    </div>
                    {(errors.entry || errors.collection) && (
                        <p className="text-sm text-destructive sm:col-span-2">
                            {message(errors.entry ?? errors.collection)}
                        </p>
                    )}
                    {isLink && (
                        <div className="flex flex-col gap-2">
                            <FormField
                                label={t('navigation.item.url')}
                                name={id('url')}
                                className="font-mono"
                                required
                                placeholder="https://"
                                value={item.url}
                                onChange={(event) => onChange({ url: event.target.value })}
                                error={errors.url}
                            />
                            <p className="text-sm text-muted-foreground">{t('navigation.item.url.description')}</p>
                        </div>
                    )}
                    <div className="flex h-10 items-center gap-3 sm:col-span-2">
                        <Switch
                            id={id('new_tab')}
                            checked={item.new_tab}
                            onCheckedChange={(checked) => onChange({ new_tab: checked })}
                        />
                        <Label htmlFor={id('new_tab')}>{t('navigation.item.new_tab')}</Label>
                    </div>
                </div>
            )}
        </li>
    );
}

interface Option {
    id: number;
    title: string;
    published: boolean;
}

interface AddProps {
    collections: Target[];
    onAddEntry: (id: number, linked: Linked) => void;
    onAddList: (collection: string, listed: Listed) => void;
    onAddLink: () => void;
}

/** Adds items: an entry found by its title, a collection's overview page, or a link to write by hand. */
function AddItem({ collections, onAddEntry, onAddList, onAddLink }: AddProps) {
    const { t } = useTranslation();
    // Collections whose entries have pages come first, because only those show up in a menu.
    const targets = [...collections].sort((a, b) => Number(b.page) - Number(a.page));
    const [collection, setCollection] = useState(targets[0]?.handle ?? '');
    const [term, setTerm] = useState('');
    const [results, setResults] = useState<Option[] | null>(null);
    const target = targets.find((other) => other.handle === collection);
    const searching = results !== null;

    useEffect(() => {
        if (!searching || !collection) {
            return;
        }

        let current = true;
        const query = new URLSearchParams(term.trim() ? { search: term.trim() } : {});
        const pending = setTimeout(() => {
            void fetch(`/admin/collections/${collection}/entry-options?${query}`, { headers: jsonHeaders() })
                .then((response) => (response.ok ? (response.json() as Promise<Option[]>) : []))
                .then((options) => {
                    if (current) {
                        setResults(options);
                    }
                });
        }, 200);

        return () => {
            current = false;
            clearTimeout(pending);
        };
    }, [collection, term, searching]);

    return (
        <div className="flex flex-col gap-3">
            <h3 className="text-sm font-medium">{t('navigation.add')}</h3>
            <div className="flex flex-wrap items-start gap-3">
                {targets.length > 0 && (
                    <>
                        <div className="flex flex-col gap-2">
                            <Label htmlFor="add-collection" className="sr-only">
                                {t('navigation.add.collection')}
                            </Label>
                            <NativeSelect
                                id="add-collection"
                                value={collection}
                                onChange={(event) => setCollection(event.target.value)}
                            >
                                {targets.map((other) => (
                                    <NativeSelectOption key={other.handle} value={other.handle}>
                                        {other.title}
                                    </NativeSelectOption>
                                ))}
                            </NativeSelect>
                        </div>
                        <div className="relative min-w-56 flex-1">
                            <Label htmlFor="add-entry" className="sr-only">
                                {t('navigation.add.entry')}
                            </Label>
                            <Input
                                id="add-entry"
                                type="search"
                                autoComplete="off"
                                placeholder={t('navigation.add.entry')}
                                value={term}
                                onFocus={() => setResults(results ?? [])}
                                onBlur={() => setResults(null)}
                                onChange={(event) => setTerm(event.target.value)}
                            />
                            {results !== null && (
                                <ul className="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-lg border bg-popover p-1 text-sm shadow-md">
                                    {target?.list_url && (
                                        <li>
                                            <button
                                                type="button"
                                                onMouseDown={(event) => event.preventDefault()}
                                                onClick={() =>
                                                    onAddList(target.handle, {
                                                        title: target.title,
                                                        url: target.list_url,
                                                    })
                                                }
                                                className="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left outline-none hover:bg-muted focus-visible:bg-muted"
                                            >
                                                <ListIcon className="size-4 shrink-0 text-muted-foreground" />
                                                <span className="min-w-0 flex-1 truncate">
                                                    {t('navigation.add.list', { title: target.title })}
                                                </span>
                                                <span className="font-mono text-muted-foreground">
                                                    {target.list_url}
                                                </span>
                                            </button>
                                        </li>
                                    )}
                                    {results.length === 0 && (
                                        <li className="px-3 py-2 text-muted-foreground">{t('entries.link.empty')}</li>
                                    )}
                                    {results.map((option) => (
                                        <li key={option.id}>
                                            <button
                                                type="button"
                                                // The click must land before the input's blur closes the list.
                                                onMouseDown={(event) => event.preventDefault()}
                                                onClick={() => {
                                                    onAddEntry(option.id, {
                                                        title: option.title,
                                                        published: option.published,
                                                        collection: target?.title ?? null,
                                                        page: target?.page ?? false,
                                                    });
                                                    setTerm('');
                                                }}
                                                className="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left outline-none hover:bg-muted focus-visible:bg-muted"
                                            >
                                                <span className="min-w-0 flex-1 truncate">{option.title}</span>
                                                {!option.published && (
                                                    <Badge variant="secondary">{t('entries.draft')}</Badge>
                                                )}
                                            </button>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </div>
                    </>
                )}
                <Button type="button" variant="outline" onClick={onAddLink}>
                    <PlusIcon />
                    {t('navigation.add.link')}
                </Button>
            </div>
            {target && !target.page && (
                <p className="text-sm text-muted-foreground">{t('navigation.add.no_page', { title: target.title })}</p>
            )}
        </div>
    );
}
