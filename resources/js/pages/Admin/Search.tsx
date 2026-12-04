import { Head, Link } from '@inertiajs/react';

import { searchKinds, type Found } from '@/components/admin-search';
import { Highlight } from '@/components/highlight';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** What was searched for. */
    query: string;
    /** The words of it, which the results mark. */
    words: string[];
    results: Found[];
}

export default function Search({ query, words, results }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('search.results.title')}>
            <Head title={t('search.results.title')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('search.results.title')}</h2>
                <p className="text-sm text-muted-foreground">
                    {query
                        ? t(results.length === 1 ? 'search.results.one' : 'search.results.count', {
                              count: results.length,
                              query,
                          })
                        : t('search.results.none')}
                </p>
            </div>

            {query && results.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t('search.global.empty', { query })}
                </p>
            ) : (
                <ul className="flex w-full max-w-3xl flex-col divide-y rounded-lg border bg-card">
                    {results.map((result) => {
                        const { label, icon: Icon } = searchKinds[result.kind];

                        return (
                            <li key={result.url}>
                                <Link
                                    href={result.url}
                                    className="flex items-start gap-3 px-4 py-3 outline-none hover:bg-muted/60 focus-visible:bg-muted/60"
                                >
                                    <Icon className="mt-0.5 size-4 shrink-0 text-muted-foreground" aria-hidden />
                                    <span className="flex min-w-0 flex-1 flex-col gap-1">
                                        <span className="text-sm">
                                            <span className="font-medium">
                                                <Highlight text={result.title} words={words} />
                                            </span>
                                            {result.context && (
                                                <span className="text-muted-foreground"> · {result.context}</span>
                                            )}
                                        </span>
                                        {result.excerpt && (
                                            <span className="text-sm text-muted-foreground">
                                                <Highlight text={result.excerpt} words={words} />
                                            </span>
                                        )}
                                    </span>
                                    <span className="shrink-0 text-xs text-muted-foreground">{t(label)}</span>
                                </Link>
                            </li>
                        );
                    })}
                </ul>
            )}
        </AdminLayout>
    );
}
