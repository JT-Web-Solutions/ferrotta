import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import type { Paginator } from '@/types';

/** Previous and next links below a paginated list, hidden while everything fits on one page. */
export function Pagination({ paginator }: { paginator: Paginator<unknown> }) {
    const { t } = useTranslation();

    if (paginator.last_page <= 1) {
        return null;
    }

    return (
        <nav className="flex items-center justify-between gap-4">
            <p className="text-sm text-muted-foreground">
                {t('entries.total', {
                    from: paginator.from ?? 0,
                    to: paginator.to ?? 0,
                    total: paginator.total,
                })}
            </p>
            <div className="flex gap-2">
                <PageLink href={paginator.prev_page_url}>{t('common.previous')}</PageLink>
                <PageLink href={paginator.next_page_url}>{t('common.next')}</PageLink>
            </div>
        </nav>
    );
}

function PageLink({ href, children }: { href: string | null; children: string }) {
    if (href === null) {
        return (
            <Button variant="outline" disabled>
                {children}
            </Button>
        );
    }

    return (
        <Button variant="outline" nativeButton={false} render={<Link href={href} preserveScroll />}>
            {children}
        </Button>
    );
}
