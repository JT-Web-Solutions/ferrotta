import { Head, usePage } from '@inertiajs/react';
import { FileTextIcon, ImageIcon, type LucideIcon, UsersIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

interface Props {
    frameworkVersion: string;
}

const sections: { title: TranslationKey; description: TranslationKey; icon: LucideIcon }[] = [
    { title: 'nav.collections', description: 'dashboard.collections.description', icon: FileTextIcon },
    { title: 'nav.assets', description: 'dashboard.assets.description', icon: ImageIcon },
    { title: 'nav.users', description: 'dashboard.users.description', icon: UsersIcon },
];

export default function Dashboard({ frameworkVersion }: Props) {
    const { name } = usePage<SharedProps>().props;
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('dashboard.title')}>
            <Head title={t('dashboard.title')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('dashboard.welcome', { name })}</h2>
                <p className="text-sm text-muted-foreground">{t('dashboard.intro', { version: frameworkVersion })}</p>
            </div>

            <div className="grid gap-4 md:grid-cols-3">
                {sections.map((section) => (
                    <Card key={section.title}>
                        <CardHeader>
                            <div className="flex items-center justify-between gap-2">
                                <CardTitle className="flex items-center gap-2">
                                    <section.icon className="size-4 text-muted-foreground" />
                                    {t(section.title)}
                                </CardTitle>
                                <Badge variant="secondary">{t('dashboard.planned')}</Badge>
                            </div>
                            <CardDescription>{t(section.description)}</CardDescription>
                        </CardHeader>
                        <CardContent className="text-sm text-muted-foreground">{t('dashboard.not_set_up')}</CardContent>
                    </Card>
                ))}
            </div>
        </AdminLayout>
    );
}
