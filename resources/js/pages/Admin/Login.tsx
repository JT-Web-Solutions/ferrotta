import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

export default function Login() {
    const { t } = useTranslation();

    return (
        <GuestLayout title={t('auth.login.title')} description={t('auth.login.description')}>
            <Form action="/admin/login" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField
                            label={t('auth.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            autoFocus
                            required
                            error={errors.email}
                        />
                        <FormField
                            label={t('auth.password')}
                            name="password"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />

                        <div className="flex items-center justify-between gap-4">
                            <Label className="font-normal">
                                <Checkbox name="remember" />
                                {t('auth.remember')}
                            </Label>
                            <Link
                                href="/admin/forgot-password"
                                className="text-sm text-muted-foreground underline-offset-4 hover:underline"
                            >
                                {t('auth.forgot_password')}
                            </Link>
                        </div>

                        <Button type="submit" disabled={processing}>
                            {t('auth.login.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
