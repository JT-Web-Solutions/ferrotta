import { usePage } from '@inertiajs/react';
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
    rectSortingStrategy,
    SortableContext,
    sortableKeyboardCoordinates,
    useSortable,
    verticalListSortingStrategy,
} from '@dnd-kit/sortable';
import { CSS } from '@dnd-kit/utilities';
import { ChevronDownIcon, GripVerticalIcon, PlusIcon, Trash2Icon, XIcon } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { FormField } from '@/components/form-field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import {
    type FieldPurpose,
    fieldType,
    fieldTypesFor,
    notInGroups,
    toHandle,
    widthClasses,
    widths,
    withOptions,
} from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { BlueprintField, FieldCondition, FieldType, Locale, Texts } from '@/types';
import { cn } from 'cn';

export interface EditorOption {
    key: string;
    value: string;
    label: Texts;
}

/** A kind of block while it's being edited. */
export interface EditorSet {
    key: string;
    handle: string;
    label: Texts;
    fields: EditorField[];
    /** Kinds that aren't saved yet may still change their handle, which otherwise follows the name. */
    isNew: boolean;
    handleEdited: boolean;
}

/** A field while it's being edited, with what the editor itself needs to know about it. */
export interface EditorField extends Omit<BlueprintField, 'options' | 'fields' | 'sets'> {
    /** Identifies the row while it's dragged and edited; never sent to the server. */
    key: string;
    /** Fields that aren't saved yet may still change their handle, which otherwise follows the label. */
    isNew: boolean;
    handleEdited: boolean;
    options: EditorOption[];
    fields: EditorField[];
    sets: EditorSet[];
}

/** Validation messages keyed by the path below some point, such as `0.handle` below a list of fields. */
export type Errors = Record<string, string | undefined>;

/** The messages below a path, with that path removed from their keys. */
export function errorsBelow(errors: Errors, prefix: string): Errors {
    return Object.fromEntries(
        Object.entries(errors)
            .filter(([path]) => path.startsWith(prefix))
            .map(([path, error]) => [path.slice(prefix.length), error]),
    );
}

export function toEditorField(field: BlueprintField): EditorField {
    return {
        ...field,
        key: crypto.randomUUID(),
        isNew: false,
        handleEdited: true,
        options: field.options.map((option) => ({ ...option, key: crypto.randomUUID() })),
        fields: field.fields.map(toEditorField),
        sets: field.sets.map((set) => ({
            ...set,
            key: crypto.randomUUID(),
            isNew: false,
            handleEdited: true,
            fields: set.fields.map(toEditorField),
        })),
    };
}

function newField(type: FieldType): EditorField {
    const key = crypto.randomUUID();

    return {
        key,
        type,
        // A section stores nothing, so its handle only has to be unique.
        handle: type === 'section' ? `section_${key.slice(0, 8)}` : '',
        label: { en: '', de: '' },
        instructions: { en: '', de: '' },
        required: false,
        options: [],
        width: 100,
        collection: null,
        taxonomy: null,
        max: null,
        fields: [],
        sets: [],
        show_if: null,
        isNew: true,
        handleEdited: type === 'section',
    };
}

export function useSortSensors() {
    return useSensors(
        useSensor(PointerSensor),
        useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
    );
}

interface ListProps {
    fields: EditorField[];
    /** Messages for these fields, keyed from the field's position, such as `0.handle`. */
    errors: Errors;
    locales: Locale[];
    /** The collections an `entries` field can link to. */
    collections: { handle: string; title: string }[];
    /** A group's rows can't hold groups or sections of their own. */
    nested?: boolean;
    /** Whether the fields hold content or are the questions of a form, which has its own kinds of field. */
    purpose?: FieldPurpose;
    /** The fields of a form's earlier pages, whose answers these fields can depend on. */
    before?: EditorField[];
    emptyText: string;
    onChange: (fields: EditorField[]) => void;
    /** Called when fields change places, because messages are tied to positions. */
    onReorder: () => void;
    /** Extra settings for each field, such as the tab it's on. */
    renderExtra?: (field: EditorField) => ReactNode;
}

