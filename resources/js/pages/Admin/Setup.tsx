import { Form } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import GuestLayout from '@/layouts/guest-layout';
import { useTranslation } from '@/lib/i18n';

/** Shown instead of the sign-in page while the installation has no user at all. */
export default function Setup() {
    const { locale, t } = useTranslation();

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

                        <div className="flex flex-col gap-1.5">
                            <Label htmlFor="language">{t('setup.language')}</Label>
                            <NativeSelect id="language" name="language" defaultValue={locale} className="w-full">
                                <NativeSelectOption value="en">English</NativeSelectOption>
                                <NativeSelectOption value="de">Deutsch</NativeSelectOption>
                            </NativeSelect>
                            <p className="text-sm text-muted-foreground">{t('setup.language_hint')}</p>
                        </div>

                        <div className="flex flex-col gap-1.5">
                            <Label className="font-normal">
                                <Checkbox name="example_website" defaultChecked />
                                {t('setup.example_website')}
                            </Label>
                            <p className="text-sm text-muted-foreground">{t('setup.example_website_hint')}</p>
                        </div>

                        <Button type="submit" disabled={processing}>
                            {t('setup.submit')}
                        </Button>
                    </>
                )}
            </Form>
        </GuestLayout>
    );
}
