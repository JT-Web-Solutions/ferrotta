import { usePage } from '@inertiajs/react';

import type { Locale, SharedProps } from '@/types';

import de from '../../lang/de.json';
import en from '../../lang/en.json';

export type TranslationKey = keyof typeof en;

type Dictionary = Record<TranslationKey, string>;

// Typing every locale as a full dictionary makes a missing translation a type error.
const dictionaries: Record<Locale, Dictionary> = { en, de };

/** Translates a server message outside of a component, where there is no page to read the locale from. */
export function translateMessage(locale: Locale, text: string) {
    const dictionary = dictionaries[locale] ?? en;

    return text in dictionary ? dictionary[text as TranslationKey] : text;
}

export function useTranslation() {
    const { locale } = usePage<SharedProps>().props;
    const dictionary = dictionaries[locale] ?? en;

    /** Translates a key, replacing `:name` placeholders. */
    const t = (key: TranslationKey, replacements: Record<string, string | number> = {}) =>
        Object.entries(replacements).reduce(
            (text, [name, value]) => text.replaceAll(`:${name}`, String(value)),
            dictionary[key],
        );

    /** Translates a server message that may be a translation key, such as a validation error. */
    const message = (text: string | undefined) =>
        text !== undefined && text in dictionary ? dictionary[text as TranslationKey] : text;

    return { locale, t, message };
}
