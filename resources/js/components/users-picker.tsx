import { XIcon } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Input } from '@/components/ui/input';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';

interface Option {
    id: number;
    title: string;
}

interface Props {
    id: string;
    /** The most users the field may name, or nothing for no limit. */
    max: number | null;
    value: number[];
    invalid?: boolean;
    onChange: (ids: number[]) => void;
}

async function load(query: Record<string, string>): Promise<Option[]> {
    const response = await fetch(`/admin/user-options?${new URLSearchParams(query)}`, { headers: jsonHeaders() });

    return response.ok ? ((await response.json()) as Option[]) : [];
}

/** Names users of the admin, such as the authors of an article: search for them and pick them. */
export function UsersPicker({ id, max, value, invalid = false, onChange }: Props) {
    const { t } = useTranslation();
    const [known, setKnown] = useState<Record<number, Option>>({});
    const [term, setTerm] = useState('');
    const [results, setResults] = useState<Option[] | null>(null);
    const full = max !== null && value.length >= max;

    // The entry stores ids only, so the names of the users it already holds are looked up once.
    const [initial] = useState(value);

    useEffect(() => {
        if (initial.length === 0) {
            return;
        }

        let current = true;

        void load({ ids: initial.join(',') }).then((options) => {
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
    }, [initial]);

    useEffect(() => {
        if (results === null) {
            return;
        }

        let current = true;
        const pending = setTimeout(() => {
            void load(term.trim() ? { search: term.trim() } : {}).then((options) => {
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
    }, [term, results === null]);

    function add(option: Option) {
        setKnown({ ...known, [option.id]: option });
        setTerm('');

        if (!value.includes(option.id)) {
            onChange([...value, option.id]);
        }
    }

    const choices = (results ?? []).filter((option) => !value.includes(option.id));

    return (
        <div className="flex flex-col gap-2">
            {value.length > 0 && (
                <ul className="flex flex-wrap gap-1.5">
                    {value.map((userId) => (
                        <li
                            key={userId}
                            className="flex items-center gap-1 rounded-full border bg-card py-0.5 pr-1 pl-3 text-sm"
                        >
                            <span className="max-w-60 truncate">
                                {known[userId]?.title ?? <span className="text-muted-foreground">#{userId}</span>}
                            </span>
                            <button
                                type="button"
                                aria-label={t('fields.users.remove')}
                                title={t('fields.users.remove')}
                                onClick={() => onChange(value.filter((other) => other !== userId))}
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
                        placeholder={t('fields.users.search')}
                        aria-invalid={invalid}
                        value={term}
                        onFocus={() => setResults(results ?? [])}
                        onBlur={() => setResults(null)}
                        onChange={(event) => setTerm(event.target.value)}
                        onKeyDown={(event) => {
                            // Enter picks the first match instead of saving the whole entry.
                            if (event.key === 'Enter') {
                                event.preventDefault();

                                if (choices.length > 0) {
                                    add(choices[0]);
                                }
                            }
                        }}
                    />
                    {results !== null && (
                        <ul className="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-lg border bg-popover p-1 text-sm shadow-md">
                            {choices.length === 0 && (
                                <li className="px-3 py-2 text-muted-foreground">{t('fields.users.empty')}</li>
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
                        </ul>
                    )}
                </div>
            )}
        </div>
    );
}
