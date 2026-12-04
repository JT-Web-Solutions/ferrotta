import { Form } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

/** Shown instead of the sign-in page while the installation has no user at all. */
export default function Setup() {
    const { t } = useTranslation();

    return (
        <GuestLayout title={t('setup.title')} description={t('setup.description')}>
            <Form
                action="/admin/setup"
                method="post"
                resetOnError={['password', 'password_confirmation']}
                className="flex flex-col gap-4"
            >
                {({ errors, processing }) => (
                    <>
                        <FormField
                            label={t('users.name')}
                            name="name"
                            autoComplete="name"
                            autoFocus
                            required
                            error={errors.name}
                        />
                        <FormField
                            label={t('auth.email')}
                            name="email"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <FormField
                            label={t('setup.password')}
                            name="password"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password}
                        />
                        <FormField
                            label={t('setup.password_confirmation')}
                            name="password_confirmation"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />

                        <Button type="submit" disabled={processing}>
                            {t('setup.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
