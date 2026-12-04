import { router } from '@inertiajs/react';
import { RefreshCwIcon } from 'lucide-react';
import { useState } from 'react';

import { SettingsPage } from '@/components/settings-page';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** What searches the site: `database`, or the name of a search service such as `meilisearch`. */
    engine: string;
    /** How many pages the search knows. */
    documents: number;
}

export default function Search({ engine, documents }: Props) {
    const { t } = useTranslation();
    const [working, setWorking] = useState(false);

    return (
        <SettingsPage title={t('settings.search.title')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.search.title')}</CardTitle>
                    <CardDescription>{t('settings.search.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-5">
                    <dl className="grid grid-cols-[minmax(0,2fr)_minmax(0,3fr)] gap-x-4 gap-y-2.5 text-sm">
                        <dt className="text-muted-foreground">{t('settings.search.engine')}</dt>
                        <dd>{engine === 'database' ? t('settings.search.engine.database') : engine}</dd>
                        <dt className="text-muted-foreground">{t('settings.search.documents')}</dt>
                        <dd className="tabular-nums">{documents}</dd>
                    </dl>
                    <p className="text-sm text-muted-foreground">
                        {t(engine === 'database' ? 'settings.search.database' : 'settings.search.service')}
                    </p>
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.search.rebuild')}</CardTitle>
                    <CardDescription>{t('settings.search.rebuild.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <Button
                        type="button"
                        variant="outline"
                        disabled={working}
                        onClick={() =>
                            router.post(
                                '/admin/settings/search/index',
                                {},
                                {
                                    preserveScroll: true,
                                    onStart: () => setWorking(true),
                                    onFinish: () => setWorking(false),
                                },
                            )
                        }
                    >
                        <RefreshCwIcon />
                        {t('settings.search.rebuild')}
                    </Button>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
