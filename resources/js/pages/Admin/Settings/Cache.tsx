import { Deferred, router, useForm, usePoll } from '@inertiajs/react';
import { FlameIcon, Trash2Icon } from 'lucide-react';
import { type FormEvent, useEffect, useRef, useState } from 'react';

import { FormField } from '@/components/form-field';
import { SettingsPage } from '@/components/settings-page';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { useTranslation } from '@/lib/i18n';

interface Props {
    cache: { enabled: boolean; minutes: number; pictures: boolean };
    /** The longest a page may be kept, in minutes. */
    max_minutes: number;
    /** A warming waiting for the queue (`total` 0) or under way. */
    warming: { done: number; total: number; since: number } | null;
    warmed: { pages: number; at: number; seconds: number } | null;
    /** The last time the smaller copies of pictures were made ahead of time; `finished` is null while it runs. */
    pictures: {
        done: number;
        failed: number;
        total: number;
        since: number;
        finished: number | null;
        cancelled: boolean;
    } | null;
    stored?: { pages: number; of: number };
    variants?: { variants: number; pictures: number };
}

export default function Cache({ cache, max_minutes, warming, warmed, pictures, stored, variants }: Props) {
    const { t, locale } = useTranslation();
    const numbers = new Intl.NumberFormat(locale);
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const { start, stop } = usePoll(2000, { only: ['warming', 'warmed', 'pictures'] }, { autoStart: false });
    const isMakingPictures = pictures !== null && pictures.finished === null;
    const isWarming = warming !== null || isMakingPictures;
    const wasWarming = useRef(isWarming);

    useEffect(() => {
        if (isWarming) {
            start();
        } else {
            stop();

            // The pages and pictures the warming stored are worth counting again once it's done.
            if (wasWarming.current) {
                router.reload({ only: ['stored', 'variants'] });
            }
        }

        wasWarming.current = isWarming;
        // `start` and `stop` change with every render, and only the warming starting or ending matters.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [isWarming]);
    const form = useForm({ enabled: cache.enabled, minutes: String(cache.minutes), pictures: cache.pictures });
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

                        <div className="flex flex-col gap-2">
                            <div className="flex items-center gap-3">
                                <Switch
                                    id="pictures"
                                    checked={form.data.pictures}
                                    onCheckedChange={(pictures) => form.setData('pictures', pictures)}
                                />
                                <Label htmlFor="pictures">{t('settings.cache.pictures')}</Label>
                            </div>
                            <p className="text-sm text-muted-foreground">{t('settings.cache.pictures.description')}</p>
                        </div>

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
                            disabled={working || !cache.enabled || isWarming}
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
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.cache.status')}</CardTitle>
                </CardHeader>
                <CardContent className="flex flex-col gap-4 text-sm">
                    <div className="flex flex-col gap-1">
                        <span className="font-medium">{t('settings.cache.status.pages')}</span>
                        <Deferred
                            data="stored"
                            fallback={
                                <span className="text-muted-foreground">{t('settings.cache.status.counting')}</span>
                            }
                        >
                            <span>
                                {stored &&
                                    t('settings.cache.status.stored', {
                                        pages: numbers.format(stored.pages),
                                        of: numbers.format(stored.of),
                                    })}
                            </span>
                        </Deferred>
                    </div>

                    <div className="flex flex-col gap-1">
                        <span className="font-medium">{t('settings.cache.status.warming')}</span>
                        {warming && warming.total === 0 && (
                            <span>
                                {t('settings.cache.status.waiting', { since: dates.format(warming.since * 1000) })}
                            </span>
                        )}
                        {warming && warming.total > 0 && (
                            <>
                                <span>
                                    {t('settings.cache.status.progress', {
                                        done: numbers.format(warming.done),
                                        total: numbers.format(warming.total),
                                    })}
                                </span>
                                <div className="h-2 w-full overflow-hidden rounded-full bg-muted">
                                    <div
                                        className="h-full bg-primary transition-all"
                                        style={{ width: `${(100 * warming.done) / warming.total}%` }}
                                    />
                                </div>
                            </>
                        )}
                        {!warming && warmed && (
                            <span>
                                {t('settings.cache.status.warmed', {
                                    at: dates.format(warmed.at * 1000),
                                    pages: numbers.format(warmed.pages),
                                    seconds: numbers.format(warmed.seconds),
                                })}
                            </span>
                        )}
                        {!warming && !warmed && (
                            <span className="text-muted-foreground">{t('settings.cache.status.never')}</span>
                        )}
                    </div>

                    <div className="flex flex-col gap-1">
                        <span className="font-medium">{t('settings.cache.status.images')}</span>
                        <Deferred
                            data="variants"
                            fallback={
                                <span className="text-muted-foreground">{t('settings.cache.status.counting')}</span>
                            }
                        >
                            <span>
                                {variants &&
                                    t('settings.cache.status.variants', {
                                        variants: numbers.format(variants.variants),
                                        pictures: numbers.format(variants.pictures),
                                    })}
                            </span>
                        </Deferred>
                        {pictures && pictures.finished === null && (
                            <>
                                <span>
                                    {t('settings.cache.status.pictures.progress', {
                                        done: numbers.format(pictures.done),
                                        total: numbers.format(pictures.total),
                                    })}
                                </span>
                                <div className="h-2 w-full overflow-hidden rounded-full bg-muted">
                                    <div
                                        className="h-full bg-primary transition-all"
                                        style={{ width: `${(100 * pictures.done) / pictures.total}%` }}
                                    />
                                </div>
                            </>
                        )}
                        {pictures && pictures.cancelled && pictures.finished !== null && (
                            <span>
                                {t('settings.cache.status.pictures.cancelled', {
                                    at: dates.format(pictures.finished * 1000),
                                    done: numbers.format(pictures.done),
                                    total: numbers.format(pictures.total),
                                })}
                            </span>
                        )}
                        {pictures && !pictures.cancelled && pictures.finished !== null && (
                            <span>
                                {t('settings.cache.status.pictures.warmed', {
                                    at: dates.format(pictures.finished * 1000),
                                    total: numbers.format(pictures.total),
                                })}
                                {pictures.failed > 0 &&
                                    ` ${t('settings.cache.status.pictures.failed', { failed: numbers.format(pictures.failed) })}`}
                            </span>
                        )}
                        <span className="text-muted-foreground">{t('settings.cache.status.images.description')}</span>
                    </div>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