/** A list of fields that are reordered by dragging, with the choice of field types to add below it. */
export function BlueprintFields({
    fields,
    errors,
    locales,
    collections,
    nested = false,
    purpose = 'content',
    before = [],
    emptyText,
    onChange,
    onReorder,
    renderExtra,
}: ListProps) {
    const { t } = useTranslation();
    const [open, setOpen] = useState<string | null>(null);
    const sensors = useSortSensors();
    const offered = fieldTypesFor(purpose);
    const types = nested ? offered.filter((type) => !notInGroups.includes(type.type)) : offered;

    function move({ active, over }: DragEndEvent) {
        if (over && active.id !== over.id) {
            const from = fields.findIndex((field) => field.key === active.id);
            const to = fields.findIndex((field) => field.key === over.id);

            onReorder();
            onChange(arrayMove(fields, from, to));
        }
    }

    function add(type: FieldType) {
        const field = newField(type);

        onChange([...fields, field]);
        setOpen(field.key);
    }

    return (
        <div className="flex flex-col gap-6">
            {fields.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-8 text-center text-sm text-muted-foreground">
                    {emptyText}
                </p>
            ) : (
                <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                    <SortableContext items={fields.map((field) => field.key)} strategy={rectSortingStrategy}>
                        {/* The same grid as the entry form, so the list shows which fields share a line. */}
                        <ul className="grid grid-cols-12 items-start gap-2">
                            {fields.map((field, index) => {
                                const fieldErrors = errorsBelow(errors, `${index}.`);

                                return (
                                    <FieldRow
                                        key={field.key}
                                        field={field}
                                        purpose={purpose}
                                        earlier={[...before, ...fields.slice(0, index)].filter(
                                            (other) => other.type !== 'section' && other.handle !== '',
                                        )}
                                        locales={locales}
                                        collections={collections}
                                        errors={fieldErrors}
                                        open={open === field.key || Object.keys(fieldErrors).length > 0}
                                        onToggle={() => setOpen(open === field.key ? null : field.key)}
                                        onChange={(changed) =>
                                            onChange(fields.map((other) => (other.key === field.key ? changed : other)))
                                        }
                                        onRemove={() => {
                                            onReorder();
                                            onChange(fields.filter((other) => other.key !== field.key));
                                        }}
                                        onReorder={onReorder}
                                        extra={renderExtra?.(field)}
                                    />
                                );
                            })}
                        </ul>
                    </SortableContext>
                </DndContext>
            )}

            <div className="flex flex-col gap-3">
                <div className="flex flex-col gap-1">
                    <h3 className="text-sm font-medium">{t('blueprint.add_field')}</h3>
                    {!nested && <p className="text-sm text-muted-foreground">{t('blueprint.add_field.description')}</p>}
                </div>
                <div className={cn('grid gap-2 sm:grid-cols-2', nested ? 'lg:grid-cols-3' : 'xl:grid-cols-4')}>
                    {types.map((type) => (
                        <button
                            key={type.type}
                            type="button"
                            onClick={() => add(type.type)}
                            className="flex items-start gap-3 rounded-lg border px-3 py-3 text-left transition-colors outline-none hover:bg-muted focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                        >
                            <type.icon className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                            <span className="flex flex-col gap-0.5">
                                <span className="text-sm font-medium">{t(type.name)}</span>
                                {!nested && (
                                    <span className="text-xs text-muted-foreground">{t(type.description)}</span>
                                )}
                            </span>
                        </button>
                    ))}
                </div>
            </div>
        </div>
    );
}

interface RowProps {
    field: EditorField;
    purpose: FieldPurpose;
    /** The questions that come before this one in a form. */
    earlier: EditorField[];
    open: boolean;
    locales: Locale[];
    collections: { handle: string; title: string }[];
    /** Messages for this field, keyed by the path below it, such as `handle` or `options.0.value`. */
    errors: Errors;
    extra?: ReactNode;
    onToggle: () => void;
    onChange: (field: EditorField) => void;
    onRemove: () => void;
    onReorder: () => void;
}

