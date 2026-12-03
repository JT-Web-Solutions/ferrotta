import { Link, useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { useTranslation } from '@/lib/i18n';
import type { Role, User } from '@/types';

const roles: Role[] = ['admin', 'editor'];

interface Props {
    /** The user being edited. Without one, the form invites a new user. */
    user?: User;
    /** Whether the role can be chosen. Nobody changes their own. */
    roleLocked?: boolean;
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

export function UserForm({ user, roleLocked = false, submitLabel, actions }: Props) {
    const { t, message } = useTranslation();
    const form = useForm<{ name: string; email: string; role: Role }>({
        name: user?.name ?? '',
        email: user?.email ?? '',
        role: user?.role ?? 'editor',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (user) {
            form.put(`/admin/users/${user.id}`);
        } else {
            form.post('/admin/users');
        }
    }

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-5">
            <FormField
                label={t('users.name')}
                name="name"
                autoComplete="off"
                required
                autoFocus={!user}
                value={form.data.name}
                onChange={(event) => form.setData('name', event.target.value)}
                error={form.errors.name}
            />
            <FormField
                label={t('users.email')}
                name="email"
                type="email"
                autoComplete="off"
                required
                value={form.data.email}
                onChange={(event) => form.setData('email', event.target.value)}
                error={form.errors.email}
            />

            <div className="flex flex-col gap-2">
                <Label htmlFor="role">{t('users.role')}</Label>
                <NativeSelect
                    id="role"
                    name="role"
                    className="w-full"
                    disabled={roleLocked}
                    value={form.data.role}
                    onChange={(event) => form.setData('role', event.target.value as Role)}
                    aria-invalid={form.errors.role !== undefined}
                    aria-describedby="role-hint"
                >
                    {roles.map((role) => (
                        <NativeSelectOption key={role} value={role}>
                            {t(`users.roles.${role}`)}
                        </NativeSelectOption>
                    ))}
                </NativeSelect>
                <p id="role-hint" className="text-sm text-muted-foreground">
                    {roleLocked ? t('users.own_role') : t(`users.roles.${form.data.role}.description`)}
                </p>
                {form.errors.role && <p className="text-sm text-destructive">{message(form.errors.role)}</p>}
            </div>

            <div className="flex flex-wrap gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/users" />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
