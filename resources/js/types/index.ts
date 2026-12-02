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