function FieldRow({
    field,
    purpose,
    earlier,
    open,
    locales,
    collections,
    errors,
    extra,
    onToggle,
    onChange,
    onRemove,
    onReorder,
}: RowProps) {
    const { t, locale, message } = useTranslation();
    // The taxonomies a `terms` field can take its terms from, which the page was given.
    const taxonomies = (usePage().props.taxonomies ?? []) as { handle: string; title: string }[];
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: field.key,
    });

    const type = fieldType(field.type);
    const isSection = field.type === 'section';
    const name = field.label[locale] || field.label.en || (isSection ? '' : field.handle) || t('blueprint.unnamed');
    const hasErrors = Object.values(errors).some((error) => error !== undefined);
    const id = (part: string) => `field-${field.key}-${part}`;

    function setLabel(language: Locale, text: string) {
        const label = { ...field.label, [language]: text };
        const followsLabel = field.isNew && !field.handleEdited && language === 'en';

        onChange({ ...field, label, handle: followsLabel ? toHandle(text) : field.handle });
    }

    function setMax(text: string) {
        const max = Number.parseInt(text, 10);

        onChange({ ...field, max: Number.isNaN(max) ? null : max });
    }

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={cn(
                '@container col-span-12 rounded-lg border bg-card',
                // An open field takes the whole line, because its settings need the room.
                !open && widthClasses[field.width],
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
                    <type.icon className="size-4 shrink-0 text-muted-foreground" />
                    <span className="truncate text-sm font-medium">{name}</span>
                    {!isSection && (
                        <span className="hidden truncate font-mono text-xs text-muted-foreground @md:inline">
                            {field.handle}
                        </span>
                    )}
                    <span className="ml-auto flex shrink-0 items-center gap-2">
                        {field.width < 100 && <Badge variant="outline">{field.width} %</Badge>}
                        {field.required && (
                            <Badge variant="outline" className="hidden @lg:inline-flex">
                                {t('blueprint.required')}
                            </Badge>
                        )}
                        <Badge variant="secondary" className="hidden @sm:inline-flex">
                            {t(type.name)}
                        </Badge>
                        <ChevronDownIcon
                            className={cn('size-4 text-muted-foreground transition-transform', open && 'rotate-180')}
                        />
                    </span>
                </button>

                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('blueprint.remove_field')}
                    title={t('blueprint.remove_field')}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>

            {open && (
                <div className="flex flex-col gap-5 border-t px-4 py-5">
                    <div className="grid gap-4 sm:grid-cols-2">
                        {locales.map((language) => (
                            <FormField
                                key={language}
                                label={`${t(isSection ? 'blueprint.heading' : 'blueprint.label')} (${t(`locales.${language}`)})`}
                                name={id(`label-${language}`)}
                                value={field.label[language]}
                                onChange={(event) => setLabel(language, event.target.value)}
                            />
                        ))}
                    </div>

                    {!isSection && (
                        <div className="flex flex-col gap-2">
                            <FormField
                                label={t('blueprint.handle')}
                                name={id('handle')}
                                className="font-mono"
                                value={field.handle}
                                disabled={!field.isNew}
                                onChange={(event) =>
                                    onChange({ ...field, handle: event.target.value, handleEdited: true })
                                }
                                error={errors.handle}
                            />
                            <p className="text-sm text-muted-foreground">
                                {t(field.isNew ? 'blueprint.handle.description' : 'blueprint.handle.locked')}
                            </p>
                        </div>
                    )}

                    <div className="flex flex-col gap-2">
                        <div className="grid gap-4 sm:grid-cols-2">
                            {locales.map((language) => (
                                <FormField
                                    key={language}
                                    label={`${t(isSection ? 'blueprint.section_text' : 'blueprint.instructions')} (${t(`locales.${language}`)})`}
                                    name={id(`instructions-${language}`)}
                                    value={field.instructions[language]}
                                    onChange={(event) =>
                                        onChange({
                                            ...field,
                                            instructions: { ...field.instructions, [language]: event.target.value },
                                        })
                                    }
                                />
                            ))}
                        </div>
                        {!isSection && (
                            <p className="text-sm text-muted-foreground">{t('blueprint.instructions.description')}</p>
                        )}
                    </div>

                    {field.type === 'entries' && (
                        <div className="grid gap-4 sm:grid-cols-2">
                            <div className="flex flex-col gap-2">
                                <Label htmlFor={id('collection')}>{t('blueprint.collection')}</Label>
                                <NativeSelect
                                    id={id('collection')}
                                    className="w-full"
                                    value={field.collection ?? ''}
                                    aria-invalid={errors.collection !== undefined}
                                    onChange={(event) => onChange({ ...field, collection: event.target.value || null })}
                                >
                                    <NativeSelectOption value="">{t('blueprint.collection.choose')}</NativeSelectOption>
                                    {collections.map((collection) => (
                                        <NativeSelectOption key={collection.handle} value={collection.handle}>
                                            {collection.title}
                                        </NativeSelectOption>
                                    ))}
                                </NativeSelect>
                                {errors.collection ? (
                                    <p className="text-sm text-destructive">{message(errors.collection)}</p>
                                ) : (
                                    <p className="text-sm text-muted-foreground">
                                        {t('blueprint.collection.description')}
                                    </p>
                                )}
                            </div>
                            <MaxField
                                id={id('max')}
                                label={t('blueprint.max_entries')}
                                value={field.max}
                                error={errors.max}
                                onChange={setMax}
                            />
                        </div>
                    )}

                    {field.type === 'terms' && (
                        <div className="grid gap-4 sm:grid-cols-2">
                            <div className="flex flex-col gap-2">
                                <Label htmlFor={id('taxonomy')}>{t('blueprint.taxonomy')}</Label>
                                <NativeSelect
                                    id={id('taxonomy')}
                                    className="w-full"
                                    value={field.taxonomy ?? ''}
                                    aria-invalid={errors.taxonomy !== undefined}
                                    onChange={(event) => onChange({ ...field, taxonomy: event.target.value || null })}
                                >
                                    <NativeSelectOption value="">{t('blueprint.taxonomy.choose')}</NativeSelectOption>
                                    {taxonomies.map((taxonomy) => (
                                        <NativeSelectOption key={taxonomy.handle} value={taxonomy.handle}>
                                            {taxonomy.title}
                                        </NativeSelectOption>
                                    ))}
                                </NativeSelect>
                                {errors.taxonomy ? (
                                    <p className="text-sm text-destructive">{message(errors.taxonomy)}</p>
                                ) : (
                                    <p className="text-sm text-muted-foreground">
                                        {t(
                                            taxonomies.length === 0
                                                ? 'blueprint.taxonomy.none'
                                                : 'blueprint.taxonomy.description',
                                        )}
                                    </p>
                                )}
                            </div>
                            <MaxField
                                id={id('max')}
                                label={t('blueprint.max_terms')}
                                value={field.max}
                                error={errors.max}
                                onChange={setMax}
                            />
                        </div>
                    )}

                    {field.type === 'link' && (
                        <div className="flex flex-col gap-2">
                            <Label htmlFor={id('collection')}>{t('blueprint.link_collection')}</Label>
                            <NativeSelect
                                id={id('collection')}
                                className="w-full sm:max-w-sm"
                                value={field.collection ?? ''}
                                aria-invalid={errors.collection !== undefined}
                                onChange={(event) => onChange({ ...field, collection: event.target.value || null })}
                            >
                                <NativeSelectOption value="">{t('blueprint.link_collection.none')}</NativeSelectOption>
                                {collections.map((collection) => (
                                    <NativeSelectOption key={collection.handle} value={collection.handle}>
                                        {collection.title}
                                    </NativeSelectOption>
                                ))}
                            </NativeSelect>
                            <p className="text-sm text-muted-foreground">
                                {t('blueprint.link_collection.description')}
                            </p>
                        </div>
                    )}

                    {(field.type === 'users' || field.type === 'list') && (
                        <MaxField
                            id={id('max')}
                            label={t(field.type === 'users' ? 'blueprint.max_users' : 'blueprint.max_items')}
                            value={field.max}
                            error={errors.max}
                            onChange={setMax}
                        />
                    )}

                    {(field.type === 'images' || field.type === 'files') && (
                        <MaxField
                            id={id('max')}
                            label={t('blueprint.max_files')}
                            value={field.max}
                            error={errors.max}
                            onChange={setMax}
                        />
                    )}

                    {field.type === 'group' && (
                        <>
                            <MaxField
                                id={id('max')}
                                label={t('blueprint.max_rows')}
                                value={field.max}
                                error={errors.max}
                                onChange={setMax}
                            />
                            <fieldset className="flex flex-col gap-3 rounded-lg bg-muted/40 p-4">
                                <legend className="float-left mb-3 text-sm font-medium">
                                    {t('blueprint.row_fields')}
                                </legend>
                                <div className="clear-both">
                                    <BlueprintFields
                                        nested
                                        fields={field.fields}
                                        errors={errorsBelow(errors, 'fields.')}
                                        locales={locales}
                                        collections={collections}
                                        emptyText={t('blueprint.row_fields.empty')}
                                        onChange={(fields) => onChange({ ...field, fields })}
                                        onReorder={onReorder}
                                    />
                                </div>
                                {errors.fields && <p className="text-sm text-destructive">{message(errors.fields)}</p>}
                            </fieldset>
                        </>
                    )}

                    {field.type === 'blocks' && (
                        <>
                            <MaxField
                                id={id('max')}
                                label={t('blueprint.max_blocks')}
                                value={field.max}
                                error={errors.max}
                                onChange={setMax}
                            />
                            <SetsEditor
                                sets={field.sets}
                                errors={errorsBelow(errors, 'sets.')}
                                listError={errors.sets}
                                locales={locales}
                                collections={collections}
                                onChange={(sets) => onChange({ ...field, sets })}
                                onReorder={onReorder}
                            />
                        </>
                    )}

                    {withOptions.includes(field.type) && (
                        <OptionsEditor
                            options={field.options}
                            errors={errorsBelow(errors, 'options.')}
                            listError={errors.options}
                            locales={locales}
                            idPrefix={id('option')}
                            onChange={(options) => onChange({ ...field, options })}
                            onReorder={onReorder}
                        />
                    )}

                    {!isSection && (
                        <div className="grid gap-5 sm:grid-cols-2">
                            <div className="flex flex-col gap-2">
                                <Label htmlFor={id('width')}>{t('blueprint.width')}</Label>
                                <NativeSelect
                                    id={id('width')}
                                    value={field.width}
                                    onChange={(event) => onChange({ ...field, width: Number(event.target.value) })}
                                >
                                    {widths.map((width) => (
                                        <NativeSelectOption key={width} value={width}>
                                            {width} %
                                        </NativeSelectOption>
                                    ))}
                                </NativeSelect>
                                <p className="text-sm text-muted-foreground">{t('blueprint.width.description')}</p>
                            </div>

                            {(field.type !== 'toggle' || purpose === 'form') && (
                                <div className="flex flex-col gap-2">
                                    <div className="flex h-10 items-center gap-3 sm:mt-6">
                                        <Switch
                                            id={id('required')}
                                            checked={field.required}
                                            onCheckedChange={(required) => onChange({ ...field, required })}
                                        />
                                        <Label htmlFor={id('required')}>{t('blueprint.required')}</Label>
                                    </div>
                                    <p className="text-sm text-muted-foreground">
                                        {t(
                                            purpose === 'form'
                                                ? 'blueprint.required.in_forms'
                                                : 'blueprint.required.description',
                                        )}
                                    </p>
                                </div>
                            )}
                        </div>
                    )}

                    {purpose === 'form' && (earlier.length > 0 || field.show_if) && (
                        <ConditionEditor
                            idPrefix={id('show-if')}
                            condition={field.show_if}
                            earlier={earlier}
                            errors={errorsBelow(errors, 'show_if.')}
                            onChange={(show_if) => onChange({ ...field, show_if })}
                        />
                    )}

                    {extra}
                </div>
            )}
        </li>
    );
}

