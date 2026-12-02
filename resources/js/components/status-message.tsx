import { usePage } from '@inertiajs/react';

import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** Shows the one-time message a handler flashed as `status`, such as after saving a form. */
export function StatusMessage() {
    const { status } = usePage<SharedProps>().props;
    const { message } = useTranslation();

    if (!status) {
        return null;
    }

    return (
        <p role="status" className="rounded-lg border bg-muted px-3 py-2.5 text-sm">
            {message(status)}
        </p>
    );
}
