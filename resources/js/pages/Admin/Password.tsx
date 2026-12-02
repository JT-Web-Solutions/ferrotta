import { Form, Head } from '@inertiajs/react';

import { FormField } from '@/components/form-field';
import { StatusMessage } from '@/components/status-message';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';

export default function Password() {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('passwords.change.title')}>
            <Head title={t('passwords.change.title')} />

            <Card className="w-full max-w-lg">
                <CardHeader>
                    <CardTitle>{t('passwords.change.title')}</CardTitle>
                    <CardDescription>{t('passwords.change.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    <StatusMessage />

                    <Form
                        action="/admin/password"
                        method="put"
                        resetOnSuccess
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
                                <FormField
                                    label={t('passwords.new')}
                                    name="password"
                                    type="password"
                                    autoComplete="new-password"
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

                                <div>
                                    <Button type="submit" disabled={processing}>
                                        {t('passwords.change.submit')}
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