interface ConditionProps {
    idPrefix: string;
    condition: FieldCondition | null;
    /** The questions whose answers the field can depend on. */
    earlier: EditorField[];
    errors: Errors;
    onChange: (condition: FieldCondition | null) => void;
}

/** The answer to an earlier question that a form's field waits for before it shows. */
function ConditionEditor({ idPrefix, condition, earlier, errors, onChange }: ConditionProps) {
    const { t, locale, message } = useTranslation();
    const decides = earlier.find((field) => field.handle === condition?.field);
    // A box is either ticked or not, so there is nothing to compare its answer with.
    const comparisons: FieldCondition['is'][] =
        decides?.type === 'toggle' ? ['filled', 'empty'] : ['equal', 'different', 'filled', 'empty'];
    const compares = condition?.is === 'equal' || condition?.is === 'different';

    function choose(handle: string) {
        const field = earlier.find((other) => other.handle === handle);

        onChange(
            handle === '' ? null : { field: handle, is: field?.type === 'toggle' ? 'filled' : 'equal', value: '' },
        );
    }

    return (
        <div className="flex flex-col gap-2">
            <div className="grid gap-4 sm:grid-cols-3">
                <div className="flex flex-col gap-2">
                    <Label htmlFor={`${idPrefix}-field`}>{t('blueprint.show_if')}</Label>
                    <NativeSelect
                        id={`${idPrefix}-field`}
                        className="w-full"
                        value={condition?.field ?? ''}
                        aria-invalid={errors.field !== undefined}
                        onChange={(event) => choose(event.target.value)}
                    >
                        <NativeSelectOption value="">{t('blueprint.show_if.always')}</NativeSelectOption>
                        {earlier.map((field) => (
                            <NativeSelectOption key={field.key} value={field.handle}>
                                {t('blueprint.show_if.when', {
                                    field: field.label[locale] || field.label.en || field.handle,
                                })}
                            </NativeSelectOption>
                        ))}
                        {condition && !decides && (
                            <NativeSelectOption value={condition.field}>
                                {t('blueprint.show_if.when', { field: condition.field })}
                            </NativeSelectOption>
                        )}
                    </NativeSelect>
                    {errors.field && <p className="text-sm text-destructive">{message(errors.field)}</p>}
                </div>

                {condition && (
                    <div className="flex flex-col gap-2">
                        <Label htmlFor={`${idPrefix}-is`}>{t('blueprint.show_if.is')}</Label>
                        <NativeSelect
                            id={`${idPrefix}-is`}
                            className="w-full"
                            value={condition.is}
                            aria-invalid={errors.is !== undefined}
                            onChange={(event) =>
                                onChange({ ...condition, is: event.target.value as FieldCondition['is'] })
                            }
                        >
                            {comparisons.map((comparison) => (
                                <NativeSelectOption key={comparison} value={comparison}>
                                    {t(`blueprint.show_if.${comparison}`)}
                                </NativeSelectOption>
                            ))}
                        </NativeSelect>
                    </div>
                )}

                {condition && compares && (
                    <div className="flex flex-col gap-2">
                        {decides && decides.options.length > 0 ? (
                            <>
                                <Label htmlFor={`${idPrefix}-value`}>{t('blueprint.show_if.value')}</Label>
                                <NativeSelect
                                    id={`${idPrefix}-value`}
                                    className="w-full"
                                    value={condition.value ?? ''}
                                    aria-invalid={errors.value !== undefined}
                                    onChange={(event) => onChange({ ...condition, value: event.target.value })}
                                >
                                    <NativeSelectOption value="">{t('blueprint.show_if.choose')}</NativeSelectOption>
                                    {decides.options.map((option) => (
                                        <NativeSelectOption key={option.key} value={option.value}>
                                            {option.label[locale] || option.label.en || option.value}
                                        </NativeSelectOption>
                                    ))}
                                </NativeSelect>
                                {errors.value && <p className="text-sm text-destructive">{message(errors.value)}</p>}
                            </>
                        ) : (
                            <FormField
                                label={t('blueprint.show_if.value')}
                                name={`${idPrefix}-value`}
                                value={condition.value ?? ''}
                                onChange={(event) => onChange({ ...condition, value: event.target.value })}
                                error={errors.value}
                            />
                        )}
                    </div>
                )}
            </div>
            <p className="text-sm text-muted-foreground">{t('blueprint.show_if.description')}</p>
        </div>
    );
}

