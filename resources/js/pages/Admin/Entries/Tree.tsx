import { closestCenter, DndContext, type DragEndEvent } from '@dnd-kit/core';
import { SortableContext, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { Head, Link, router } from '@inertiajs/react';
import { ArrowLeftIcon, HomeIcon, IndentDecreaseIcon, IndentIncreaseIcon, PencilIcon, PlusIcon } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { DragHandle, useSortSensors } from '@/components/blueprint-fields';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { useViewOnly } from '@/lib/view-only';
import type { Collection } from '@/types';
import { cn } from 'cn';

/** How far a page is moved to the right for every page above it, in pixels. */
const INDENT = 28;

/** A page in the tree, which is kept as a flat list where `depth` says what's below what. */
interface Item {
    id: number;
    title: string;
    slug: string;
    depth: number;
    published: boolean;
    /** The home page, which stays at the top and has no pages below it. */
    fixed: boolean;
}

interface Props {
    collection: Collection;
    items: Item[];
}

/** How many rows a page takes with everything below it. */
function blockLength(items: Item[], index: number) {
    const next = items.slice(index + 1).findIndex((item) => item.depth <= items[index].depth);

    return next === -1 ? items.length - index : next + 1;
}

/** Makes a list a tree again: no page is more than one level below the page before it. */
function tidy(items: Item[]) {
    const tidied: Item[] = [];

    for (const item of items) {
        const before = tidied.at(-1);
        const deepest = before ? (before.fixed ? before.depth : before.depth + 1) : 0;

        tidied.push({ ...item, depth: item.fixed ? 0 : Math.min(item.depth, deepest) });
    }

    return tidied;
}

/** The page each page is below, read from the levels. */
function withParents(items: Item[]) {
    const above: number[] = [];

    return items.map((item) => {
        above.length = item.depth;
        const parent = above.at(-1) ?? null;

        above.push(item.id);

        return { id: item.id, parent };
    });
}

export default function Tree({ collection, items: saved }: Props) {
    const { t } = useTranslation();
    const viewOnly = !useCan()(`entries:${collection.handle}`);
    const sensors = useSortSensors();
    const [items, setItems] = useState(saved);
    const [changed, setChanged] = useState(false);
    const [processing, setProcessing] = useState(false);
    const entriesUrl = `/admin/collections/${collection.handle}/entries`;

    function change(next: Item[]) {
        setItems(tidy(next));
        setChanged(true);
    }

    // A page moves together with the pages below it.
    function move({ active, over }: DragEndEvent) {
        if (!over || active.id === over.id) {
            return;
        }

        const from = items.findIndex((item) => item.id === active.id);
        const length = blockLength(items, from);
        const block = items.slice(from, from + length);
        const rest = [...items.slice(0, from), ...items.slice(from + length)];
        const target = rest.findIndex((item) => item.id === over.id);

        // Dropped on one of its own pages, the block stays where it is.
        if (target === -1) {
            return;
        }

        const down = items.findIndex((item) => item.id === over.id) > from;
        const at = down ? target + blockLength(rest, target) : target;
        // The block takes the level of the place it lands on.
        const shift = (down ? rest[target].depth : (rest[target]?.depth ?? 0)) - block[0].depth;

        change([
            ...rest.slice(0, at),
            ...block.map((item) => ({ ...item, depth: item.depth + shift })),
            ...rest.slice(at),
        ]);
    }

    function level(index: number, by: 1 | -1) {
        const length = blockLength(items, index);

        change(
            items.map((item, position) =>
                position >= index && position < index + length ? { ...item, depth: item.depth + by } : item,
            ),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();

        router.put(
            `/admin/collections/${collection.handle}/tree`,
            { items: withParents(items) },
            {
                preserveScroll: true,
                onStart: () => setProcessing(true),
                onFinish: () => setProcessing(false),
                onSuccess: () => setChanged(false),
            },
        );
    }

    return (
        <AdminLayout title={collection.title} viewOnly={viewOnly}>
            <Head title={t('entries.tree.title')} />

            <form onSubmit={submit} data-save className="flex flex-col gap-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div className="flex flex-col gap-1">
                        <h2 className="text-2xl font-semibold tracking-tight">{t('entries.tree.title')}</h2>
                        <p className="max-w-2xl text-sm text-muted-foreground">{t('entries.tree.description')}</p>
                    </div>
                    <div className="flex flex-wrap items-center gap-3">
                        <Button variant="outline" nativeButton={false} render={<Link href={entriesUrl} />}>
                            <ArrowLeftIcon />
                            {t('entries.tree.back')}
                        </Button>
                        <Button type="submit" disabled={processing || !changed}>
                            {t('common.save')}
                            <ShortcutHint shortcut="s" />
                        </Button>
                    </div>
                </div>

                {items.length === 0 ? (
                    <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                        {t('entries.empty')}
                    </p>
                ) : (
                    <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                        <SortableContext items={items.map((item) => item.id)} strategy={verticalListSortingStrategy}>
                            <ul className="flex max-w-4xl flex-col gap-2">
                                {items.map((item, index) => {
                                    const before = items[index - 1];

                                    return (
                                        <Row
                                            key={item.id}
                                            item={item}
                                            entriesUrl={entriesUrl}
                                            canIndent={
                                                !item.fixed &&
                                                before !== undefined &&
                                                !before.fixed &&
                                                before.depth >= item.depth
                                            }
                                            onLevel={(by) => level(index, by)}
                                        />
                                    );
                                })}
                            </ul>
                        </SortableContext>
                    </DndContext>
                )}

                {changed && <p className="text-sm text-muted-foreground">{t('entries.tree.unsaved')}</p>}
            </form>
        </AdminLayout>
    );
}

interface RowProps {
    item: Item;
    entriesUrl: string;
    canIndent: boolean;
    onLevel: (by: 1 | -1) => void;
}

function Row({ item, entriesUrl, canIndent, onLevel }: RowProps) {
    const { t } = useTranslation();
    const viewOnly = useViewOnly();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: item.id,
    });

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition, marginLeft: item.depth * INDENT }}
            className={cn(
                'flex items-center gap-2 rounded-lg border bg-card px-2 py-2',
                isDragging && 'relative z-10 shadow-lg',
            )}
        >
            <DragHandle setRef={setActivatorNodeRef} attributes={attributes} listeners={listeners} />

            {item.fixed && <HomeIcon className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
            <span className="min-w-0 truncate font-medium">{item.title}</span>
            <span className="hidden min-w-0 truncate font-mono text-sm text-muted-foreground sm:inline">
                {item.slug}
            </span>
            {!item.published && <Badge variant="warning">{t('entries.draft')}</Badge>}

            <div className="ml-auto flex shrink-0 items-center gap-1">
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    disabled={item.depth === 0}
                    aria-label={t('entries.tree.outdent')}
                    title={t('entries.tree.outdent')}
                    onClick={() => onLevel(-1)}
                >
                    <IndentDecreaseIcon />
                </Button>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    disabled={!canIndent}
                    aria-label={t('entries.tree.indent')}
                    title={t('entries.tree.indent')}
                    onClick={() => onLevel(1)}
                >
                    <IndentIncreaseIcon />
                </Button>
                {!item.fixed && !viewOnly && (
                    <Button
                        variant="ghost"
                        size="icon"
                        nativeButton={false}
                        aria-label={t('entries.tree.add_below')}
                        title={t('entries.tree.add_below')}
                        render={<Link href={`${entriesUrl}/create?parent=${item.id}`} />}
                    >
                        <PlusIcon />
                    </Button>
                )}
                <Button
                    variant="ghost"
                    size="icon"
                    nativeButton={false}
                    aria-label={t('navigation.edit')}
                    title={t('navigation.edit')}
                    render={<Link href={`${entriesUrl}/${item.id}/edit`} />}
                >
                    <PencilIcon />
                </Button>
            </div>
        </li>
    );
}
