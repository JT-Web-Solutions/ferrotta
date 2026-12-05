import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** The permission to change what a permission lets a role see, which includes seeing it. */
function changing(view: string) {
    if (view === 'forms.view') {
        return 'forms.submissions';
    }

    if (view === 'entries.view') {
        return 'entries';
    }

    if (view.startsWith('entries.view:')) {
        return `entries:${view.slice('entries.view:'.length)}`;
    }

    return view.endsWith('.view') ? `${view.slice(0, -'.view'.length)}.edit` : null;
}

function allows(permissions: string[], permission: string): boolean {
    const wider = changing(permission);

    return (
        permissions.includes('*') ||
        permissions.includes(permission) ||
        (permission.startsWith('entries:') && permissions.includes('entries')) ||
        (permission.startsWith('entries.view:') && permissions.includes('entries.view')) ||
        (wider !== null && allows(permissions, wider))
    );
}

/**
 * Says whether the signed-in user's role includes a permission, such as `settings` or
 * `entries:blog`. The administrator's `*` includes everything, `entries` every collection, and
 * working on something seeing it, so `assets.edit` includes `assets.view`.
 */
export function useCan() {
    const { permissions } = usePage<SharedProps>().props.auth;

    return (permission: string) => allows(permissions, permission);
}

/** Whether the user's role lets them see the entries of at least one collection. */
export function seesEntries(permissions: string[]) {
    return permissions.some(
        (permission) =>
            permission === '*' ||
            permission === 'entries' ||
            permission === 'entries.view' ||
            permission.startsWith('entries:') ||
            permission.startsWith('entries.view:'),
    );
}