function MaxField({
    id,
    label,
    value,
    error,
    onChange,
}: {
    id: string;
    label: string;
    value: number | null;
    error?: string;
    onChange: (text: string) => void;
}) {
    const { t } = useTranslation();

    return (
        <div className="flex flex-col gap-2">
            <FormField
                label={label}
                name={id}
                type="number"
                min={1}
                className="max-w-32"
                value={value ?? ''}
                onChange={(event) => onChange(event.target.value)}
                error={error}
            />
            <p className="text-sm text-muted-foreground">{t('blueprint.max.description')}</p>
        </div>
    );
}

export function DragHandle({
    setRef,
    attributes,
    listeners,
}: {
    setRef: (element: HTMLElement | null) => void;
    attributes: ReturnType<typeof useSortable>['attributes'];
    listeners: ReturnType<typeof useSortable>['listeners'];
}) {
    const { t } = useTranslation();

    return (
        <button
            type="button"
            ref={setRef}
            aria-label={t('blueprint.reorder')}
            title={t('blueprint.reorder')}
            className="flex size-8 shrink-0 cursor-grab touch-none items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 active:cursor-grabbing"
            {...attributes}
            {...listeners}
        >
            <GripVerticalIcon className="size-4" />
        </button>
    );
}

interface SetsProps {
    sets: EditorSet[];
    /** Messages for the kinds, keyed from the kind's position, such as `0.handle`. */
    errors: Errors;
    listError?: string;
    locales: Locale[];
    collections: { handle: string; title: string }[];
    onChange: (sets: EditorSet[]) => void;
    onReorder: () => void;
}

