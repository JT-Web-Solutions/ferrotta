import { router, useForm } from '@inertiajs/react';
import { KeyRoundIcon, Trash2Icon, WebhookIcon } from 'lucide-react';
import type { FormEvent } from 'react';

import { FormField } from '@/components/form-field';
import { SettingsPage } from '@/components/settings-page';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** Whether everyone may read what's published, without a token. */
    public: boolean;
    tokens: { id: number; name: string; last_used_at: string | null; created_at: string }[];
    /** A token that was just made. It's shown this once and can't be read again. */
    token: string | null;
    /** The address the API answers at. */
    url: string;
    /** Where previews open when the site is built elsewhere. */
    preview_url: string | null;
    webhooks: { id: number; url: string; last_status: number | null; last_sent_at: string | null }[];
    /** The secret of a webhook that was just set up. It's shown this once and can't be read again. */
    webhook_secret: string | null;
}

export default function Api({
    public: open,
    tokens,
    token,
    url,
    preview_url: previewUrl,
    webhooks,
    webhook_secret: webhookSecret,
}: Props) {
    const { t, locale } = useTranslation();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const form = useForm({ name: '' });

    const preview = useForm({ preview_url: previewUrl ?? '' });
    const webhook = useForm({ url: '' });

    function savePreview(event: FormEvent) {
        event.preventDefault();
        preview.put('/admin/settings/api', { preserveScroll: true });
    }

    function addWebhook(event: FormEvent) {
        event.preventDefault();
        webhook.post('/admin/settings/api/webhooks', { preserveScroll: true, onSuccess: () => webhook.reset() });
    }

    function result(sent: Props['webhooks'][number]) {
        if (!sent.last_sent_at) {
            return t('settings.api.webhooks.never');
        }

        const at = dates.format(new Date(sent.last_sent_at));

        return sent.last_status === null
            ? t('settings.api.webhooks.unreachable', { at })
            : t('settings.api.webhooks.answered', { status: sent.last_status, at });
    }

    function create(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/settings/api/tokens', { preserveScroll: true, onSuccess: () => form.reset() });
    }

    return (
        <SettingsPage title={t('settings.api.title')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.api.title')}</CardTitle>
                    <CardDescription>{t('settings.api.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-5">
                    <p className="text-sm">
                        {t('settings.api.url')} <code className="font-mono break-all select-all">{url}</code>
                    </p>

                    <div className="flex flex-col gap-2">
                        <div className="flex items-center gap-3">
                            <Switch
                                id="public"
                                checked={open}
                                onCheckedChange={(wanted) =>
                                    router.put('/admin/settings/api', { public: wanted }, { preserveScroll: true })
                                }
                                aria-describedby="public-hint"
                            />
                            <Label htmlFor="public">{t('settings.api.public')}</Label>
                        </div>
                        <p id="public-hint" className="text-sm text-muted-foreground">
                            {t('settings.api.public.description')}
                        </p>
                    </div>
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.api.tokens')}</CardTitle>
                    <CardDescription>{t('settings.api.tokens.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-5">
                    {token && (
                        <div role="status" className="flex flex-col gap-2 rounded-lg border bg-muted p-4 text-sm">
                            <p className="font-medium">{t('settings.api.tokens.created')}</p>
                            <code className="font-mono break-all select-all">{token}</code>
                        </div>
                    )}

                    {tokens.length > 0 && (
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('settings.api.tokens.name')}</TableHead>
                                    <TableHead>{t('settings.api.tokens.last_used')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {tokens.map((known) => (
                                    <TableRow key={known.id}>
                                        <TableCell className="font-medium">{known.name}</TableCell>
                                        <TableCell className="text-muted-foreground">
                                            {known.last_used_at
                                                ? dates.format(new Date(known.last_used_at))
                                                : t('settings.api.tokens.never')}
                                        </TableCell>
                                        <TableCell className="w-px text-right">
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="sm"
                                                onClick={() =>
                                                    router.delete(`/admin/settings/api/tokens/${known.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                            >
                                                <Trash2Icon />
                                                {t('settings.api.tokens.delete')}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    )}

                    <form onSubmit={create} noValidate className="flex flex-wrap items-end gap-3">
                        <div className="w-full max-w-xs">
                            <FormField
                                label={t('settings.api.tokens.name')}
                                name="name"
                                placeholder={t('settings.api.tokens.name.placeholder')}
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                error={form.errors.name}
                            />
                        </div>
                        <Button type="submit" disabled={form.processing}>
                            <KeyRoundIcon />
                            {t('settings.api.tokens.create')}
                        </Button>
                    </form>
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.api.webhooks')}</CardTitle>
                    <CardDescription>{t('settings.api.webhooks.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-5">
                    {webhookSecret && (
                        <div role="status" className="flex flex-col gap-2 rounded-lg border bg-muted p-4 text-sm">
                            <p className="font-medium">{t('settings.api.webhooks.created')}</p>
                            <code className="font-mono break-all select-all">{webhookSecret}</code>
                        </div>
                    )}

                    {webhooks.length > 0 && (
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('settings.api.webhooks.url')}</TableHead>
                                    <TableHead>{t('settings.api.webhooks.last')}</TableHead>
                                    <TableHead />
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {webhooks.map((known) => (
                                    <TableRow key={known.id}>
                                        <TableCell className="font-medium break-all whitespace-normal">
                                            {known.url}
                                        </TableCell>
                                        <TableCell className="text-muted-foreground">{result(known)}</TableCell>
                                        <TableCell className="w-px text-right">
                                            <Button
                                                type="button"
                                                variant="ghost"
                                                size="sm"
                                                onClick={() =>
                                                    router.delete(`/admin/settings/api/webhooks/${known.id}`, {
                                                        preserveScroll: true,
                                                    })
                                                }
                                            >
                                                <Trash2Icon />
                                                {t('settings.api.tokens.delete')}
                                            </Button>
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    )}

                    <form onSubmit={addWebhook} noValidate className="flex flex-wrap items-end gap-3">
                        <div className="w-full max-w-sm">
                            <FormField
                                label={t('settings.api.webhooks.url')}
                                name="url"
                                type="url"
                                placeholder="https://"
                                value={webhook.data.url}
                                onChange={(event) => webhook.setData('url', event.target.value)}
                                error={webhook.errors.url}
                            />
                        </div>
                        <Button type="submit" disabled={webhook.processing}>
                            <WebhookIcon />
                            {t('settings.api.webhooks.create')}
                        </Button>
                    </form>
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.api.preview')}</CardTitle>
                    <CardDescription>{t('settings.api.preview.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={savePreview} noValidate className="flex flex-col gap-3">
                        <FormField
                            label={t('settings.api.preview.url')}
                            name="preview_url"
                            type="url"
                            placeholder="https://example.com/api/preview?collection={collection}&id={id}&token={token}"
                            value={preview.data.preview_url}
                            onChange={(event) => preview.setData('preview_url', event.target.value)}
                            error={preview.errors.preview_url}
                        />
                        <p className="text-sm text-muted-foreground">{t('settings.api.preview.hint')}</p>
                        <div>
                            <Button type="submit" disabled={preview.processing}>
                                {t('settings.api.preview.save')}
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
