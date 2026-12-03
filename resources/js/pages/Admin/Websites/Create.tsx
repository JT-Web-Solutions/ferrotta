import { SettingsPage } from '@/components/settings-page';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { WebsiteForm } from '@/components/website-form';
import { useTranslation } from '@/lib/i18n';

export default function Create() {
    const { t } = useTranslation();

    return (
        <SettingsPage title={t('websites.create')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('websites.create')}</CardTitle>
                    <CardDescription>{t('websites.create.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <WebsiteForm submitLabel={t('websites.create.submit')} />
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