/** The kinds of block a blocks field offers, each with its own fields; reordered by dragging. */
function SetsEditor({ sets, errors, listError, locales, collections, onChange, onReorder }: SetsProps) {
    const { t, message } = useTranslation();
    const [open, setOpen] = useState<string | null>(null);
    const sensors = useSortSensors();

    function move({ active, over }: DragEndEvent) {
        if (over && active.id !== over.id) {
            const from = sets.findIndex((set) => set.key === active.id);
            const to = sets.findIndex((set) => set.key === over.id);

            onReorder();
            onChange(arrayMove(sets, from, to));
        }
    }

    function add() {
        const key = crypto.randomUUID();

        onChange([
            ...sets,
            { key, handle: '', label: { en: '', de: '' }, fields: [], isNew: true, handleEdited: false },
        ]);
        setOpen(key);
    }

    return (
        <fieldset className="flex flex-col gap-3 rounded-lg bg-muted/40 p-4">
            <legend className="float-left mb-1 text-sm font-medium">{t('blueprint.sets')}</legend>
            <p className="clear-both text-sm text-muted-foreground">{t('blueprint.sets.description')}</p>

            {sets.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-8 text-center text-sm text-muted-foreground">
                    {t('blueprint.sets.empty')}
                </p>
            ) : (
                <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                    <SortableContext items={sets.map((set) => set.key)} strategy={verticalListSortingStrategy}>
                        <ul className="flex flex-col gap-2">
                            {sets.map((set, index) => {
                                const setErrors = errorsBelow(errors, `${index}.`);

                                return (
                                    <SetRow
                                        key={set.key}
                                        set={set}
                                        locales={locales}
                                        collections={collections}
                                        errors={setErrors}
                                        open={open === set.key || Object.keys(setErrors).length > 0}
                                        onToggle={() => setOpen(open === set.key ? null : set.key)}
                                        onChange={(changed) =>
                                            onChange(sets.map((other) => (other.key === set.key ? changed : other)))
                                        }
                                        onRemove={() => {
                                            onReorder();
                                            onChange(sets.filter((other) => other.key !== set.key));
                                        }}
                                        onReorder={onReorder}
                                    />
                                );
                            })}
                        </ul>
                    </SortableContext>
                </DndContext>
            )}

            {listError && <p className="text-sm text-destructive">{message(listError)}</p>}

            <div>
                <Button type="button" variant="outline" onClick={add}>
                    <PlusIcon />
                    {t('blueprint.add_set')}
                </Button>
            </div>
        </fieldset>
    );
}

