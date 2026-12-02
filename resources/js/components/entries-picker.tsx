import { XIcon } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/input';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';

interface Option {
    id: number;
    title: string;
    published: boolean;
}

interface Props {
    id: string;
    /** The collection to pick entries from. */
    collection: string;
    /** The most entries that may be linked, or nothing for no limit. */
    max: number | null;
    value: number[];
    invalid?: boolean;
    onChange: (ids: number[]) => void;
}

async function load(collection: string, query: Record<string, string>): Promise<Option[]> {
    const response = await fetch(`/admin/collections/${collection}/entry-options?${new URLSearchParams(query)}`, {
        headers: jsonHeaders(),
    });

    return response.ok ? ((await response.json()) as Option[]) : [];
}

/** Links entries of another collection: search for them, pick them, remove them again. */
export function EntriesPicker({ id, collection, max, value, invalid = false, onChange }: Props) {
    const { t } = useTranslation();
    const [known, setKnown] = useState<Record<number, Option>>({});
    const [term, setTerm] = useState('');
    const [results, setResults] = useState<Option[] | null>(null);
    const full = max !== null && value.length >= max;

    // The entry stores ids only, so the titles of what's already linked are looked up once.
    const [initial] = useState(value);

    useEffect(() => {
        if (initial.length === 0) {
            return;
        }

        let current = true;

        void load(collection, { ids: initial.join(',') }).then((options) => {
            if (current) {
                setKnown((before) => ({
                    ...Object.fromEntries(options.map((option) => [option.id, option])),
                    ...before,
                }));
            }
        });

        return () => {
            current = false;
        };
    }, [collection, initial]);

    useEffect(() => {
        if (results === null) {
            return;
        }

        let current = true;
        const pending = setTimeout(() => {
            void load(collection, term.trim() ? { search: term.trim() } : {}).then((options) => {
                if (current) {
                    setResults(options);
                }
            });
        }, 200);

        return () => {
            current = false;
            clearTimeout(pending);
        };
        // Results are only replaced, never read, so they don't restart the search.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [collection, term, results === null]);

    function add(option: Option) {
        setKnown({ ...known, [option.id]: option });
        onChange([...value, option.id]);
        setTerm('');
    }

    const choices = (results ?? []).filter((option) => !value.includes(option.id));

    return (
        <div className="flex flex-col gap-2">
            {value.length > 0 && (
                <ul className="flex flex-col gap-1.5">
                    {value.map((entryId) => (
                        <li
                            key={entryId}
                            className="flex items-center gap-3 rounded-lg border bg-card py-1.5 pr-1.5 pl-3 text-sm"
                        >
                            <span className="min-w-0 flex-1 truncate">
                                {known[entryId]?.title ?? <span className="text-muted-foreground">#{entryId}</span>}
                            </span>
                            {known[entryId] && !known[entryId].published && (
                                <Badge variant="secondary">{t('entries.draft')}</Badge>
                            )}
                            <button
                                type="button"
                                aria-label={t('entries.link.remove')}
                                title={t('entries.link.remove')}
                                onClick={() => onChange(value.filter((other) => other !== entryId))}
                                className="flex size-8 items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50"
                            >
                                <XIcon className="size-4" />
                            </button>
                        </li>
                    ))}
                </ul>
            )}

            {!full && (
                <div className="relative">
                    <Input
                        id={id}
                        type="search"
                        autoComplete="off"
                        placeholder={t('entries.link.search')}
                        aria-invalid={invalid}
                        value={term}
                        onFocus={() => setResults(results ?? [])}
                        onBlur={() => setResults(null)}
                        onChange={(event) => setTerm(event.target.value)}
                    />
                    {results !== null && (
                        <ul className="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-lg border bg-popover p-1 text-sm shadow-md">
                            {choices.length === 0 && (
                                <li className="px-3 py-2 text-muted-foreground">{t('entries.link.empty')}</li>
                            )}
                            {choices.map((option) => (
                                <li key={option.id}>
                                    <button
                                        type="button"
                                        // The click must land before the input's blur closes the list.
                                        onMouseDown={(event) => event.preventDefault()}
                                        onClick={() => add(option)}
                                        className="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left outline-none hover:bg-muted focus-visible:bg-muted"
                                    >
                                        <span className="min-w-0 flex-1 truncate">{option.title}</span>
                                        {!option.published && <Badge variant="secondary">{t('entries.draft')}</Badge>}
                                    </button>
                                </li>
                            ))}
                        </ul>
                    )}
                </div>
            )}
        </div>
    );
}
