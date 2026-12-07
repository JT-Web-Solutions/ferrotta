import {
    closestCenter,
    DndContext,
    type DragEndEvent,
    KeyboardSensor,
    PointerSensor,
    useSensor,
    useSensors,
} from '@dnd-kit/core';
import {
    arrayMove,
    SortableContext,
    sortableKeyboardCoordinates,
    useSortable,
    verticalListSortingStrategy,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { ChevronDownIcon, GripVerticalIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import React, { useState } from 'react';

import { AssetsField } from '@/components/assets-field';
import { EntriesPicker } from '@/components/entries-picker';
import { ImageField } from '@/components/image-field';
import { LinkField } from '@/components/link-field';
import { ListField } from '@/components/list-field';
import { MarkdownEditor } from '@/components/markdown-editor';
import { RichtextEditor } from '@/components/richtext-editor';
import { TableField } from '@/components/table-field';
import { TermsPicker } from '@/components/terms-picker';
import { TextGenerator } from '@/components/text-generator';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { UsersPicker } from '@/components/users-picker';
import { emptyValue, widthClasses } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { BlockSet, Field, FieldRow, FieldValue } from '@/types';
import { cn } from 'cn';

interface Props {
    field: Field;
    /** Where the value sits in the submitted data, such as `data.body`, which is also where its errors arrive. */
    path: string;
    value: FieldValue | undefined;
    /** Every validation message of the form, keyed by path. */
    errors: Record<string, string | undefined>;
    onChange: (value: FieldValue) => void;
}

/** Fields laid out on a twelve-column grid, so that narrower fields sit side by side. */
export function FieldGrid({
    fields,
    path,
    values,
    errors,
    onChange,
    inheritance,
}: {
    fields: Field[];
    path: string;
    values: Record<string, FieldValue | undefined>;
    errors: Record<string, string | undefined>;
    onChange: (handle: string, value: FieldValue) => void;
    /** Set for an entry that takes values over from another one: which fields have their own. */
    inheritance?: Inheritance;
}) {
    const { t } = useTranslation();

    return (
        <div className="grid grid-cols-12 gap-x-4 gap-y-5">
            {fields.map((field) => {
                const inherits = inheritance !== undefined && field.type !== 'section';
                const own = inherits && inheritance.own.includes(field.handle);

                return (
                    <div
                        key={field.handle}
                        className={cn('col-span-12 flex flex-col gap-2', widthClasses[field.width])}
                    >
                        {/* A value that's taken over is shown, but can't be changed until the field gets its own. */}
                        <div
                            // Going back to the value that's taken over starts the control afresh with it.
                            key={own ? 'own' : 'inherited'}
                            inert={inherits && !own}
                            className={cn(inherits && !own && 'opacity-60')}
                        >
                            <EntryField
                                field={field}
                                path={`${path}.${field.handle}`}
                                value={values[field.handle]}
                                errors={errors}
                                onChange={(value) => onChange(field.handle, value)}
                            />
                        </div>
                        {inherits && (
                            <p className="flex flex-wrap items-center gap-x-2 text-xs text-muted-foreground">
                                {t(own ? 'entries.inheritance.own' : 'entries.inheritance.inherited')}
                                <button
                                    type="button"
                                    className="font-medium text-foreground underline underline-offset-4 outline-none hover:no-underline focus-visible:ring-3 focus-visible:ring-ring/50"
                                    onClick={() => inheritance.onChange(field.handle, !own)}
                                >
                                    {t(own ? 'entries.inheritance.reset' : 'entries.inheritance.change')}
                                </button>
                            </p>
                        )}
                    </div>
                );
            })}
        </div>
    );
}

/** Which fields of an entry have a value of their own, where the others take one over. */
export interface Inheritance {
    /** The handles of the fields with their own value. */
    own: string[];
    /** Gives a field its own value, or goes back to the one it takes over. */
    onChange: (handle: string, own: boolean) => void;
}

/** One field of a collection, drawn with the control that fits its type. */
export function EntryField({ field, path, value, errors, onChange }: Props) {
    const { t, message } = useTranslation();
    const id = path.replaceAll('.', '-');
    const hintId = `${id}-hint`;
    const errorId = `${id}-error`;
    const error = errors[path];
    const hint = field.instructions;
    const text = typeof value === 'string' ? value : typeof value === 'number' ? String(value) : '';
    const [written, setWritten] = useState(0);

    if (field.type === 'section') {
        return (
            <div className="flex flex-col gap-1 border-b pt-3 pb-3">
                <h3 className="text-base font-semibold">{field.label}</h3>
                {hint && <p className="text-sm text-muted-foreground">{hint}</p>}
            </div>
        );
    }

    const describedBy = [hint ? hintId : null, error ? errorId : null].filter(Boolean).join(' ') || undefined;
    const control = {
        id,
        'aria-required': field.required,
        'aria-invalid': error !== undefined,
        'aria-describedby': describedBy,
    };

    return (
        <div className="flex flex-col gap-2">
            <Label htmlFor={id}>
                {field.label}
                {field.required && (
                    <span aria-hidden="true" className="text-destructive">
                        *
                    </span>
                )}
            </Label>

            {/* As tall as an input, so the switch lines up with the controls of the fields beside it. */}
            {field.type === 'toggle' && (
                <div className="flex h-10 items-center">
                    <Switch
                        id={id}
                        checked={value === true}
                        onCheckedChange={onChange}
                        aria-describedby={describedBy}
                    />
                </div>
            )}
            {field.type === 'text' && (
                <div className="flex gap-2">
                    <Input {...control} value={text} onChange={(event) => onChange(event.target.value)} />
                    <TextGenerator kind="text" field={field.label} current={text} onApply={onChange} />
                </div>
            )}
            {field.type === 'date' && (
                <Input
                    {...control}
                    type="date"
                    className="w-fit"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'email' && (
                <Input
                    {...control}
                    type="email"
                    autoComplete="off"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'phone' && (
                <Input
                    {...control}
                    type="tel"
                    autoComplete="off"
                    className="max-w-72"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'time' && (
                <Input
                    {...control}
                    type="time"
                    className="w-fit"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'video' && (
                <Input
                    {...control}
                    inputMode="url"
                    placeholder="https://"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'color' && (
                <div className="flex items-center gap-2">
                    {/* The browser's own picker, next to the value for those who know it. */}
                    <input
                        type="color"
                        aria-label={t('fields.color.pick')}
                        className="size-10 shrink-0 cursor-pointer rounded-md border bg-transparent p-1"
                        value={/^#[0-9a-f]{6}$/i.test(text) ? text : '#000000'}
                        onChange={(event) => onChange(event.target.value)}
                    />
                    <Input
                        {...control}
                        className="max-w-32 font-mono"
                        placeholder="#rrggbb"
                        value={text}
                        onChange={(event) => onChange(event.target.value)}
                    />
                </div>
            )}
            {field.type === 'code' && (
                <Textarea
                    {...control}
                    spellCheck={false}
                    className="min-h-40 font-mono text-sm"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'radio' && (
                <div role="radiogroup" aria-describedby={describedBy} className="flex flex-col gap-2">
                    {field.options.map((option, position) => (
                        <label key={option.value} className="flex items-center gap-2 text-sm">
                            <input
                                id={position === 0 ? id : undefined}
                                type="radio"
                                name={id}
                                className="size-4 accent-primary"
                                checked={text === option.value}
                                // Clicking the chosen option again takes the choice back, unless one is needed.
                                onClick={() => !field.required && text === option.value && onChange('')}
                                onChange={() => onChange(option.value)}
                            />
                            {option.label}
                        </label>
                    ))}
                </div>
            )}
            {field.type === 'checkboxes' && (
                <div role="group" aria-describedby={describedBy} className="flex flex-col gap-2">
                    {field.options.map((option, position) => {
                        const chosen = Array.isArray(value) ? (value as string[]) : [];

                        return (
                            <label key={option.value} className="flex items-center gap-2 text-sm">
                                <Checkbox
                                    id={position === 0 ? id : undefined}
                                    checked={chosen.includes(option.value)}
                                    onCheckedChange={(checked) =>
                                        onChange(
                                            checked
                                                ? [...chosen, option.value]
                                                : chosen.filter((other) => other !== option.value),
                                        )
                                    }
                                />
                                {option.label}
                            </label>
                        );
                    })}
                </div>
            )}
            {field.type === 'link' && (
                <LinkField
                    id={id}
                    collection={field.collection}
                    value={text}
                    invalid={error !== undefined}
                    describedBy={describedBy}
                    onChange={onChange}
                />
            )}
            {field.type === 'users' && (
                <UsersPicker
                    id={id}
                    max={field.max}
                    value={Array.isArray(value) ? (value as number[]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'list' && (
                <ListField
                    id={id}
                    max={field.max}
                    value={Array.isArray(value) ? (value as string[]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'table' && (
                <TableField
                    id={id}
                    value={Array.isArray(value) ? (value as string[][]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'textarea' && (
                <div className="flex items-start gap-2">
                    <Textarea {...control} value={text} onChange={(event) => onChange(event.target.value)} />
                    <TextGenerator kind="textarea" field={field.label} current={text} onApply={onChange} />
                </div>
            )}
            {field.type === 'number' && (
                <Input
                    {...control}
                    inputMode="decimal"
                    className="max-w-48"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                />
            )}
            {field.type === 'markdown' && (
                <MarkdownEditor
                    id={id}
                    value={text}
                    invalid={error !== undefined}
                    describedBy={describedBy}
                    onChange={onChange}
                    tools={
                        <TextGenerator kind="markdown" field={field.label} current={text} onApply={onChange} toolbar />
                    }
                />
            )}
            {field.type === 'richtext' && (
                <RichtextEditor
                    // The editor reads its text once, so a text that's written for it starts it afresh.
                    key={written}
                    id={id}
                    value={text}
                    invalid={error !== undefined}
                    describedBy={describedBy}
                    onChange={onChange}
                    tools={
                        <TextGenerator
                            kind="richtext"
                            field={field.label}
                            current={text}
                            onApply={(html) => {
                                onChange(html);
                                setWritten(written + 1);
                            }}
                            toolbar
                        />
                    }
                />
            )}
            {(field.type === 'select' || field.type === 'form') && (
                <NativeSelect
                    {...control}
                    className="w-full"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                >
                    {!field.required && <NativeSelectOption value="">{t('entries.no_selection')}</NativeSelectOption>}
                    {field.required && text === '' && <NativeSelectOption value="" disabled />}
                    {field.options.map((option) => (
                        <NativeSelectOption key={option.value} value={option.value}>
                            {option.label}
                        </NativeSelectOption>
                    ))}
                </NativeSelect>
            )}
            {field.type === 'image' && (
                <ImageField
                    id={id}
                    value={typeof value === 'number' || typeof value === 'string' ? value : null}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {(field.type === 'images' || field.type === 'files') && (
                <AssetsField
                    id={id}
                    picturesOnly={field.type === 'images'}
                    max={field.max}
                    value={Array.isArray(value) ? (value as number[]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'entries' && field.collection && (
                <EntriesPicker
                    id={id}
                    collection={field.collection}
                    max={field.max}
                    value={Array.isArray(value) ? (value as number[]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'terms' && field.taxonomy && (
                <TermsPicker
                    id={id}
                    taxonomy={field.taxonomy}
                    max={field.max}
                    value={Array.isArray(value) ? (value as number[]) : []}
                    invalid={error !== undefined}
                    onChange={onChange}
                />
            )}
            {field.type === 'group' && (
                <GroupField
                    field={field}
                    path={path}
                    rows={Array.isArray(value) ? (value as FieldRow[]) : []}
                    errors={errors}
                    onChange={onChange}
                />
            )}
            {field.type === 'blocks' && (
                <BlocksField
                    field={field}
                    path={path}
                    blocks={Array.isArray(value) ? (value as FieldRow[]) : []}
                    errors={errors}
                    onChange={onChange}
                />
            )}

            {hint && (
                <p id={hintId} className="text-sm text-muted-foreground">
                    {hint}
                </p>
            )}
            {error && (
                <p id={errorId} className="text-sm text-destructive">
                    {message(error)}
                </p>
            )}
        </div>
    );
}

interface GroupProps {
    field: Field;
    path: string;
    rows: FieldRow[];
    errors: Record<string, string | undefined>;
    onChange: (rows: FieldRow[]) => void;
}

/** Rows that each hold the group's fields; rows are added, removed, and reordered by dragging. */
function GroupField({ field, path, rows, errors, onChange }: GroupProps) {
    const { t } = useTranslation();
    const sensors = useSensors(
        useSensor(PointerSensor),
        useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
    );

    const [keys, setKeys] = useRowKeys(rows.length);

    const full = field.max !== null && rows.length >= field.max;

    function move({ active, over }: DragEndEvent) {
        if (over && active.id !== over.id) {
            const from = keys.indexOf(String(active.id));
            const to = keys.indexOf(String(over.id));

            setKeys(arrayMove(keys, from, to));
            onChange(arrayMove(rows, from, to));
        }
    }

    function remove(index: number) {
        setKeys(keys.filter((_, other) => other !== index));
        onChange(rows.filter((_, other) => other !== index));
    }

    function add() {
        setKeys([...keys, crypto.randomUUID()]);
        onChange([...rows, Object.fromEntries(field.fields.map((inner) => [inner.handle, emptyValue(inner)]))]);
    }

    return (
        <div className="flex flex-col gap-3">
            {rows.length === 0 ? (
                <p className="rounded-lg border border-dashed px-4 py-5 text-center text-sm text-muted-foreground">
                    {t('entries.rows.empty')}
                </p>
            ) : (
                <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                    <SortableContext items={keys} strategy={verticalListSortingStrategy}>
                        <ul className="flex flex-col gap-3">
                            {rows.map((row, index) => (
                                <SortableRow
                                    key={keys[index] ?? index}
                                    sortKey={keys[index] ?? String(index)}
                                    title={t('entries.rows.row', { number: index + 1 })}
                                    removeLabel={t('entries.rows.remove')}
                                    onRemove={() => remove(index)}
                                >
                                    <FieldGrid
                                        fields={field.fields}
                                        path={`${path}.${index}`}
                                        values={row}
                                        errors={errors}
                                        onChange={(handle, value) =>
                                            onChange(
                                                rows.map((other, position) =>
                                                    position === index ? { ...other, [handle]: value } : other,
                                                ),
                                            )
                                        }
                                    />
                                </SortableRow>
                            ))}
                        </ul>
                    </SortableContext>
                </DndContext>
            )}

            {!full && (
                <div>
                    <Button type="button" variant="outline" onClick={add}>
                        <PlusIcon />
                        {t('entries.rows.add')}
                    </Button>
                </div>
            )}
        </div>
    );
}

/** Rows and blocks have no identity of their own, so each gets a key for as long as the form is open. */
function useRowKeys(count: number) {
    const [keys, setKeys] = useState<string[]>(() => Array.from({ length: count }, () => crypto.randomUUID()));

    if (keys.length !== count) {
        setKeys(Array.from({ length: count }, (_, index) => keys[index] ?? crypto.randomUUID()));
    }

    return [keys, setKeys] as const;
}

interface BlocksProps {
    field: Field;
    path: string;
    blocks: FieldRow[];
    errors: Record<string, string | undefined>;
    onChange: (blocks: FieldRow[]) => void;
}

/** Blocks of the kinds the field offers; blocks are added, removed, folded away, and reordered by dragging. */
function BlocksField({ field, path, blocks, errors, onChange }: BlocksProps) {
    const { t } = useTranslation();
    const sensors = useSensors(
        useSensor(PointerSensor),
        useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
    );
    const [keys, setKeys] = useRowKeys(blocks.length);
    const [folded, setFolded] = useState<string[]>([]);

    const full = field.max !== null && blocks.length >= field.max;

    function move({ active, over }: DragEndEvent) {
        if (over && active.id !== over.id) {
            const from = keys.indexOf(String(active.id));
            const to = keys.indexOf(String(over.id));

            setKeys(arrayMove(keys, from, to));
            onChange(arrayMove(blocks, from, to));
        }
    }

    function remove(index: number) {
        setKeys(keys.filter((_, other) => other !== index));
        onChange(blocks.filter((_, other) => other !== index));
    }

    function add(set: BlockSet) {
        setKeys([...keys, crypto.randomUUID()]);
        onChange([
            ...blocks,
            { ...Object.fromEntries(set.fields.map((inner) => [inner.handle, emptyValue(inner)])), type: set.handle },
        ]);
    }

    function toggle(key: string) {
        setFolded(folded.includes(key) ? folded.filter((other) => other !== key) : [...folded, key]);
    }

    return (
        <div className="flex flex-col gap-3">
            {blocks.length === 0 ? (
                <p className="rounded-lg border border-dashed px-4 py-5 text-center text-sm text-muted-foreground">
                    {t('entries.blocks.empty')}
                </p>
            ) : (
                <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                    <SortableContext items={keys} strategy={verticalListSortingStrategy}>
                        <ul className="flex flex-col gap-3">
                            {blocks.map((block, index) => {
                                const key = keys[index] ?? String(index);
                                const set = field.sets.find((set) => set.handle === block.type);
                                const blockPath = `${path}.${index}`;
                                // A block with a problem stays open, so the message can be seen.
                                const hasErrors = Object.entries(errors).some(
                                    ([at, error]) => error !== undefined && at.startsWith(`${blockPath}.`),
                                );

                                return (
                                    <SortableRow
                                        key={key}
                                        sortKey={key}
                                        title={set?.label ?? t('entries.blocks.unknown')}
                                        removeLabel={t('entries.blocks.remove')}
                                        folded={folded.includes(key) && !hasErrors}
                                        onToggle={set && set.fields.length > 0 ? () => toggle(key) : undefined}
                                        onRemove={() => remove(index)}
                                    >
                                        {set === undefined && (
                                            <p className="text-sm text-muted-foreground">
                                                {t('entries.blocks.unknown.description')}
                                            </p>
                                        )}
                                        {set && set.fields.length > 0 && (
                                            <FieldGrid
                                                fields={set.fields}
                                                path={blockPath}
                                                values={block}
                                                errors={errors}
                                                onChange={(handle, value) =>
                                                    onChange(
                                                        blocks.map((other, position) =>
                                                            position === index ? { ...other, [handle]: value } : other,
                                                        ),
                                                    )
                                                }
                                            />
                                        )}
                                    </SortableRow>
                                );
                            })}
                        </ul>
                    </SortableContext>
                </DndContext>
            )}

            {!full && (
                <div>
                    {field.sets.length === 1 ? (
                        <Button type="button" variant="outline" onClick={() => add(field.sets[0])}>
                            <PlusIcon />
                            {t('entries.blocks.add_one', { name: field.sets[0].label })}
                        </Button>
                    ) : (
                        <DropdownMenu>
                            <DropdownMenuTrigger render={<Button type="button" variant="outline" />}>
                                <PlusIcon />
                                {t('entries.blocks.add')}
                                <ChevronDownIcon />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="start">
                                {field.sets.map((set) => (
                                    <DropdownMenuItem key={set.handle} onClick={() => add(set)}>
                                        {set.label}
                                    </DropdownMenuItem>
                                ))}
                            </DropdownMenuContent>
                        </DropdownMenu>
                    )}
                </div>
            )}
        </div>
    );
}

/** A row of a group or a block, with a handle to drag it by, its name, and a button to remove it. */
function SortableRow({
    sortKey,
    title,
    removeLabel,
    folded = false,
    onToggle,
    onRemove,
    children,
}: {
    sortKey: string;
    title: string;
    removeLabel: string;
    folded?: boolean;
    /** Folds the row's fields away or shows them again; a row without it is always open. */
    onToggle?: () => void;
    onRemove: () => void;
    children: React.ReactNode;
}) {
    const { t } = useTranslation();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: sortKey,
    });
    const hasBody = !folded && React.Children.toArray(children).length > 0;

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={cn('rounded-lg border bg-card', isDragging && 'relative z-10 shadow-lg')}
        >
            <div className={cn('flex items-center gap-2 px-2 py-1.5', hasBody && 'border-b')}>
                <button
                    type="button"
                    ref={setActivatorNodeRef}
                    aria-label={t('blueprint.reorder')}
                    title={t('blueprint.reorder')}
                    className="flex size-8 cursor-grab touch-none items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 active:cursor-grabbing"
                    {...attributes}
                    {...listeners}
                >
                    <GripVerticalIcon className="size-4" />
                </button>
                {onToggle ? (
                    <button
                        type="button"
                        onClick={onToggle}
                        aria-expanded={!folded}
                        className="flex min-w-0 flex-1 items-center gap-2 rounded-md px-1 py-1 text-left text-sm font-medium outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
                    >
                        <span className="truncate">{title}</span>
                        <ChevronDownIcon
                            className={cn('size-4 text-muted-foreground transition-transform', !folded && 'rotate-180')}
                        />
                    </button>
                ) : (
                    <span className="text-sm font-medium text-muted-foreground">{title}</span>
                )}
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    className="ml-auto"
                    aria-label={removeLabel}
                    title={removeLabel}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>
            {hasBody && <div className="p-4">{children}</div>}
        </li>
    );
}
