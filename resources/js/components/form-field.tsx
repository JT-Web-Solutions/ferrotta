import type { ComponentProps } from 'react';

import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useTranslation } from '@/lib/i18n';

interface Props extends ComponentProps<typeof Input> {
    label: string;
    name: string;
    /** A validation message from the server, which may be a translation key. */
    error?: string;
}

export function FormField({ label, name, error, ...props }: Props) {
    const { message } = useTranslation();
    const errorId = `${name}-error`;

    return (
        <div className="flex flex-col gap-2">
            <Label htmlFor={name}>{label}</Label>
            <Input
                id={name}
                name={name}
                aria-invalid={error !== undefined}
                aria-describedby={error ? errorId : undefined}
                {...props}
            />
            {error && (
                <p id={errorId} className="text-sm text-destructive">
                    {message(error)}
                </p>
            )}
        </div>
    );
}
