export type Locale = 'en' | 'de';

/** Props that `HandleInertiaRequests::share` adds to every page. */
export interface SharedProps {
    [key: string]: unknown;
    name: string;
    /** The version of the CMS itself. */
    version: string;
    status: string | null;
    locale: Locale;
    locales: Locale[];
    /** The largest file the asset library takes, in megabytes. */
    max_upload_mb: number;
    /** The address of the uploaded logo. Without one, the admin shows its name. */
    logo: string | null;
    /** The websites the user's role works on, the default one first where it's among them. */
    websites: Website[];
    /** The handle of the website being worked on. Nothing for a role that works on no website. */
    website: string | null;
    auth: {
        user: User | null;
        /** What the user's role allows, such as `settings` or `entries:blog`. `*` stands for everything. */
        permissions: string[];
        /** Who is really working here, while they are signed in as someone else. */
        impersonator: { name: string } | null;
    };
}

/** One of the websites that share the installation's collections, such as one per language. */
export interface Website {
    handle: string;
    name: string;
    /** The language of the website's pages, such as `de` or `en-GB`. */
    lang: string;
    /** What the addresses of the website's pages start with: nothing, `/en`, or `https://example.fr`. */
    url: string;
}

/** A role a user can be given, by its handle. */
export interface RoleOption {
    handle: string;
    title: string;
}

export interface User {
    id: number;
    name: string;
    email: string;
    /** The handle of the user's role. */
    role: string;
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
    | 'images'
    | 'files'
    | 'group'
    | 'blocks'
    | 'section'
    | 'email'
    | 'phone'
    | 'radio'
    | 'checkboxes'
    | 'rating'
    | 'form'
    | 'upload';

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
    /** The most entries, files, or rows the field may hold. */
    max: number | null;
    /** The fields of each row of a `group` field. */
    fields: Field[];
    /** The kinds of block a `blocks` field offers. */
    sets: BlockSet[];
}

/** A kind of block, such as a quote or a gallery, with the fields a block of that kind holds. */
export interface BlockSet {
    handle: string;
    label: string;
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
    sets: { handle: string; label: Texts; fields: BlueprintField[] }[];
    /** What an earlier answer must be for a form to show the field. Only fields of forms have one. */
    show_if: FieldCondition | null;
}

/** The answer to an earlier question that decides whether a form shows a field. */
export interface FieldCondition {
    /** The handle of the field whose answer decides. */
    field: string;
    is: 'equal' | 'different' | 'filled' | 'empty';
    /** What the answer is compared with. `filled` and `empty` need none. */
    value?: string;
}

export interface Blueprint {
    handle: string;
    title: Texts;
    /** Where the entries' pages live on the site, such as `/blog/{slug}`. A global set has none. */
    route?: string | null;
    /** Whether the site lists the entries at the address's folder, such as `/blog`. */
    list?: boolean;
    tabs: { title: Texts; fields: BlueprintField[] }[];
}

/** A form of the site as its editor edits it: the questions and what happens with the answers. */
export interface FormBlueprint extends Blueprint, FormSettings {}

export interface FormSettings {
    /** What the button that sends the form says. Empty for the usual text. */
    submit: Texts;
    /** What visitors read once their answers were sent. */
    success: Texts;
    /** Where visitors are taken once their answers were sent, instead of reading the message. */
    redirect: string | null;
    /** Whether submissions are kept for the admin to read. */
    store: boolean;
    /** The addresses that are told about every submission, separated by commas. */
    notify: string;
    confirmation: {
        /** The handle of the email field that holds the visitor's address. Without one, no email is sent. */
        field: string | null;
        subject: Texts;
        text: Texts;
    };
    webhook: string | null;
    max_submissions: number | null;
    /** The last day the form takes submissions, such as `2026-12-24`. */
    closes_on: string | null;
    /** Whether visitors pass a CAPTCHA before the form is sent. */
    captcha: boolean;
}

/** A set of values that belong to the whole site, with its fields and what they hold. */
export interface GlobalSet {
    handle: string;
    title: string;
    /** The pages of the form. A form with a single page has one tab without a title. */
    tabs: { title: string; fields: Field[] }[];
    data: Record<string, FieldValue>;
}

/** One row of a `group` field or one block of a `blocks` field: the values of its fields. A block also names its kind under `type`. */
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
    created_at: string;
    /** The handle of the website the entry belongs to. */
    site: string;
    /** The entry of the default website this one was made from, if any. */
    origin_id: number | null;
}

/** A file in the asset library. */
export interface Asset {
    id: number;
    name: string;
    /** The handle of the container that holds the file. */
    container: string;
    /** The folder the file is sorted into, such as `team/2026`. Empty at the container's root. */
    folder: string;
    /** Nothing while the asset's container is missing. */
    url: string | null;
    /** A small copy for lists. Nothing for a file no smaller copy can be made of. */
    thumbnail: string | null;
    /** A picture's size in pixels, where it's known. */
    width: number | null;
    height: number | null;
    /** The focal point, in percent from the top left. */
    focus_x: number;
    focus_y: number;
    /** The part that's shown: its left and top edge, width, and height in the picture's pixels. */
    crop: [number, number, number, number] | null;
    /** Whether the picture can be cropped and resized. */
    croppable: boolean;
    mime: string;
    /** The size in bytes. */
    size: number;
    /** Whether the file is a picture that can be shown. */
    image: boolean;
    video: boolean;
    /** What a picture shows, for visitors who can't see it. */
    alt: string;
    tags: string[];
    created_at: string;
}

/** A place assets are kept in. */
export interface AssetContainer {
    handle: string;
    title: string;
    /** The name of the disk the files live on, such as `public` or `s3`. */
    disk: string;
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
