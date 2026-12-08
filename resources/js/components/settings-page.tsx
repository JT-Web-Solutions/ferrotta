import { Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AdminLayout from '@/layouts/admin-layout';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { cn } from 'cn';

const sections: { title: TranslationKey; href: string }[] = [
    { title: 'settings.tabs.cache', href: '/admin/settings/cache' },
    { title: 'settings.tabs.logo', href: '/admin/settings/logo' },
    { title: 'settings.tabs.websites', href: '/admin/settings/websites' },
    { title: 'settings.tabs.search', href: '/admin/settings/search' },
    { title: 'settings.tabs.tracking', href: '/admin/settings/tracking' },
    { title: 'settings.tabs.email', href: '/admin/settings/email' },
    { title: 'settings.tabs.api', href: '/admin/settings/api' },
    { title: 'settings.tabs.backups', href: '/admin/settings/backups' },
    { title: 'settings.tabs.system', href: '/admin/settings/system' },
    { title: 'settings.tabs.license', href: '/admin/settings/license' },
];

interface Props {
    /** The name of the section being shown, for the browser's tab. */
    title: string;
    children: ReactNode;
}

/** The frame every section of the settings shares: the heading and the links between sections. */
export function SettingsPage({ title, children }: Props) {
    const { t } = useTranslation();
    const path = usePage().url.split('?')[0];

    return (
        <AdminLayout title={t('settings.title')}>
            <Head title={`${title} – ${t('settings.title')}`} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('settings.title')}</h2>
                <p className="text-sm text-muted-foreground">{t('settings.description')}</p>
            </div>

            <nav className="flex flex-wrap gap-1 border-b" aria-label={t('settings.title')}>
                {sections.map((section) => {
                    // A section's own pages, such as the form of one website, belong to it too.
                    const current = path === section.href || path.startsWith(`${section.href}/`);

                    return (
                        <Link
                            key={section.href}
                            href={section.href}
                            aria-current={current ? 'page' : undefined}
                            className={cn(
                                '-mb-px border-b-2 border-transparent px-3 py-2.5 text-sm font-medium text-muted-foreground outline-none hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50',
                                current && 'border-primary text-foreground',
                            )}
                        >
                            {t(section.title)}
                        </Link>
                    );
                })}
            </nav>

            {children}
        </AdminLayout>
    );
}
