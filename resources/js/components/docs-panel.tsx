import DOMPurify from 'dompurify';
import { Marked } from 'marked';
import { SearchIcon } from 'lucide-react';
import { type MouseEvent, useEffect, useMemo, useRef, useState } from 'react';

import { Input } from '@/components/ui/input';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { type TranslationKey, useTranslation } from '@/lib/i18n';

const alerts: Record<string, TranslationKey> = {
    NOTE: 'docs.note',
    WARNING: 'docs.warning',
    IMPORTANT: 'docs.important',
};

function withoutTags(html: string) {
    let text = html;
    let before: string;

    // Removing a tag can join the pieces around it into a new one, so repeat until none is left.
    do {
        before = text;
        text = text.replace(/<[^>]+>/g, '');
    } while (text !== before);

    return text;
}

/** The id GitHub gives a heading, so links between the pages find their target here too. */
function headingId(html: string) {
    return withoutTags(html.toLowerCase())
        .replace(/&[#\w]+;/g, '')
        .replace(/[^\p{L}\p{N}\s-]/gu, '')
        .trim()
        .replace(/\s/g, '-');
}

const markdown = new Marked({
    renderer: {
        heading({ tokens, depth }) {
            const html = this.parser.parseInline(tokens);

            return `<h${depth} id="${headingId(html)}">${html}</h${depth}>`;
        },
    },
});

type State = { status: 'loading' } | { status: 'failed' } | { status: 'loaded'; page: string; markdown: string };

interface Hit {
    page: string;
    title: string;
    heading: string;
    anchor: string;
    excerpt: string;
}

interface Props {
    open: boolean;
    /** The page to start on, which fits what's on screen behind the panel. */
    startPage: string;
    onOpenChange: (open: boolean) => void;
}

/** The user documentation in a panel beside the page, so help never costs unsaved work. */
export function DocsPanel({ open, startPage, onOpenChange }: Props) {
    const { t, locale } = useTranslation();
    const [target, setTarget] = useState({ page: startPage, anchor: '' });
    const [state, setState] = useState<State>({ status: 'loading' });
    const [query, setQuery] = useState('');
    const [found, setFound] = useState<{ query: string; hits: Hit[] } | null>(null);
    const content = useRef<HTMLDivElement>(null);
    const searchBox = useRef<HTMLInputElement>(null);
    const searching = query.trim() !== '';

    // Each time the panel opens, it starts on the page that fits the current screen.
    const [wasOpen, setWasOpen] = useState(open);

    if (open !== wasOpen) {
        setWasOpen(open);

        if (open) {
            setTarget({ page: startPage, anchor: '' });
            setQuery('');
        }
    }

    useEffect(() => {
        const search = query.trim();

        if (!open || search === '') {
            return;
        }

        let current = true;

        // Waiting a moment keeps every keystroke from asking the server.
        const timer = window.setTimeout(() => {
            fetch(`/admin/docs?search=${encodeURIComponent(search)}`, { headers: { Accept: 'application/json' } })
                .then((response) => (response.ok ? response.json() : Promise.reject(new Error(response.statusText))))
                .then((hits: Hit[]) => {
                    if (current) {
                        setFound({ query: search, hits });
                    }
                })
                .catch(() => {
                    if (current) {
                        setFound(null);
                    }
                });
        }, 150);

        return () => {
            current = false;
            window.clearTimeout(timer);
        };
        // The locale decides which language is searched.
    }, [open, query, locale]);

    function show(page: string, anchor: string) {
        if (page !== target.page) {
            setState({ status: 'loading' });
        }

        setQuery('');
        setTarget({ page, anchor });
    }

    useEffect(() => {
        if (!open) {
            return;
        }

        let current = true;

        fetch(`/admin/docs/${target.page}`, { headers: { Accept: 'application/json' } })
            .then((response) => (response.ok ? response.json() : Promise.reject(new Error(response.statusText))))
            .then((page: { page: string; markdown: string }) => {
                if (current) {
                    setState({ status: 'loaded', page: page.page, markdown: page.markdown });
                }
            })
            .catch(() => {
                if (current) {
                    setState({ status: 'failed' });
                }
            });

        return () => {
            current = false;
        };
        // The locale is part of what the server answers with.
    }, [open, target.page, locale]);

    const html = useMemo(() => {
        if (state.status !== 'loaded') {
            return '';
        }

        // GitHub's `> [!NOTE]` markers become a bold first line of the quote.
        const text = state.markdown.replace(/^> \[!(NOTE|WARNING|IMPORTANT)\]\s*$/gm, (_, kind: string) => {
            return `> **${t(alerts[kind])}**\n>`;
        });

        return DOMPurify.sanitize(markdown.parse(text, { async: false }));
    }, [state, t]);

    useEffect(() => {
        if (state.status !== 'loaded' || state.page !== target.page) {
            return;
        }

        const heading = target.anchor ? document.getElementById(target.anchor) : null;

        if (heading && content.current?.contains(heading)) {
            heading.scrollIntoView();
        } else {
            content.current?.scrollTo({ top: 0 });
        }
    }, [state, target]);

    /** Links between pages stay in the panel; everything else opens beside the admin. */
    function followLink(event: MouseEvent<HTMLDivElement>) {
        const link = (event.target as HTMLElement).closest('a');
        const href = link?.getAttribute('href');

        if (!href) {
            return;
        }

        event.preventDefault();

        const page = /^([a-z0-9-]+)\.md(?:#(.*))?$/.exec(href);

        if (page) {
            setState({ status: 'loading' });
            setTarget({ page: page[1], anchor: page[2] ?? '' });
        } else if (href.startsWith('#')) {
            setTarget({ page: target.page, anchor: href.slice(1) });
        } else if (/^https?:\/\//.test(href)) {
            window.open(href, '_blank', 'noopener');
        }
    }

    return (
        <Sheet open={open} onOpenChange={onOpenChange}>
            <SheetContent
                className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-2xl"
                initialFocus={searchBox}
            >
                <SheetHeader className="border-b">
                    <SheetTitle>{t('docs.title')}</SheetTitle>
                    <SheetDescription>
                        {target.page === 'index' && !searching ? (
                            t('docs.overview')
                        ) : (
                            <button
                                type="button"
                                className="underline underline-offset-4 outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50"
                                onClick={() => show('index', '')}
                            >
                                {t('docs.overview')}
                            </button>
                        )}
                    </SheetDescription>
                    <div className="relative mt-2">
                        <SearchIcon className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
                        <Input
                            ref={searchBox}
                            type="search"
                            aria-label={t('docs.search')}
                            placeholder={t('docs.search')}
                            className="pl-9"
                            value={query}
                            onChange={(event) => setQuery(event.target.value)}
                        />
                    </div>
                </SheetHeader>

                {searching && (
                    <div className="flex-1 overflow-y-auto px-3 py-3" aria-live="polite">
                        {found?.query === query.trim() && found.hits.length === 0 && (
                            <p className="px-3 py-3 text-muted-foreground">
                                {t('docs.search.empty', { query: query.trim() })}
                            </p>
                        )}
                        <ul>
                            {found?.hits.map((hit) => (
                                <li key={`${hit.page}#${hit.anchor}`}>
                                    <button
                                        type="button"
                                        className="w-full rounded-md px-3 py-2.5 text-left outline-none hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50"
                                        onClick={() => show(hit.page, hit.anchor)}
                                    >
                                        <span className="block text-sm font-medium">{hit.heading || hit.title}</span>
                                        {hit.heading && (
                                            <span className="block text-xs text-muted-foreground">{hit.title}</span>
                                        )}
                                        <span className="mt-1 line-clamp-2 block text-sm text-muted-foreground">
                                            {hit.excerpt}
                                        </span>
                                    </button>
                                </li>
                            ))}
                        </ul>
                    </div>
                )}

                <div ref={content} className="flex-1 overflow-y-auto px-6 py-6" hidden={searching} onClick={followLink}>
                    {state.status === 'loading' && <p className="text-muted-foreground">{t('docs.loading')}</p>}
                    {state.status === 'failed' && <p className="text-muted-foreground">{t('docs.unavailable')}</p>}
                    {state.status === 'loaded' && (
                        <div
                            className="rich-content"
                            // The HTML was sanitized above.
                            dangerouslySetInnerHTML={{ __html: html }}
                        />
                    )}
                </div>
            </SheetContent>
        </Sheet>
    );
}
