import { useTranslation } from '@/lib/i18n';
import type { SearchResult } from '@/types';
import { cn } from 'cn';

/** About how much of a title and a description search engines show before they cut it off. */
const TITLE_LENGTH = 60;
const DESCRIPTION_LENGTH = 160;

interface Props {
    defaults: SearchResult;
    /** The page's own title for search engines, or the entry's title. */
    title: string;
    /** The page's own description, if it has one. */
    description: string;
    /** The page's address inside the website, such as `/blog/hello`. */
    path: string;
    hidden: boolean;
}

function Length({ label, length, limit }: { label: string; length: number; limit: number }) {
    const { t } = useTranslation();

    return (
        <p className={cn('text-sm text-muted-foreground', length > limit && 'text-amber-700 dark:text-amber-400')}>
            {label}: {t(length > limit ? 'seo.length.over' : 'seo.length', { length, limit })}
        </p>
    );
}

/** The entry's page as a search engine may list it, with how long its title and description are. */
export function SeoPreview({ defaults, title, description, path, hidden }: Props) {
    const { t } = useTranslation();
    const fullTitle = title && title !== defaults.site_name ? `${title} | ${defaults.site_name}` : defaults.site_name;
    const shownDescription = description || defaults.description;

    return (
        <div className="flex flex-col gap-3">
            <div className="flex flex-col gap-1">
                <h3 className="text-sm font-medium">{t('seo.preview')}</h3>
                <p className="text-sm text-muted-foreground">{t('seo.preview.description')}</p>
            </div>

            <div className="flex flex-col gap-1 rounded-lg border bg-background p-4">
                <p className="truncate text-sm text-muted-foreground">{defaults.home.replace(/\/$/, '') + path}</p>
                <p className="truncate text-lg text-blue-700 dark:text-blue-400">{fullTitle}</p>
                <p className={cn('line-clamp-2 text-sm', !shownDescription && 'text-muted-foreground italic')}>
                    {shownDescription || t('seo.preview.no_description')}
                </p>
            </div>

            {hidden ? (
                <p className="text-sm text-amber-700 dark:text-amber-400">{t('seo.preview.hidden')}</p>
            ) : (
                <div className="flex flex-col gap-1">
                    <Length label={t('seo.length.title')} length={fullTitle.length} limit={TITLE_LENGTH} />
                    {shownDescription && (
                        <Length
                            label={t('seo.length.description')}
                            length={shownDescription.length}
                            limit={DESCRIPTION_LENGTH}
                        />
                    )}
                </div>
            )}
        </div>
    );
}
