import { Form, Link } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

interface Props {
    token: string;
    email: string;
    /** Whether the link was already used, is older than an hour, or was never valid. */
    expired: boolean;
}

export default function ResetPassword({ token, email, expired }: Props) {
    const { t } = useTranslation();

    if (expired) {
        return (
            <GuestLayout title={t('passwords.reset.title')} description={t('passwords.token')}>
                <Button nativeButton={false} render={<Link href="/admin/forgot-password" />}>
                    {t('passwords.request_new')}
                </Button>
            </GuestLayout>
        );
    }

    return (
        <GuestLayout title={t('passwords.reset.title')} description={t('passwords.reset.description')}>
            <Form
                action="/admin/reset-password"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={token} />
                        <FormField
                            label={t('auth.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            defaultValue={email}
                            readOnly
                            error={errors.email}
                        />
                        <FormField
                            label={t('passwords.new')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            autoFocus
                            required
                            error={errors.password}
                        />
                        <FormField
                            label={t('passwords.confirm')}
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />

                        <Button type="submit" disabled={processing}>
                            {t('passwords.reset.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
