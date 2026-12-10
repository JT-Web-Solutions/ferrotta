import { router } from '@inertiajs/react';
import { createRoot } from 'react-dom/client';
import { toast } from 'sonner';

import { Toaster } from '@/components/ui/sonner';
import { translateMessage } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** Pages outside the admin's layout show their status in place, because they have no room for toasts. */
const pagesWithoutToasts = ['Admin/Login', 'Admin/ForgotPassword', 'Admin/ResetPassword'];

function announce(page: { component: string; props: unknown }) {
    const { status, locale } = page.props as SharedProps;

    if (status && !pagesWithoutToasts.includes(page.component)) {
        toast.success(translateMessage(locale, status));
    }
}

/**
 * Shows what a request led to as a toast: the one-time `status` a handler flashed, a hint that
 * the form has fields to correct, or a notice that the page has expired. Toasts sit outside the page, so nothing on it moves.
 */
export function registerNotifications() {
    if (typeof document === 'undefined') {
        return;
    }

    // Toasts live in a root of their own: pages come and go with every visit, and a toast drawn
    // inside one would vanish with it instead of staying for its full time.
    const container = document.createElement('div');

    document.body.append(container);
    createRoot(container).render(<Toaster duration={5000} />);

    let current: { component: string; props: unknown } | null = null;
    let first = true;

    router.on('navigate', (event) => {
        current = event.detail.page;

        // The first page arrives with the document itself rather than through a visit.
        if (first) {
            first = false;
            announce(current);
        }
    });

    router.on('success', (event) => announce(event.detail.page));

    router.on('error', () => {
        if (current && !pagesWithoutToasts.includes(current.component)) {
            toast.error(translateMessage((current.props as SharedProps).locale, 'common.check_fields'));
        }
    });

    // A page that was open for too long is refused, which says nothing about what the user may do.
    // The notice stays until it's answered, and the page with what was typed into it stays too.
    router.on('httpException', (event) => {
        if (!current || event.detail.response.headers['x-csrf-error'] !== 'token-mismatch') {
            return;
        }

        event.preventDefault();

        const { locale } = current.props as SharedProps;

        toast.error(translateMessage(locale, 'errors.expired.title'), {
            description: translateMessage(locale, 'errors.expired.description'),
            duration: Infinity,
            action: {
                label: translateMessage(locale, 'errors.reload'),
                onClick: () => window.location.reload(),
            },
        });
    });
}
