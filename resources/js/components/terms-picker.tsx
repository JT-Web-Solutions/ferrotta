import { PlusIcon, XIcon } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Input } from '@/components/ui/input';
import { useCan } from '@/lib/auth';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';

interface Option {
    id: number;
    title: string;
}

interface Props {
    id: string;
    /** The taxonomy to pick terms from. */
    taxonomy: string;
    /** The most terms the field may hold, or nothing for no limit. */
    max: number | null;
    value: number[];
    invalid?: boolean;
    onChange: (ids: number[]) => void;
}

async function load(taxonomy: string, query: Record<string, string>): Promise<Option[]> {
    const response = await fetch(`/admin/taxonomies/${taxonomy}/term-options?${new URLSearchParams(query)}`, {
        headers: jsonHeaders(),
    });

    return response.ok ? ((await response.json()) as Option[]) : [];
}

/** Holds terms of a taxonomy: search for them, pick them, and add a word the taxonomy doesn't have yet. */
export function TermsPicker({ id, taxonomy, max, value, invalid = false, onChange }: Props) {
    const { t } = useTranslation();
    const mayAdd = useCan()('taxonomies.edit');
    const [known, setKnown] = useState<Record<number, Option>>({});
    const [term, setTerm] = useState('');
    const [results, setResults] = useState<Option[] | null>(null);
    const [failed, setFailed] = useState(false);
    const full = max !== null && value.length >= max;

    // The entry stores ids only, so the names of the terms it already holds are looked up once.
    const [initial] = useState(value);

    useEffect(() => {
        if (initial.length === 0) {
            return;
        }

        let current = true;

        void load(taxonomy, { ids: initial.join(',') }).then((options) => {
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
    }, [taxonomy, initial]);

    useEffect(() => {
        if (results === null) {
            return;
        }

        let current = true;
        const pending = setTimeout(() => {
            void load(taxonomy, term.trim() ? { search: term.trim() } : {}).then((options) => {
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
    }, [taxonomy, term, results === null]);

    function add(option: Option) {
        setKnown({ ...known, [option.id]: option });
        setTerm('');
        setFailed(false);

        if (!value.includes(option.id)) {
            onChange([...value, option.id]);
        }
    }

    /** Adds the typed word to the taxonomy and to the field. */
    async function create() {
        const response = await fetch(`/admin/taxonomies/${taxonomy}/term-options`, {
            method: 'POST',
            headers: { ...jsonHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify({ title: term.trim() }),
        });

        if (response.ok) {
            add((await response.json()) as Option);
        } else {
            setFailed(true);
        }
    }

    const typed = term.trim();
    const choices = (results ?? []).filter((option) => !value.includes(option.id));
    const exists = (results ?? []).some((option) => option.title.toLowerCase() === typed.toLowerCase());
    const offered = mayAdd && typed !== '' && !exists;

    return (
        <div className="flex flex-col gap-2">
            {value.length > 0 && (
                <ul className="flex flex-wrap gap-1.5">
                    {value.map((termId) => (
                        <li
                            key={termId}
                            className="flex items-center gap-1 rounded-full border bg-card py-0.5 pr-1 pl-3 text-sm"
                        >
                            <span className="max-w-60 truncate">
                                {known[termId]?.title ?? <span className="text-muted-foreground">#{termId}</span>}
                            </span>
                            <button
                                type="button"
                                aria-label={t('terms.field.remove')}
                                title={t('terms.field.remove')}
                                onClick={() => onChange(value.filter((other) => other !== termId))}
                                className="flex size-6 items-center justify-center rounded-full text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50"
                            >
                                <XIcon className="size-3.5" />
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
                        placeholder={t(mayAdd ? 'terms.field.search_or_add' : 'terms.field.search')}
                        aria-invalid={invalid}
                        value={term}
                        onFocus={() => setResults(results ?? [])}
                        onBlur={() => setResults(null)}
                        onChange={(event) => setTerm(event.target.value)}
                        onKeyDown={(event) => {
                            // Enter picks what was typed instead of saving the whole entry.
                            if (event.key === 'Enter') {
                                event.preventDefault();

                                const match = choices.find(
                                    (option) => option.title.toLowerCase() === typed.toLowerCase(),
                                );

                                if (match) {
                                    add(match);
                                } else if (offered) {
                                    void create();
                                }
                            }
                        }}
                    />
                    {results !== null && (
                        <ul className="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-lg border bg-popover p-1 text-sm shadow-md">
                            {choices.length === 0 && !offered && (
                                <li className="px-3 py-2 text-muted-foreground">{t('terms.field.empty')}</li>
                            )}
                            {choices.map((option) => (
                                <li key={option.id}>
                                    <button
                                        type="button"
                                        // The click must land before the input's blur closes the list.
                                        onMouseDown={(event) => event.preventDefault()}
                                        onClick={() => add(option)}
                                        className="flex w-full items-center rounded-md px-3 py-2 text-left outline-none hover:bg-muted focus-visible:bg-muted"
                                    >
                                        <span className="min-w-0 flex-1 truncate">{option.title}</span>
                                    </button>
                                </li>
                            ))}
                            {offered && (
                                <li>
                                    <button
                                        type="button"
                                        onMouseDown={(event) => event.preventDefault()}
                                        onClick={() => void create()}
                                        className="flex w-full items-center gap-2 rounded-md px-3 py-2 text-left outline-none hover:bg-muted focus-visible:bg-muted"
                                    >
                                        <PlusIcon className="size-4 text-muted-foreground" />
                                        <span className="min-w-0 flex-1 truncate">
                                            {t('terms.field.add', { title: typed })}
                                        </span>
                                    </button>
                                </li>
                            )}
                        </ul>
                    )}
                </div>
            )}
            {failed && <p className="text-sm text-destructive">{t('terms.field.failed')}</p>}
        </div>
    );
}
