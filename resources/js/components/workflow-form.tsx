import { Link, useForm, usePage } from '@inertiajs/react';
import {
    ArrowDownIcon,
    ArrowUpIcon,
    CircleCheckIcon,
    MoveDownIcon,
    PenLineIcon,
    PlusIcon,
    Trash2Icon,
    ZapIcon,
} from 'lucide-react';
import { type FormEvent, type ReactNode, useState } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { toHandle } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts, WorkflowValues } from '@/types';
import { cn } from 'cn';

type Step = WorkflowValues['steps'][number] & {
    /** Tells the steps apart while they're moved around. */
    key: number;
};

interface Props {
    /** The workflow being edited. Without one, the form creates a workflow. */
    workflow?: WorkflowValues;
    /** The roles a step can name. Administrators aren't among them: they may approve everything. */
    roles: { handle: string; title: string }[];
    users: { id: number; name: string; email: string }[];
    submitLabel: string;
    /** Extra actions next to the save button, such as deleting. */
    actions?: ReactNode;
}

/** A button that's pressed in while what it stands for is chosen. */
function Choice({
    chosen,
    onChange,
    children,
}: {
    chosen: boolean;
    onChange: (on: boolean) => void;
    children: ReactNode;
}) {
    return (
        <button
            type="button"
            aria-pressed={chosen}
            onClick={() => onChange(!chosen)}
            className={cn(
                'inline-flex min-h-8 items-center gap-1.5 rounded-full border px-3 text-sm outline-none transition-colors focus-visible:ring-3 focus-visible:ring-ring/50',
                chosen
                    ? 'border-primary bg-primary text-primary-foreground'
                    : 'text-muted-foreground hover:bg-muted hover:text-foreground',
            )}
        >
            {children}
        </button>
    );
}

/** The line that leads from one station of the workflow to the next. */
function Connector() {
    return (
        <div className="flex justify-center text-muted-foreground" aria-hidden>
            <MoveDownIcon className="size-5" />
        </div>
    );
}

/** A fixed station of the workflow: where entries come from, or where they end up. */
function Station({ icon, title, description }: { icon: ReactNode; title: string; description: string }) {
    return (
        <div className="flex items-center gap-3 rounded-xl border border-dashed bg-muted/40 px-4 py-3">
            <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-background ring-1 ring-border">
                {icon}
            </span>
            <span className="flex flex-col">
                <span className="text-sm font-medium">{title}</span>
                <span className="text-sm text-muted-foreground">{description}</span>
            </span>
        </div>
    );
}

