import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

export default function TwoFactorChallenge() {
    const { t } = useTranslation();

    return (
        <GuestLayout title={t('two_factor.challenge.title')} description={t('two_factor.challenge.description')}>
            <Form action="/admin/two-factor-challenge" method="post" resetOnError className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <FormField
                            label={t('two_factor.code')}
                            name="code"
                            autoComplete="one-time-code"
                            autoFocus
                            required
                            error={errors.code}
                        />
                        <p className="text-sm text-muted-foreground">{t('two_factor.challenge.recovery')}</p>

                        <Button type="submit" disabled={processing}>
                            {t('auth.login.submit')}
                        </Button>

                        <Link
                            href="/admin/login"
                            className="text-center text-sm text-muted-foreground underline-offset-4 hover:underline"
                        >
                            {t('two_factor.challenge.back')}
                        </Link>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