function SetRow({
    set,
    open,
    locales,
    collections,
    errors,
    onToggle,
    onChange,
    onRemove,
    onReorder,
}: {
    set: EditorSet;
    open: boolean;
    locales: Locale[];
    collections: { handle: string; title: string }[];
    /** Messages for this kind, keyed by the path below it, such as `handle` or `fields.0.handle`. */
    errors: Errors;
    onToggle: () => void;
    onChange: (set: EditorSet) => void;
    onRemove: () => void;
    onReorder: () => void;
}) {
    const { t, locale } = useTranslation();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: set.key,
    });

    const name = set.label[locale] || set.label.en || set.handle || t('blueprint.set.unnamed');
    const hasErrors = Object.values(errors).some((error) => error !== undefined);
    const id = (part: string) => `set-${set.key}-${part}`;

    function setLabel(language: Locale, text: string) {
        const label = { ...set.label, [language]: text };
        const followsLabel = set.isNew && !set.handleEdited && language === 'en';

        onChange({ ...set, label, handle: followsLabel ? toHandle(text) : set.handle });
    }

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={cn(
                '@container rounded-lg border bg-card',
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
                    <span className="truncate text-sm font-medium">{name}</span>
                    <span className="hidden truncate font-mono text-xs text-muted-foreground @md:inline">
                        {set.handle}
                    </span>
                    <span className="ml-auto flex shrink-0 items-center gap-2">
                        <Badge variant="secondary" className="hidden @sm:inline-flex">
                            {t('blueprint.set.fields', { count: set.fields.length })}
                        </Badge>
                        <ChevronDownIcon
                            className={cn('size-4 text-muted-foreground transition-transform', open && 'rotate-180')}
                        />
                    </span>
                </button>

                <Button
                    type="button"
                    variant="ghost"
                    size="icon-sm"
                    aria-label={t('blueprint.set.remove')}
                    title={t('blueprint.set.remove')}
                    onClick={onRemove}
                >
                    <Trash2Icon />
                </Button>
            </div>

            {open && (
                <div className="flex flex-col gap-5 border-t px-4 py-5">
                    <div className="grid gap-4 sm:grid-cols-2">
                        {locales.map((language) => (
                            <FormField
                                key={language}
                                label={`${t('blueprint.set.name')} (${t(`locales.${language}`)})`}
                                name={id(`label-${language}`)}
                                value={set.label[language]}
                                onChange={(event) => setLabel(language, event.target.value)}
                            />
                        ))}
                    </div>

                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('blueprint.handle')}
                            name={id('handle')}
                            className="font-mono"
                            value={set.handle}
                            disabled={!set.isNew}
                            onChange={(event) => onChange({ ...set, handle: event.target.value, handleEdited: true })}
                            error={errors.handle}
                        />
                        <p className="text-sm text-muted-foreground">
                            {t(set.isNew ? 'blueprint.set.handle.description' : 'blueprint.set.handle.locked')}
                        </p>
                    </div>

                    <div className="flex flex-col gap-3">
                        <h4 className="text-sm font-medium">{t('blueprint.set.block_fields')}</h4>
                        <BlueprintFields
                            nested
                            fields={set.fields}
                            errors={errorsBelow(errors, 'fields.')}
                            locales={locales}
                            collections={collections}
                            emptyText={t('blueprint.set.block_fields.empty')}
                            onChange={(fields) => onChange({ ...set, fields })}
                            onReorder={onReorder}
                        />
                    </div>
                </div>
            )}
        </li>
    );
}

