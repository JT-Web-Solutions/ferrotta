import { router, useForm } from '@inertiajs/react';
import { FlameIcon, Trash2Icon } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { FormField } from '@/components/form-field';
import { SettingsPage } from '@/components/settings-page';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { useTranslation } from '@/lib/i18n';

interface Props {
    cache: { enabled: boolean; minutes: number };
    /** The longest a page may be kept, in minutes. */
    max_minutes: number;
}

export default function Cache({ cache, max_minutes }: Props) {
    const { t } = useTranslation();
    const form = useForm({ enabled: cache.enabled, minutes: String(cache.minutes) });
    const [working, setWorking] = useState(false);

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/settings/cache', { preserveScroll: true });
    }

    function act(method: 'post' | 'delete') {
        router[method](
            '/admin/settings/cache/pages',
            {},
            {
                preserveScroll: true,
                onStart: () => setWorking(true),
                onFinish: () => setWorking(false),
            },
        );
    }

    return (
        <SettingsPage title={t('settings.cache.title')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.cache.title')}</CardTitle>
                    <CardDescription>{t('settings.cache.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} data-save noValidate className="flex flex-col gap-5">
                        <div className="flex items-center gap-3">
                            <Switch
                                id="enabled"
                                checked={form.data.enabled}
                                onCheckedChange={(enabled) => form.setData('enabled', enabled)}
                            />
                            <Label htmlFor="enabled">{t('settings.cache.enabled')}</Label>
                        </div>

                        <div className="flex max-w-xs flex-col gap-2">
                            <FormField
                                label={t('settings.cache.minutes')}
                                name="minutes"
                                type="number"
                                min={1}
                                max={max_minutes}
                                inputMode="numeric"
                                value={form.data.minutes}
                                onChange={(event) => form.setData('minutes', event.target.value)}
                                error={form.errors.minutes}
                            />
                        </div>
                        <p className="-mt-3 text-sm text-muted-foreground">{t('settings.cache.minutes.description')}</p>

                        <div>
                            <Button type="submit" disabled={form.processing}>
                                {t('common.save')}
                                <ShortcutHint shortcut="s" />
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.cache.actions')}</CardTitle>
                    <CardDescription>{t('settings.cache.actions.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-3">
                    <div className="flex flex-wrap gap-3">
                        <Button type="button" variant="outline" disabled={working} onClick={() => act('delete')}>
                            <Trash2Icon />
                            {t('settings.cache.clear')}
                        </Button>
                        <Button
                            type="button"
                            variant="outline"
                            disabled={working || !cache.enabled}
                            onClick={() => act('post')}
                        >
                            <FlameIcon />
                            {t('settings.cache.warm')}
                        </Button>
                    </div>
                    {!cache.enabled && (
                        <p className="text-sm text-muted-foreground">{t('settings.cache.warm.unavailable')}</p>
                    )}
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
