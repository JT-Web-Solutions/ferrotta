import { usePage } from '@inertiajs/react';

import { SettingsPage } from '@/components/settings-page';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

interface Props {
    version: string;
    /** The text of `LICENSE.md`, or nothing when the installation doesn't have the file. */
    license: string | null;
}

export default function License({ version, license }: Props) {
    const { t } = useTranslation();
    const { name } = usePage<SharedProps>().props;

    return (
        <SettingsPage title={t('settings.license.title')}>
            <Card className="w-full max-w-3xl">
                <CardHeader>
                    <CardTitle>{t('settings.license.title')}</CardTitle>
                    <CardDescription>{t('settings.license.description', { name, version })}</CardDescription>
                </CardHeader>
                <CardContent>
                    {license === null ? (
                        <p className="text-sm text-muted-foreground">{t('settings.license.missing')}</p>
                    ) : (
                        <pre className="rounded-lg border bg-muted p-4 text-sm leading-relaxed whitespace-pre-wrap">
                            {license}
                        </pre>
                    )}
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
