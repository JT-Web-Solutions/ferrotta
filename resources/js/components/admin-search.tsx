import { router } from '@inertiajs/react';
import {
    ClipboardListIcon,
    FileTextIcon,
    FolderIcon,
    GlobeIcon,
    ImageIcon,
    type LucideIcon,
    SearchIcon,
    TagIcon,
    TagsIcon,
    UserIcon,
} from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';

import { ShortcutHint } from '@/components/shortcut-hint';
import { Input } from '@/components/ui/input';
import { jsonHeaders } from '@/lib/http';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { useShortcut } from '@/lib/shortcuts';
import { cn } from 'cn';

type Kind = 'entry' | 'term' | 'asset' | 'user' | 'collection' | 'taxonomy' | 'global' | 'form';

export interface Found {
    kind: Kind;
    title: string;
    context: string;
    url: string;
    /** The part of its text that holds what was searched for. Only on the page of results. */
    excerpt?: string;
}

export const searchKinds: Record<Kind, { label: TranslationKey; icon: LucideIcon }> = {
    entry: { label: 'search.kind.entry', icon: FileTextIcon },
    term: { label: 'search.kind.term', icon: TagIcon },
    asset: { label: 'search.kind.asset', icon: ImageIcon },
    user: { label: 'search.kind.user', icon: UserIcon },
    collection: { label: 'search.kind.collection', icon: FolderIcon },
    taxonomy: { label: 'search.kind.taxonomy', icon: TagsIcon },
    global: { label: 'search.kind.global', icon: GlobeIcon },
    form: { label: 'search.kind.form', icon: ClipboardListIcon },
};

/** The search in the header: finds entries, terms, files, users, and parts of the admin while typing. ⌘/Ctrl+F moves the focus here. */
export function AdminSearch() {
    const { t } = useTranslation();
    const id = useId();
    const field = useRef<HTMLInputElement>(null);
    const [terms, setTerms] = useState('');
    const [found, setFound] = useState<Found[] | null>(null);
    const [chosen, setChosen] = useState(0);
    const [open, setOpen] = useState(false);
    const asked = terms.trim();

    useShortcut('f', () => {
        field.current?.focus();
        field.current?.select();

        return true;
    });

    useEffect(() => {
        if (asked.length < 2) {
            return;
        }

        let current = true;
        const pending = setTimeout(() => {
            void fetch(`/admin/search?${new URLSearchParams({ q: asked })}`, { headers: jsonHeaders() })
                .then((response) => (response.ok ? (response.json() as Promise<Found[]>) : []))
                .catch(() => [])
                .then((results) => {
                    // An answer that arrives after a newer question is out of date.
                    if (current) {
                        setFound(results);
                        setChosen(0);
                    }
                });
        }, 200);

        return () => {
            current = false;
            clearTimeout(pending);
        };
    }, [asked]);

    const results = asked.length < 2 ? null : found;
    const shown = open && results !== null;

    function leave(url: string) {
        setOpen(false);
        setTerms('');
        setFound(null);
        field.current?.blur();
        router.visit(url);
    }

    const go = (result: Found) => leave(result.url);
    /** The page that lists more results, each with the text around what was found. */
    const all = () => leave(`/admin/search?${new URLSearchParams({ q: asked })}`);

    function onKeyDown(event: React.KeyboardEvent) {
        if (event.key === 'Escape') {
            setOpen(false);
            field.current?.blur();

            return;
        }

        if (!results || results.length === 0) {
            return;
        }

        // After the results comes the link to all of them.
        const choices = results.length + 1;

        if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault();
            setOpen(true);
            setChosen((chosen + (event.key === 'ArrowDown' ? 1 : choices - 1)) % choices);
        } else if (event.key === 'Enter' && shown) {
            event.preventDefault();

            if (chosen < results.length) {
                go(results[chosen]);
            } else {
                all();
            }
        }
    }

    return (
        <div
            className="relative w-full max-w-md"
            onBlur={(event) => {
                if (!event.currentTarget.contains(event.relatedTarget)) {
                    setOpen(false);
                }
            }}
        >
            <SearchIcon className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
            <Input
                ref={field}
                type="search"
                role="combobox"
                aria-label={t('search.global.placeholder')}
                aria-expanded={shown}
                aria-controls={`${id}-results`}
                aria-activedescendant={shown && results.length > 0 ? `${id}-${chosen}` : undefined}
                aria-autocomplete="list"
                autoComplete="off"
                placeholder={t('search.global.placeholder')}
                className="h-8 pr-14 pl-9"
                value={terms}
                onChange={(event) => {
                    setTerms(event.target.value);
                    setOpen(true);
                }}
                onFocus={() => setOpen(true)}
                onKeyDown={onKeyDown}
            />
            <ShortcutHint
                shortcut="f"
                className="pointer-events-none absolute top-1/2 right-3 hidden -translate-y-1/2 sm:inline"
            />

            {shown && (
                <div className="absolute top-full right-0 left-0 z-30 mt-1 overflow-hidden rounded-lg border bg-popover text-popover-foreground shadow-md">
                    {results.length === 0 ? (
                        <p role="status" className="px-3 py-2.5 text-sm text-muted-foreground">
                            {t('search.global.empty', { query: asked })}
                        </p>
                    ) : (
                        <ul id={`${id}-results`} role="listbox" className="max-h-96 overflow-y-auto py-1">
                            {results.map((result, index) => {
                                const { label, icon: Icon } = searchKinds[result.kind];

                                return (
                                    <li
                                        key={result.url}
                                        id={`${id}-${index}`}
                                        role="option"
                                        aria-selected={index === chosen}
                                        className={cn(
                                            'flex cursor-pointer items-center gap-3 px-3 py-2 text-sm',
                                            index === chosen && 'bg-accent text-accent-foreground',
                                        )}
                                        // Keeps the focus in the field, so the list stays open until the click lands.
                                        onMouseDown={(event) => event.preventDefault()}
                                        onMouseEnter={() => setChosen(index)}
                                        onClick={() => go(result)}
                                    >
                                        <Icon className="size-4 shrink-0 text-muted-foreground" aria-hidden />
                                        <span className="min-w-0 flex-1 truncate">
                                            <span className="font-medium">{result.title}</span>
                                            {result.context && (
                                                <span className="text-muted-foreground"> · {result.context}</span>
                                            )}
                                        </span>
                                        <span className="shrink-0 text-xs text-muted-foreground">{t(label)}</span>
                                    </li>
                                );
                            })}
                            <li
                                id={`${id}-${results.length}`}
                                role="option"
                                aria-selected={chosen === results.length}
                                className={cn(
                                    'cursor-pointer border-t px-3 py-2 text-sm text-muted-foreground',
                                    chosen === results.length && 'bg-accent text-accent-foreground',
                                )}
                                onMouseDown={(event) => event.preventDefault()}
                                onMouseEnter={() => setChosen(results.length)}
                                onClick={all}
                            >
                                {t('search.global.all', { query: asked })}
                            </li>
                        </ul>
                    )}
                </div>
            )}
        </div>
    );
}
