import { router, useForm, usePage } from '@inertiajs/react';
import { Trash2Icon, UploadIcon } from 'lucide-react';
import type { FormEvent } from 'react';

import { SettingsPage } from '@/components/settings-page';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function Logo() {
    const { t, message } = useTranslation();
    const { logo, name } = usePage<SharedProps>().props;
    const form = useForm<{ file: File | null }>({ file: null });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();

        const fields = event.currentTarget;

        form.post('/admin/settings/logo', {
            preserveScroll: true,
            forceFormData: true,
            onSuccess: () => {
                form.reset();
                fields.reset();
            },
        });
    }

    return (
        <SettingsPage title={t('settings.logo.title')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.logo.title')}</CardTitle>
                    <CardDescription>{t('settings.logo.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-6">
                    <div className="flex flex-col gap-2">
                        <p className="text-sm font-medium">{t('settings.logo.current')}</p>
                        <div className="flex min-h-28 items-center justify-center rounded-lg border bg-muted/40 p-6">
                            {logo ? (
                                <img src={logo} alt={name} className="max-h-16 max-w-56 object-contain" />
                            ) : (
                                <p className="text-sm text-muted-foreground">{t('settings.logo.none')}</p>
                            )}
                        </div>
                    </div>

                    <form onSubmit={submit} noValidate className="flex flex-col gap-3">
                        <Label htmlFor="file">{t('settings.logo.choose')}</Label>
                        <Input
                            id="file"
                            type="file"
                            accept="image/png,image/jpeg,image/webp,image/gif,image/svg+xml,.svg"
                            aria-invalid={form.errors.file ? true : undefined}
                            onChange={(event) => form.setData('file', event.target.files?.[0] ?? null)}
                        />
                        {form.errors.file ? (
                            <p className="text-sm text-destructive">{message(form.errors.file)}</p>
                        ) : (
                            <p className="text-sm text-muted-foreground">{t('settings.logo.hint')}</p>
                        )}

                        <div className="mt-2 flex flex-wrap justify-between gap-3">
                            <Button type="submit" disabled={form.processing || !form.data.file}>
                                <UploadIcon />
                                {t(logo ? 'settings.logo.replace' : 'settings.logo.upload')}
                            </Button>
                            {logo && (
                                <Button
                                    type="button"
                                    variant="ghost"
                                    onClick={() => router.delete('/admin/settings/logo', { preserveScroll: true })}
                                >
                                    <Trash2Icon />
                                    {t('settings.logo.remove')}
                                </Button>
                            )}
                        </div>
                    </form>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
