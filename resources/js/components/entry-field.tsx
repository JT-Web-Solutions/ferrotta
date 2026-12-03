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
import { GripVerticalIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { AssetsField } from '@/components/assets-field';
import { EntriesPicker } from '@/components/entries-picker';
import { ImageField } from '@/components/image-field';
import { MarkdownEditor } from '@/components/markdown-editor';
import { RichtextEditor } from '@/components/richtext-editor';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { emptyValue, widthClasses } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { Field, FieldRow, FieldValue } from '@/types';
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
                <Input {...control} value={text} onChange={(event) => onChange(event.target.value)} />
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
            {field.type === 'textarea' && (
                <Textarea {...control} value={text} onChange={(event) => onChange(event.target.value)} />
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
                />
            )}
            {field.type === 'richtext' && (
                <RichtextEditor
                    id={id}
                    value={text}
                    invalid={error !== undefined}
                    describedBy={describedBy}
                    onChange={onChange}
                />
            )}
            {field.type === 'select' && (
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
            {field.type === 'group' && (
                <GroupField
                    field={field}
                    path={path}
                    rows={Array.isArray(value) ? (value as FieldRow[]) : []}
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

    // Rows have no identity of their own, so each gets a key for as long as the form is open.
    const [keys, setKeys] = useState<string[]>(() => rows.map(() => crypto.randomUUID()));

    if (keys.length !== rows.length) {
        setKeys(rows.map((_, index) => keys[index] ?? crypto.randomUUID()));
    }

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
                                <GroupRow
                                    key={keys[index] ?? index}
                                    sortKey={keys[index] ?? String(index)}
                                    number={index + 1}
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
                                </GroupRow>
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

function GroupRow({
    sortKey,
    number,
    onRemove,
    children,
}: {
    sortKey: string;
    number: number;
    onRemove: () => void;
    children: React.ReactNode;
}) {
    const { t } = useTranslation();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: sortKey,
    });

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={cn('rounded-lg border bg-card', isDragging && 'relative z-10 shadow-lg')}
        >
            <div className="flex items-center gap-2 border-b px-2 py-1.5">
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
                <span className="text-sm font-medium text-muted-foreground">{t('entries.rows.row', { number })}</span>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    className="ml-auto"
                    aria-label={t('entries.rows.remove')}
                    title={t('entries.rows.remove')}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>
            <div className="p-4">{children}</div>
        </li>
    );
}
