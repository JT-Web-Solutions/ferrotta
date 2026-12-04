import { useEffect, useMemo, useState } from 'react';

import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { compare, type Part } from '@/lib/diff';
import { jsonHeaders } from '@/lib/http';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { EntryVersions, Field, FieldValue } from '@/types';
import { cn } from 'cn';

/** What an entry held at one point of its history. */
interface Revision {
    id: number;
    title: string;
    slug: string;
    template: string | null;
    data: Record<string, FieldValue>;
}

interface Props {
    /** The address of the entry in the admin, which its versions are read from. */
    entryUrl: string;
    history: EntryVersions['history'];
    /** The collection's fields, which name what changed. */
    fields: Field[];
    /** The version to look at, or nothing while the comparison is closed. */
    version: number | null;
    onClose: () => void;
}

/** A field's value as text people can read and compare. */
function readable(value: FieldValue | undefined, field?: Field): string {
    if (value === null || value === undefined || value === '') {
        return '';
    }

    if (typeof value === 'string') {
        // Rich text is compared by what it says, not by its tags.
        if (field?.type === 'richtext') {
            return new DOMParser()
                .parseFromString(value.replaceAll(/<\/(p|h\d|li|blockquote)>/g, '$&\n'), 'text/html')
                .body.innerText.trim();
        }

        return value;
    }

    if (typeof value === 'boolean' || typeof value === 'number') {
        return String(value);
    }

    return JSON.stringify(value, null, 2);
}

/** Two versions of an entry side by side, with what differs between them marked. */
export function VersionComparison({ entryUrl, history, fields, version, onClose }: Props) {
    const { t, locale } = useTranslation();
    const dates = useMemo(() => new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }), [locale]);
    const [older, setOlder] = useState<number | null>(null);
    const [newer, setNewer] = useState<number | null>(null);
    const [loaded, setLoaded] = useState<Record<number, Revision>>({});
    const [failed, setFailed] = useState(false);

    // A version is first compared with the one before it, which shows what it changed.
    useEffect(() => {
        if (version === null) {
            return;
        }

        const index = history.findIndex((other) => other.id === version);

        setNewer(version);
        setOlder(history[index + 1]?.id ?? version);
    }, [version, history]);

    useEffect(() => {
        for (const id of [older, newer]) {
            if (id === null || loaded[id]) {
                continue;
            }

            fetch(`${entryUrl}/revisions/${id}`, { headers: jsonHeaders() })
                .then((response) => (response.ok ? (response.json() as Promise<Revision>) : Promise.reject()))
                .then((revision) => setLoaded((before) => ({ ...before, [revision.id]: revision })))
                .catch(() => setFailed(true));
        }
    }, [older, newer, loaded, entryUrl]);

    const [before, after] = [older !== null ? loaded[older] : undefined, newer !== null ? loaded[newer] : undefined];
    const label = (entry: EntryVersions['history'][number]) =>
        `${t(`entries.history.${entry.event}` as TranslationKey)} · ${dates.format(new Date(entry.at))} · ${entry.by}`;

    const rows = useMemo(() => {
        if (!before || !after) {
            return [];
        }

        const named: { label: string; before: string; after: string }[] = [
            { label: t('entries.title'), before: before.title, after: after.title },
            { label: t('entries.slug'), before: before.slug, after: after.slug },
            { label: t('entries.template'), before: before.template ?? '', after: after.template ?? '' },
            ...fields.map((field) => ({
                label: field.label,
                before: readable(before.data[field.handle], field),
                after: readable(after.data[field.handle], field),
            })),
        ];

        return named
            .filter((row) => row.before !== row.after)
            .map((row) => ({ label: row.label, ...compare(row.before, row.after) }));
    }, [before, after, fields, t]);

    const side = (parts: Part[], added: boolean) => (
        <div className="min-w-0 rounded-md border bg-card p-3 text-sm break-words whitespace-pre-wrap">
            {parts.length === 0 ? (
                <span className="text-muted-foreground">{t('entries.versions.compare.empty')}</span>
            ) : (
                parts.map((part, index) =>
                    part.changed ? (
                        <mark
                            // oxlint-disable-next-line react/no-array-index-key
                            key={index}
                            className={cn(
                                'rounded-sm px-0.5 text-foreground',
                                added
                                    ? 'bg-emerald-200 dark:bg-emerald-900'
                                    : 'bg-red-200 line-through decoration-red-500/60 dark:bg-red-900',
                            )}
                        >
                            {part.text}
                        </mark>
                    ) : (
                        // oxlint-disable-next-line react/no-array-index-key
                        <span key={index}>{part.text}</span>
                    ),
                )
            )}
        </div>
    );

    const choice = (chosen: number | null, choose: (id: number) => void, name: string) => (
        <NativeSelect
            className="w-full"
            aria-label={name}
            value={chosen ?? ''}
            onChange={(event) => choose(Number(event.target.value))}
        >
            {history.map((entry) => (
                <NativeSelectOption key={entry.id} value={entry.id}>
                    {label(entry)}
                </NativeSelectOption>
            ))}
        </NativeSelect>
    );

    return (
        <Sheet open={version !== null} onOpenChange={(open) => !open && onClose()}>
            <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-4xl">
                <SheetHeader>
                    <SheetTitle>{t('entries.versions.compare.title')}</SheetTitle>
                    <SheetDescription>{t('entries.versions.compare.description')}</SheetDescription>
                </SheetHeader>
                <div className="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 pb-6">
                    <div className="grid grid-cols-2 gap-4">
                        {choice(older, setOlder, t('entries.versions.compare.older'))}
                        {choice(newer, setNewer, t('entries.versions.compare.newer'))}
                    </div>
                    {failed ? (
                        <p role="alert" className="text-sm text-destructive">
                            {t('entries.versions.compare.failed')}
                        </p>
                    ) : !before || !after ? (
                        <p className="text-sm text-muted-foreground">{t('entries.versions.compare.loading')}</p>
                    ) : rows.length === 0 ? (
                        <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                            {t('entries.versions.compare.same')}
                        </p>
                    ) : (
                        rows.map((row) => (
                            <section key={row.label} className="flex flex-col gap-2">
                                <h3 className="text-sm font-medium">{row.label}</h3>
                                <div className="grid grid-cols-2 gap-4">
                                    {side(row.before, false)}
                                    {side(row.after, true)}
                                </div>
                            </section>
                        ))
                    )}
                </div>
            </SheetContent>
        </Sheet>
    );
}
