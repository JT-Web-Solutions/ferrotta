import {
    AlignLeftIcon,
    BlocksIcon,
    CalendarIcon,
    HeadingIcon,
    ImageIcon,
    Link2Icon,
    Rows3Icon,
    FileCodeIcon,
    FilesIcon,
    ImagesIcon,
    HashIcon,
    ListIcon,
    type LucideIcon,
    PilcrowIcon,
    ToggleLeftIcon,
    TypeIcon,
} from 'lucide-react';

import type { TranslationKey } from '@/lib/i18n';
import type { Field, FieldType, FieldValue } from '@/types';

/** The kinds of field a collection can have, in the order the blueprint editor offers them. */
export const fieldTypes: { type: FieldType; icon: LucideIcon; name: TranslationKey; description: TranslationKey }[] = [
    { type: 'text', icon: TypeIcon, name: 'fieldtypes.text', description: 'fieldtypes.text.description' },
    {
        type: 'textarea',
        icon: AlignLeftIcon,
        name: 'fieldtypes.textarea',
        description: 'fieldtypes.textarea.description',
    },
    {
        type: 'richtext',
        icon: PilcrowIcon,
        name: 'fieldtypes.richtext',
        description: 'fieldtypes.richtext.description',
    },
    {
        type: 'markdown',
        icon: FileCodeIcon,
        name: 'fieldtypes.markdown',
        description: 'fieldtypes.markdown.description',
    },
    { type: 'number', icon: HashIcon, name: 'fieldtypes.number', description: 'fieldtypes.number.description' },
    { type: 'toggle', icon: ToggleLeftIcon, name: 'fieldtypes.toggle', description: 'fieldtypes.toggle.description' },
    { type: 'date', icon: CalendarIcon, name: 'fieldtypes.date', description: 'fieldtypes.date.description' },
    { type: 'select', icon: ListIcon, name: 'fieldtypes.select', description: 'fieldtypes.select.description' },
    { type: 'entries', icon: Link2Icon, name: 'fieldtypes.entries', description: 'fieldtypes.entries.description' },
    { type: 'image', icon: ImageIcon, name: 'fieldtypes.image', description: 'fieldtypes.image.description' },
    { type: 'images', icon: ImagesIcon, name: 'fieldtypes.images', description: 'fieldtypes.images.description' },
    { type: 'files', icon: FilesIcon, name: 'fieldtypes.files', description: 'fieldtypes.files.description' },
    { type: 'group', icon: Rows3Icon, name: 'fieldtypes.group', description: 'fieldtypes.group.description' },
    { type: 'blocks', icon: BlocksIcon, name: 'fieldtypes.blocks', description: 'fieldtypes.blocks.description' },
    { type: 'section', icon: HeadingIcon, name: 'fieldtypes.section', description: 'fieldtypes.section.description' },
];

/** The types that neither a group's rows nor a block can contain. */
export const notInGroups: FieldType[] = ['group', 'blocks', 'section'];

/** The shares of the form's width a field may take, in percent. */
export const widths = [25, 33, 50, 66, 75, 100];

/** The grid columns, out of twelve, that each width takes on screens wide enough for columns. */
export const widthClasses: Record<number, string> = {
    25: 'sm:col-span-3',
    33: 'sm:col-span-4',
    50: 'sm:col-span-6',
    66: 'sm:col-span-8',
    75: 'sm:col-span-9',
    100: 'sm:col-span-12',
};

export function fieldType(type: FieldType) {
    return fieldTypes.find((candidate) => candidate.type === type) ?? fieldTypes[0];
}

/** Turns a name into a handle: lowercase ASCII, with every other run of characters as one separator. */
export function toHandle(text: string, separator: '_' | '-' = '_') {
    return text
        .replaceAll('ß', 'ss')
        .normalize('NFKD')
        .replace(/[̀-ͯ]/g, '')
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, separator)
        .replace(/^[_-]+|[_-]+$/g, '');
}

/** What a field holds before anyone fills it in. */
export function emptyValue(field: Pick<Field, 'type'>): FieldValue {
    if (field.type === 'toggle') {
        return false;
    }

    if (field.type === 'image') {
        return null;
    }

    return ['entries', 'images', 'files', 'group', 'blocks'].includes(field.type) ? [] : '';
}
