import { Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { toHandle } from '@/lib/field-types';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts } from '@/types';

/** The permissions in the groups the form shows them in. */
const groups: { title: TranslationKey; permissions: string[] }[] = [
    {
        title: 'roles.group.content',
        permissions: [
            'navigation.edit',
            'globals.edit',
            'taxonomies.edit',
            'assets.edit',
            'forms.submissions',
            'redirects.edit',
        ],
    },
    {
        title: 'roles.group.structure',
        permissions: [
            'collections.manage',
            'navigation.manage',
            'globals.manage',
            'taxonomies.manage',
            'assets.manage',
            'forms.manage',
        ],
    },
    { title: 'roles.group.system', permissions: ['settings', 'users', 'users.impersonate'] },
];

/** What a role may see without changing it, besides the entries. */
const viewable = ['navigation.view', 'globals.view', 'taxonomies.view', 'assets.view', 'forms.view', 'redirects.view'];

export interface RoleValues {
    handle: string;
    title: Texts;
    permissions: string[];
    /** The websites the role works on. None of them means all of them. */
    websites: string[];
}

interface Props {
    /** The role being edited. Without one, the form creates a role. */
    role?: RoleValues;
    /** The collections whose entries can be allowed one by one. */
    collections: { handle: string; title: string }[];
    /** Every website of the installation, to limit the role to some of them. */
    everyWebsite: { handle: string; name: string }[];
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

export function RoleForm({ role, collections, everyWebsite, submitLabel, actions }: Props) {
    const { t, message } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    const form = useForm<RoleValues>({
        handle: role?.handle ?? '',
        title: role?.title ?? { en: '', de: '' },
        permissions: role?.permissions ?? [],
        websites: role?.websites ?? [],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const allowed = form.data.permissions;
    const everyCollection = allowed.includes('entries');
    const everyCollectionSeen = allowed.includes('entries.view');

    function submit(event: FormEvent) {
        event.preventDefault();

        if (role) {
            form.put(`/admin/roles/${role.handle}`);
        } else {
            form.post('/admin/roles');
        }
    }

    function allow(permission: string, on: boolean) {
        form.setData('permissions', on ? [...allowed, permission] : allowed.filter((other) => other !== permission));
    }

    const permission = (name: string, label: string, description?: string, options: { locked?: boolean } = {}) => (
        <label key={name} className="flex items-start gap-3 py-1.5">
            <Checkbox
                className="mt-0.5"
                checked={options.locked || allowed.includes(name)}
                disabled={options.locked}
                onCheckedChange={(on) => allow(name, on)}
            />
            <span className="flex flex-col gap-0.5">
                <span className="text-sm font-medium">{label}</span>
                {description && <span className="text-sm text-muted-foreground">{description}</span>}
            </span>
        </label>
    );

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-6">
            <div className="flex flex-col gap-5">
                {locales.map((language) => (
                    <FormField
                        key={language}
                        label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                        name={`title-${language}`}
                        required={language === 'en'}
                        autoFocus={!role && language === 'en'}
                        value={form.data.title[language]}
                        onChange={(event) =>
                            form.setData({
                                ...form.data,
                                title: { ...form.data.title, [language]: event.target.value },
                                // The handle follows the English name until the role exists.
                                handle: !role && language === 'en' ? toHandle(event.target.value) : form.data.handle,
                            })
                        }
                        error={errors[`title.${language}`]}
                    />
                ))}

                {!role && (
                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('collections.handle')}
                            name="handle"
                            className="font-mono"
                            required
                            value={form.data.handle}
                            onChange={(event) => form.setData('handle', event.target.value)}
                            error={errors.handle}
                        />
                        <p className="text-sm text-muted-foreground">{t('roles.handle.description')}</p>
                    </div>
                )}
            </div>

            <fieldset className="flex flex-col">
                <legend className="mb-1 text-sm font-semibold">{t('roles.group.entries')}</legend>
                {permission('entries', t('roles.permissions.entries'), t('roles.permissions.entries.description'))}
                {collections.map((collection) =>
                    permission(
                        `entries:${collection.handle}`,
                        t('roles.permissions.entries_of', { collection: collection.title }),
                        undefined,
                        { locked: everyCollection },
                    ),
                )}
            </fieldset>

            {groups.map((group) => (
                <fieldset key={group.title} className="flex flex-col">
                    <legend className="mb-1 text-sm font-semibold">{t(group.title)}</legend>
                    {group.permissions.map((name) =>
                        permission(
                            name,
                            t(`roles.permissions.${name}` as TranslationKey),
                            t(`roles.permissions.${name}.description` as TranslationKey),
                        ),
                    )}
                </fieldset>
            ))}

            <fieldset className="flex flex-col">
                <legend className="mb-1 text-sm font-semibold">{t('roles.group.view')}</legend>
                <p className="mb-1 text-sm text-muted-foreground">{t('roles.group.view.description')}</p>
                {permission(
                    'entries.view',
                    t('roles.permissions.entries.view'),
                    t('roles.permissions.entries.view.description'),
                )}
                {collections.map((collection) =>
                    permission(
                        `entries.view:${collection.handle}`,
                        t('roles.permissions.entries.view_of', { collection: collection.title }),
                        undefined,
                        { locked: everyCollectionSeen },
                    ),
                )}
                {viewable.map((name) =>
                    permission(
                        name,
                        t(`roles.permissions.${name}` as TranslationKey),
                        t(`roles.permissions.${name}.description` as TranslationKey),
                    ),
                )}
            </fieldset>

            {errors.permissions && <p className="text-sm text-destructive">{message(errors.permissions)}</p>}

            {everyWebsite.length > 1 && (
                <fieldset className="flex flex-col">
                    <legend className="mb-1 text-sm font-semibold">{t('roles.group.websites')}</legend>
                    <label className="flex items-start gap-3 py-1.5">
                        <Checkbox
                            className="mt-0.5"
                            checked={form.data.websites.length === 0}
                            onCheckedChange={(on) =>
                                form.setData('websites', on ? [] : everyWebsite.map((website) => website.handle))
                            }
                        />
                        <span className="flex flex-col gap-0.5">
                            <span className="text-sm font-medium">{t('roles.websites.all')}</span>
                            <span className="text-sm text-muted-foreground">{t('roles.websites.all.description')}</span>
                        </span>
                    </label>
                    {everyWebsite.map((website) => (
                        <label key={website.handle} className="flex items-start gap-3 py-1.5">
                            <Checkbox
                                className="mt-0.5"
                                checked={form.data.websites.length === 0 || form.data.websites.includes(website.handle)}
                                disabled={form.data.websites.length === 0}
                                onCheckedChange={(on) =>
                                    form.setData(
                                        'websites',
                                        on
                                            ? [...form.data.websites, website.handle]
                                            : form.data.websites.filter((other) => other !== website.handle),
                                    )
                                }
                            />
                            <span className="text-sm font-medium">{website.name}</span>
                        </label>
                    ))}
                    {errors.websites && <p className="text-sm text-destructive">{message(errors.websites)}</p>}
                </fieldset>
            )}

            <div className="flex flex-wrap gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/roles" />}>
                    {t('common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
