import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/**
 * Says whether the signed-in user's role includes a permission, such as `settings` or
 * `entries:blog`. The administrator's `*` includes everything, and `entries` every collection.
 */
export function useCan() {
    const { permissions } = usePage<SharedProps>().props.auth;

    return (permission: string) =>
        permissions.includes('*') ||
        permissions.includes(permission) ||
        (permission.startsWith('entries:') && permissions.includes('entries'));
}

/** Whether the user's role includes the entries of at least one collection. */
export function editsEntries(permissions: string[]) {
    return permissions.some(
        (permission) => permission === '*' || permission === 'entries' || permission.startsWith('entries:'),
    );
}