interface OptionsProps {
    options: EditorOption[];
    /** Messages for the options, keyed from the option's position, such as `0.value`. */
    errors: Errors;
    listError?: string;
    locales: Locale[];
    idPrefix: string;
    onChange: (options: EditorOption[]) => void;
    onReorder: () => void;
}

/** The choices of a select field, reordered by dragging. */
function OptionsEditor({ options, errors, listError, locales, idPrefix, onChange, onReorder }: OptionsProps) {
    const { t, message } = useTranslation();
    const sensors = useSortSensors();

    function move({ active, over }: DragEndEvent) {
        if (over && active.id !== over.id) {
            const from = options.findIndex((option) => option.key === active.id);
            const to = options.findIndex((option) => option.key === over.id);

            onReorder();
            onChange(arrayMove(options, from, to));
        }
    }

    return (
        <fieldset className="flex flex-col gap-3">
            <legend className="mb-3 text-sm font-medium">{t('blueprint.options')}</legend>

            <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={move}>
                <SortableContext items={options.map((option) => option.key)} strategy={verticalListSortingStrategy}>
                    <ul className="flex flex-col gap-3">
                        {options.map((option, index) => (
                            <OptionRow
                                key={option.key}
                                option={option}
                                locales={locales}
                                idPrefix={`${idPrefix}-${option.key}`}
                                valueError={errors[`${index}.value`]}
                                onChange={(changed) =>
                                    onChange(options.map((other) => (other.key === option.key ? changed : other)))
                                }
                                onRemove={() => {
                                    onReorder();
                                    onChange(options.filter((other) => other.key !== option.key));
                                }}
                            />
                        ))}
                    </ul>
                </SortableContext>
            </DndContext>

            {listError && <p className="text-sm text-destructive">{message(listError)}</p>}

            <div>
                <Button
                    type="button"
                    variant="outline"
                    onClick={() =>
                        onChange([...options, { key: crypto.randomUUID(), value: '', label: { en: '', de: '' } }])
                    }
                >
                    <PlusIcon />
                    {t('blueprint.add_option')}
                </Button>
            </div>
        </fieldset>
    );
}

function OptionRow({
    option,
    locales,
    idPrefix,
    valueError,
    onChange,
    onRemove,
}: {
    option: EditorOption;
    locales: Locale[];
    idPrefix: string;
    valueError?: string;
    onChange: (option: EditorOption) => void;
    onRemove: () => void;
}) {
    const { t } = useTranslation();
    const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
        id: option.key,
    });

    return (
        <li
            ref={setNodeRef}
            style={{ transform: CSS.Translate.toString(transform), transition }}
            className={cn('flex items-start gap-2 rounded-lg bg-card', isDragging && 'relative z-10 shadow-lg')}
        >
            <div className="mt-7">
                <DragHandle setRef={setActivatorNodeRef} attributes={attributes} listeners={listeners} />
            </div>
            <div className="grid flex-1 gap-3 sm:grid-cols-3">
                <FormField
                    label={t('blueprint.option.value')}
                    name={`${idPrefix}-value`}
                    className="font-mono"
                    value={option.value}
                    onChange={(event) => onChange({ ...option, value: event.target.value })}
                    error={valueError}
                />
                {locales.map((language) => (
                    <FormField
                        key={language}
                        label={`${t('blueprint.option.label')} (${t(`locales.${language}`)})`}
                        name={`${idPrefix}-label-${language}`}
                        value={option.label[language]}
                        onChange={(event) =>
                            onChange({ ...option, label: { ...option.label, [language]: event.target.value } })
                        }
                    />
                ))}
            </div>
            <Button
                type="button"
                variant="ghost"
                size="icon"
                className="mt-7"
                aria-label={t('blueprint.option.remove')}
                title={t('blueprint.option.remove')}
                onClick={onRemove}
            >
                <XIcon />
            </Button>
        </li>
    );
}
