import { Link, useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { useTranslation } from '@/lib/i18n';
import type { RoleOption, User } from '@/types';

interface Props {
    /** The user being edited. Without one, the form invites a new user. */
    user?: User;
    /** The roles a user can be given. */
    roles: RoleOption[];
    /** Whether the role can be chosen. Nobody changes their own. */
    roleLocked?: boolean;
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

export function UserForm({ user, roles, roleLocked = false, submitLabel, actions }: Props) {
    const { t, message } = useTranslation();
    const form = useForm<{ name: string; email: string; role: string }>({
        name: user?.name ?? '',
        email: user?.email ?? '',
        // A new user starts with the first role that isn't the administrator's, if there is one.
        role: user?.role ?? (roles.find((role) => role.handle !== 'admin') ?? roles[0])?.handle ?? '',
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
                    onChange={(event) => form.setData('role', event.target.value)}
                    aria-invalid={form.errors.role !== undefined}
                    aria-describedby="role-hint"
                >
                    {/* A user whose role was deleted keeps its handle until they're given another. */}
                    {!roles.some((role) => role.handle === form.data.role) && (
                        <NativeSelectOption value={form.data.role}>{form.data.role}</NativeSelectOption>
                    )}
                    {roles.map((role) => (
                        <NativeSelectOption key={role.handle} value={role.handle}>
                            {role.title}
                        </NativeSelectOption>
                    ))}
                </NativeSelect>
                <p id="role-hint" className="text-sm text-muted-foreground">
                    {roleLocked ? t('users.own_role') : t('users.role.description')}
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
