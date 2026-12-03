import { usePage } from '@inertiajs/react';

import type { SharedProps } from '@/types';

/** Whether the signed-in user is an administrator, who may change how the site is built and who works on it. */
export function useAdministrator() {
    return usePage<SharedProps>().props.auth.can.administer;
}