/** Draws a workflow as the way an entry takes from its author to the site, and edits its steps. */
export function WorkflowForm({ workflow, roles, users, submitLabel, actions }: Props) {
    const { t, message } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    const [nextKey, setNextKey] = useState(workflow?.steps.length ?? 1);
    const emptyTitle = { en: '', de: '' } as Texts;
    const form = useForm<{ handle: string; title: Texts; steps: Step[]; bypass: string[] }>({
        handle: workflow?.handle ?? '',
        title: workflow?.title ?? emptyTitle,
        steps: workflow?.steps.map((step, key) => ({ ...step, key })) ?? [
            { key: 0, title: emptyTitle, roles: [], users: [] },
        ],
        bypass: workflow?.bypass ?? [],
    });
    const errors = form.errors as Record<string, string | undefined>;
    const steps = form.data.steps;

    function submit(event: FormEvent) {
        event.preventDefault();

        form.transform((data) => ({
            ...data,
            steps: data.steps.map((step) => ({ title: step.title, roles: step.roles, users: step.users })),
        }));

        if (workflow) {
            form.put(`/admin/workflows/${workflow.handle}`, { preserveScroll: true });
        } else {
            form.post('/admin/workflows');
        }
    }

    function change(key: number, changes: Partial<Step>) {
        form.setData(
            'steps',
            steps.map((step) => (step.key === key ? { ...step, ...changes } : step)),
        );
    }

    function move(index: number, by: number) {
        const moved = [...steps];

        [moved[index], moved[index + by]] = [moved[index + by], moved[index]];
        form.setData('steps', moved);
    }

    function add() {
        form.setData('steps', [...steps, { key: nextKey, title: emptyTitle, roles: [], users: [] }]);
        setNextKey(nextKey + 1);
    }

    function toggle<T>(list: T[], item: T, on: boolean) {
        return on ? [...list, item] : list.filter((other) => other !== item);
    }

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-6">
            <Card>
                <CardHeader>
                    <CardTitle>{t('workflows.settings')}</CardTitle>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-3">
                    {locales.map((language) => (
                        <FormField
                            key={language}
                            label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                            name={`title-${language}`}
                            required={language === 'en'}
                            autoFocus={language === 'en' && !workflow}
                            value={form.data.title[language]}
                            onChange={(event) =>
                                form.setData({
                                    ...form.data,
                                    title: { ...form.data.title, [language]: event.target.value },
                                    // The handle follows the English name until the workflow exists.
                                    handle:
                                        language === 'en' && !workflow
                                            ? toHandle(event.target.value)
                                            : form.data.handle,
                                })
                            }
                            error={errors[`title.${language}`]}
                        />
                    ))}
                    <FormField
                        label={t('collections.handle')}
                        name="handle"
                        className="font-mono"
                        required
                        disabled={workflow !== undefined}
                        value={form.data.handle}
                        onChange={(event) => form.setData('handle', event.target.value)}
                        error={errors.handle}
                    />
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t('workflows.flow')}</CardTitle>
                    <CardDescription>{t('workflows.flow.description')}</CardDescription>
                </CardHeader>
                <CardContent className="mx-auto flex w-full max-w-2xl flex-col gap-3">
                    <Station
                        icon={<PenLineIcon className="size-4" />}
                        title={t('workflows.start')}
                        description={t('workflows.start.description')}
                    />

                    {steps.map((step, index) => (
                        <div key={step.key} className="flex flex-col gap-3">
                            <Connector />
                            <div className="flex flex-col gap-4 rounded-xl border bg-card p-4 shadow-xs">
                                <div className="flex items-center gap-3">
                                    <span className="flex size-9 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-foreground">
                                        {index + 1}
                                    </span>
                                    <span className="text-sm font-medium">
                                        {t('workflows.step', { number: index + 1 })}
                                    </span>
                                    <span className="ml-auto flex items-center gap-1">
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            disabled={index === 0}
                                            title={t('workflows.step.up')}
                                            aria-label={t('workflows.step.up')}
                                            onClick={() => move(index, -1)}
                                        >
                                            <ArrowUpIcon />
                                        </Button>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            disabled={index === steps.length - 1}
                                            title={t('workflows.step.down')}
                                            aria-label={t('workflows.step.down')}
                                            onClick={() => move(index, 1)}
                                        >
                                            <ArrowDownIcon />
                                        </Button>
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="icon-sm"
                                            disabled={steps.length === 1}
                                            title={t('workflows.step.remove')}
                                            aria-label={t('workflows.step.remove')}
                                            onClick={() =>
                                                form.setData(
                                                    'steps',
                                                    steps.filter((other) => other.key !== step.key),
                                                )
                                            }
                                        >
                                            <Trash2Icon />
                                        </Button>
                                    </span>
                                </div>

                                <div className="grid gap-4 sm:grid-cols-2">
                                    {locales.map((language) => (
                                        <FormField
                                            key={language}
                                            label={`${t('workflows.step.name')} (${t(`locales.${language}`)})`}
                                            name={`step-${step.key}-title-${language}`}
                                            required={language === 'en'}
                                            placeholder={t('workflows.step.name.placeholder')}
                                            value={step.title[language]}
                                            onChange={(event) =>
                                                change(step.key, {
                                                    title: { ...step.title, [language]: event.target.value },
                                                })
                                            }
                                            error={errors[`steps.${index}.title.${language}`]}
                                        />
                                    ))}
                                </div>

                                <fieldset className="flex flex-col gap-2">
                                    <legend className="mb-2 text-sm font-medium">{t('workflows.step.roles')}</legend>
                                    <div className="flex flex-wrap gap-2">
                                        {roles.map((role) => (
                                            <Choice
                                                key={role.handle}
                                                chosen={step.roles.includes(role.handle)}
                                                onChange={(on) =>
                                                    change(step.key, { roles: toggle(step.roles, role.handle, on) })
                                                }
                                            >
                                                {role.title}
                                            </Choice>
                                        ))}
                                        {roles.length === 0 && (
                                            <p className="text-sm text-muted-foreground">{t('workflows.no_roles')}</p>
                                        )}
                                    </div>
                                </fieldset>

                                <fieldset className="flex flex-col gap-2">
                                    <legend className="mb-2 text-sm font-medium">{t('workflows.step.users')}</legend>
                                    <div className="flex flex-wrap gap-2">
                                        {users.map((user) => (
                                            <Choice
                                                key={user.id}
                                                chosen={step.users.includes(user.id)}
                                                onChange={(on) =>
                                                    change(step.key, { users: toggle(step.users, user.id, on) })
                                                }
                                            >
                                                <span title={user.email}>{user.name}</span>
                                            </Choice>
                                        ))}
                                    </div>
                                </fieldset>

                                <p className="text-sm text-muted-foreground">{t('workflows.step.description')}</p>
                                {errors[`steps.${index}.approvers`] && (
                                    <p className="text-sm text-destructive">
                                        {message(errors[`steps.${index}.approvers`] as string)}
                                    </p>
                                )}
                            </div>
                        </div>
                    ))}

                    <Connector />
                    <Button type="button" variant="outline" className="self-center" onClick={add}>
                        <PlusIcon />
                        {t('workflows.step.add')}
                    </Button>
                    {errors.steps && <p className="text-center text-sm text-destructive">{message(errors.steps)}</p>}
                    <Connector />

                    <Station
                        icon={<CircleCheckIcon className="size-4" />}
                        title={t('workflows.end')}
                        description={t('workflows.end.description')}
                    />
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                        <ZapIcon className="size-4 text-muted-foreground" />
                        {t('workflows.bypass')}
                    </CardTitle>
                    <CardDescription>{t('workflows.bypass.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-2">
                    <div className="flex flex-wrap gap-2">
                        {roles.map((role) => (
                            <Choice
                                key={role.handle}
                                chosen={form.data.bypass.includes(role.handle)}
                                onChange={(on) => form.setData('bypass', toggle(form.data.bypass, role.handle, on))}
                            >
                                {role.title}
                            </Choice>
                        ))}
                        {roles.length === 0 && (
                            <p className="text-sm text-muted-foreground">{t('workflows.no_roles')}</p>
                        )}
                    </div>
                    {errors.bypass && <p className="text-sm text-destructive">{message(errors.bypass)}</p>}
                </CardContent>
            </Card>

            <div className="flex flex-wrap gap-3">
                <Button type="submit" disabled={form.processing}>
                    {submitLabel}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button variant="outline" nativeButton={false} render={<Link href="/admin/workflows" />}>
                    {t(workflow ? 'workflows.back' : 'common.cancel')}
                </Button>
                {actions && <div className="ml-auto">{actions}</div>}
            </div>
        </form>
    );
}
