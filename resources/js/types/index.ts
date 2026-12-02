export type Locale = 'en' | 'de';

/** Props that `HandleInertiaRequests::share` adds to every page. */
export interface SharedProps {
    [key: string]: unknown;
    name: string;
    status: string | null;
    locale: Locale;
    locales: Locale[];
    auth: { user: { name: string; email: string } | null };
}

export type FieldType =
    | 'text'
    | 'textarea'
    | 'markdown'
    | 'richtext'
    | 'number'
    | 'toggle'
    | 'date'
    | 'select'
    | 'entries'
    | 'image'
    | 'group'
    | 'section';

/** A collection's field, with its texts already in the admin's language. */
export interface Field {
    handle: string;
    type: FieldType;
    label: string;
    instructions: string | null;
    required: boolean;
    options: { value: string; label: string }[];
    /** The share of the form's width, in percent. */
    width: number;
    /** The collection an `entries` field links to. */
    collection: string | null;
    /** The most entries or rows the field may hold. */
    max: number | null;
    /** The fields of each row of a `group` field. */
    fields: Field[];
}

export interface Collection {
    handle: string;
    title: string;
    /** Where the entries' pages live on the site, such as `/blog/{slug}`, if they have any. */
    route: string | null;
    /** The page on the site that lists the entries, such as `/blog`, if the collection has one. */
    list_url: string | null;
    /** The pages of the entry form. A form with a single page has one tab without a title. */
    tabs: { title: string; fields: Field[] }[];
}

/** One text per language of the admin. */
export type Texts = Record<Locale, string>;

/** A field as the blueprint editor edits it, with every text in every language. */
export interface BlueprintField {
    handle: string;
    type: FieldType;
    label: Texts;
    instructions: Texts;
    required: boolean;
    options: { value: string; label: Texts }[];
    width: number;
    collection: string | null;
    max: number | null;
    fields: BlueprintField[];
}

export interface Blueprint {
    handle: string;
    title: Texts;
    /** Where the entries' pages live on the site, such as `/blog/{slug}`. */
    route: string | null;
    /** Whether the site lists the entries at the address's folder, such as `/blog`. */
    list: boolean;
    tabs: { title: Texts; fields: BlueprintField[] }[];
}

/** One row of a `group` field: the values of its fields. */
export interface FieldRow {
    [handle: string]: FieldValue;
}

export type FieldValue = string | boolean | number | null | number[] | FieldRow[];

export interface Entry {
    id: number;
    title: string;
    slug: string;
    published: boolean;
    /** When the entry went live, or when it will while it's still unpublished. */
    publish_at: string | null;
    /** The template of the entry's page, when it isn't the one its collection uses. */
    template: string | null;
    data: Record<string, FieldValue>;
    updated_at: string;
}

/** A file in the asset library. */
export interface Asset {
    id: number;
    name: string;
    /** The file's place on the public disk, which an image field stores. */
    path: string;
    url: string;
    mime: string;
    /** The size in bytes. */
    size: number;
    /** Whether the file is a picture that can be shown. */
    image: boolean;
    /** What a picture shows, for visitors who can't see it. */
    alt: string;
    created_at: string;
}

export interface Paginator<T> {
    data: T[];
    from: number | null;
    to: number | null;
    total: number;
    last_page: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}
