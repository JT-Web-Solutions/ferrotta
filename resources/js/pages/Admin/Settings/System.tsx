import { SettingsPage } from '@/components/settings-page';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { type TranslationKey, useTranslation } from '@/lib/i18n';

interface Props {
    /** Facts that belong together. Titles and labels are translation keys. */
    groups: { title: TranslationKey; facts: { label: TranslationKey; value: string }[] }[];
}

export default function System({ groups }: Props) {
    const { t } = useTranslation();

    /** The server says yes and no as `true` and `false`. */
    const shown = (value: string) =>
        value === 'true' ? t('settings.system.yes') : value === 'false' ? t('settings.system.no') : value;

    return (
        <SettingsPage title={t('settings.system.title')}>
            <p className="max-w-2xl text-sm text-muted-foreground">{t('settings.system.description')}</p>

            <div className="grid max-w-5xl items-start gap-6 lg:grid-cols-2">
                {groups.map((group) => (
                    <Card key={group.title}>
                        <CardHeader>
                            <CardTitle>{t(group.title)}</CardTitle>
                            <CardDescription className="sr-only">{t('settings.system.description')}</CardDescription>
                        </CardHeader>
                        <CardContent>
                            <dl className="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-x-4 gap-y-2.5 text-sm">
                                {group.facts.map((fact) => (
                                    <div key={fact.label} className="contents">
                                        <dt className="text-muted-foreground">{t(fact.label)}</dt>
                                        <dd className="font-mono break-all">{shown(fact.value)}</dd>
                                    </div>
                                ))}
                            </dl>
                        </CardContent>
                    </Card>
                ))}
            </div>
        </SettingsPage>
    );
}
