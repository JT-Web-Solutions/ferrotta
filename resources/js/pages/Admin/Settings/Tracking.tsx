import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { FormField } from '@/components/form-field';
import { SettingsPage } from '@/components/settings-page';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { useTranslation } from '@/lib/i18n';

interface Props {
    tracking: {
        matomo?: { url: string; site_id: string; without_consent?: boolean };
        fathom?: { site_id: string; without_consent?: boolean };
        google_analytics?: { id: string };
        /** The address of each website's privacy policy, by the website's handle. */
        privacy?: Record<string, string>;
    };
    websites: { handle: string; name: string }[];
}

export default function Tracking({ tracking, websites }: Props) {
    const { t } = useTranslation();
    const form = useForm({
        matomo_url: tracking.matomo?.url ?? '',
        matomo_site_id: tracking.matomo?.site_id ?? '',
        matomo_without_consent: tracking.matomo?.without_consent ?? false,
        fathom_site_id: tracking.fathom?.site_id ?? '',
        fathom_without_consent: tracking.fathom?.without_consent ?? false,
        google_analytics_id: tracking.google_analytics?.id ?? '',
        privacy: Object.fromEntries(websites.map(({ handle }) => [handle, tracking.privacy?.[handle] ?? ''])),
    });
    // The server names a website's field by its handle, which the form's own type can't list.
    const errors = form.errors as Record<string, string | undefined>;

    function submit(event: FormEvent) {
        event.preventDefault();
        form.put('/admin/settings/tracking', { preserveScroll: true });
    }

    return (
        <SettingsPage title={t('settings.tracking.title')}>
            <form onSubmit={submit} data-save noValidate className="contents">
                <Card className="w-full max-w-2xl">
                    <CardHeader>
                        <CardTitle>Matomo</CardTitle>
                        <CardDescription>
                            {t('settings.tracking.description')} {t('settings.tracking.matomo.description')}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        <FormField
                            label={t('settings.tracking.matomo.url')}
                            name="matomo_url"
                            type="url"
                            placeholder="https://"
                            value={form.data.matomo_url}
                            onChange={(event) => form.setData('matomo_url', event.target.value)}
                            error={errors.matomo_url}
                        />
                        <div className="max-w-xs">
                            <FormField
                                label={t('settings.tracking.matomo.site_id')}
                                name="matomo_site_id"
                                inputMode="numeric"
                                value={form.data.matomo_site_id}
                                onChange={(event) => form.setData('matomo_site_id', event.target.value)}
                                error={errors.matomo_site_id}
                            />
                        </div>
                        <div className="flex flex-col gap-2">
                            <div className="flex items-center gap-3">
                                <Switch
                                    id="matomo_without_consent"
                                    checked={form.data.matomo_without_consent}
                                    onCheckedChange={(wanted) => form.setData('matomo_without_consent', wanted)}
                                    aria-describedby="matomo_without_consent-hint"
                                />
                                <Label htmlFor="matomo_without_consent">{t('settings.tracking.without_consent')}</Label>
                            </div>
                            <p id="matomo_without_consent-hint" className="text-sm text-muted-foreground">
                                {t('settings.tracking.matomo.without_consent.description')}
                            </p>
                        </div>
                    </CardContent>
                </Card>

                <Card className="w-full max-w-2xl">
                    <CardHeader>
                        <CardTitle>Fathom Analytics</CardTitle>
                        <CardDescription>{t('settings.tracking.fathom.description')}</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        <div className="max-w-xs">
                            <FormField
                                label={t('settings.tracking.fathom.site_id')}
                                name="fathom_site_id"
                                value={form.data.fathom_site_id}
                                onChange={(event) => form.setData('fathom_site_id', event.target.value)}
                                error={errors.fathom_site_id}
                            />
                        </div>
                        <div className="flex flex-col gap-2">
                            <div className="flex items-center gap-3">
                                <Switch
                                    id="fathom_without_consent"
                                    checked={form.data.fathom_without_consent}
                                    onCheckedChange={(wanted) => form.setData('fathom_without_consent', wanted)}
                                    aria-describedby="fathom_without_consent-hint"
                                />
                                <Label htmlFor="fathom_without_consent">{t('settings.tracking.without_consent')}</Label>
                            </div>
                            <p id="fathom_without_consent-hint" className="text-sm text-muted-foreground">
                                {t('settings.tracking.fathom.without_consent.description')}
                            </p>
                        </div>
                    </CardContent>
                </Card>

                <Card className="w-full max-w-2xl">
                    <CardHeader>
                        <CardTitle>Google Analytics</CardTitle>
                        <CardDescription>{t('settings.tracking.google_analytics.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div className="max-w-xs">
                            <FormField
                                label={t('settings.tracking.google_analytics.id')}
                                name="google_analytics_id"
                                placeholder="G-"
                                value={form.data.google_analytics_id}
                                onChange={(event) => form.setData('google_analytics_id', event.target.value)}
                                error={errors.google_analytics_id}
                            />
                        </div>
                    </CardContent>
                </Card>

                <Card className="w-full max-w-2xl">
                    <CardHeader>
                        <CardTitle>{t('settings.tracking.consent')}</CardTitle>
                        <CardDescription>{t('settings.tracking.consent.description')}</CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-5">
                        {websites.map((website) => (
                            <FormField
                                key={website.handle}
                                label={
                                    websites.length > 1
                                        ? t('settings.tracking.privacy.of', { website: website.name })
                                        : t('settings.tracking.privacy')
                                }
                                name={`privacy-${website.handle}`}
                                value={form.data.privacy[website.handle] ?? ''}
                                onChange={(event) =>
                                    form.setData('privacy', {
                                        ...form.data.privacy,
                                        [website.handle]: event.target.value,
                                    })
                                }
                                error={errors[`privacy.${website.handle}`]}
                            />
                        ))}
                        <p className="-mt-3 text-sm text-muted-foreground">
                            {t('settings.tracking.privacy.description')}
                        </p>
                    </CardContent>
                </Card>

                <div>
                    <Button type="submit" disabled={form.processing}>
                        {t('common.save')}
                        <ShortcutHint shortcut="s" />
                    </Button>
                </div>
            </form>
        </SettingsPage>
    );
}
