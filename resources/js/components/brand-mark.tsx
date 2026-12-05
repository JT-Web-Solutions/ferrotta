import { cn } from '@/lib/utils';

/** The product's mark, shown where an installation has no logo of its own: an f laid from three blocks. */
export function BrandMark({ className }: { className?: string }) {
    return (
        <svg viewBox="0 0 48 48" aria-hidden="true" className={cn('shrink-0', className)}>
            <rect width="48" height="48" rx="12" fill="#b4472f" />
            <rect x="12" y="11" width="8" height="26" rx="2" fill="#f6f2ed" />
            <rect x="22" y="11" width="15" height="8" rx="2" fill="#f6f2ed" />
            <rect x="22" y="21" width="10" height="7" rx="2" fill="#f6f2ed" />
            <circle cx="33.500" cy="33" r="3.500" fill="#5fc3ae" />
        </svg>
    );
}
