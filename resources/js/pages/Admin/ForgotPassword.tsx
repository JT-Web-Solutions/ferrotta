import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

export default function ForgotPassword() {
    const { t } = useTranslation();

    return (
        <GuestLayout title={t('passwords.forgot.title')} description={t('passwords.forgot.description')}>
            <Form action="/admin/forgot-password" method="post" resetOnSuccess className="flex flex-col gap-4">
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

                        <Button type="submit" disabled={processing}>
                            {t('passwords.forgot.submit')}
                        </Button>
                    </>
                )}
            </Form>

            <Link
                href="/admin/login"
                className="text-center text-sm text-muted-foreground underline-offset-4 hover:underline"
            >
                {t('auth.back_to_login')}
            </Link>
        </GuestLayout>
    );
}
