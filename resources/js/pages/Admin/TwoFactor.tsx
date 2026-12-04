import { Form, Head, router } from '@inertiajs/react';
import { ShieldCheckIcon } from 'lucide-react';

import { FormField } from '@/components/form-field';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** Whether signing in asks for a code. */
    enabled: boolean;
    /** What the authenticator app needs, while two-factor sign-in is being set up. */
    setup: { secret: string; qr_code: string } | null;
    /** The recovery codes that haven't been used yet. */
    recovery_codes: string[];
}

export default function TwoFactor({ enabled, setup, recovery_codes }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('two_factor.title')}>
            <Head title={t('two_factor.title')} />

            <Card className="w-full max-w-lg">
                <CardHeader>
                    <CardTitle className="flex flex-wrap items-center gap-3">
                        {t('two_factor.title')}
                        {enabled && (
                            <Badge variant="secondary">
                                <ShieldCheckIcon />
                                {t('two_factor.on')}
                            </Badge>
                        )}
                    </CardTitle>
                    <CardDescription>{t('two_factor.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    {!enabled && !setup && (
                        <div>
                            <Button type="button" onClick={() => router.post('/admin/two-factor')}>
                                {t('two_factor.set_up')}
                            </Button>
                        </div>
                    )}

                    {setup && (
                        <>
                            <p className="text-sm">{t('two_factor.scan')}</p>
                            <img
                                src={`data:image/svg+xml;utf8,${encodeURIComponent(setup.qr_code)}`}
                                alt={t('two_factor.qr_code')}
                                className="size-56 rounded-md border bg-white p-2"
                            />
                            <p className="text-sm text-muted-foreground">
                                {t('two_factor.secret')}{' '}
                                <code className="font-mono break-all text-foreground select-all">{setup.secret}</code>
                            </p>

                            <Form
                                action="/admin/two-factor"
                                method="put"
                                resetOnError
                                options={{ preserveScroll: true }}
                                className="flex flex-col gap-4"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <FormField
                                            label={t('two_factor.code')}
                                            name="code"
                                            inputMode="numeric"
                                            autoComplete="one-time-code"
                                            required
                                            error={errors.code}
                                        />
                                        <p className="text-sm text-muted-foreground">
                                            {t('two_factor.confirm.description')}
                                        </p>
                                        <div>
                                            <Button type="submit" disabled={processing}>
                                                {t('two_factor.confirm')}
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </>
                    )}
                </CardContent>
            </Card>

            {enabled && (
                <>
                    <Card className="w-full max-w-lg">
                        <CardHeader>
                            <CardTitle>{t('two_factor.recovery_codes')}</CardTitle>
                            <CardDescription>{t('two_factor.recovery_codes.description')}</CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            {recovery_codes.length === 0 ? (
                                <p className="text-sm text-muted-foreground">{t('two_factor.recovery_codes.empty')}</p>
                            ) : (
                                <ul className="grid grid-cols-2 gap-x-6 gap-y-1 rounded-md border bg-muted/40 p-4 font-mono text-sm select-all">
                                    {recovery_codes.map((code) => (
                                        <li key={code}>{code}</li>
                                    ))}
                                </ul>
                            )}
                            <div>
                                <Button
                                    type="button"
                                    variant="outline"
                                    onClick={() =>
                                        router.post('/admin/two-factor/recovery-codes', {}, { preserveScroll: true })
                                    }
                                >
                                    {t('two_factor.recovery_codes.renew')}
                                </Button>
                            </div>
                        </CardContent>
                    </Card>

                    <Card className="w-full max-w-lg">
                        <CardHeader>
                            <CardTitle>{t('two_factor.turn_off')}</CardTitle>
                            <CardDescription>{t('two_factor.turn_off.description')}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <Form
                                action="/admin/two-factor"
                                method="delete"
                                resetOnError
                                options={{ preserveScroll: true }}
                                className="flex flex-col gap-4"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <FormField
                                            label={t('passwords.current')}
                                            name="current_password"
                                            type="password"
                                            autoComplete="current-password"
                                            required
                                            error={errors.current_password}
                                        />
                                        <div>
                                            <Button type="submit" variant="destructive" disabled={processing}>
                                                {t('two_factor.turn_off')}
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </CardContent>
                    </Card>
                </>
            )}
        </AdminLayout>
    );
}
