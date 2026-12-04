import { Head, Link, usePage } from '@inertiajs/react';
import { ClipboardCheckIcon, FileTextIcon, ImageIcon, type LucideIcon, UsersIcon } from 'lucide-react';

import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { editsEntries, useCan } from '@/lib/auth';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

interface Props {
    frameworkVersion: string;
    /** The entries that wait for an approval the user may give, oldest request first. */
    reviews: {
        collection: string;
        collection_title: string;
        entry: number;
        title: string;
        step: string;
        by: string;
        at: string;
    }[];
}

/** Sections without an href are planned but not built yet. */
const sections: {
    title: TranslationKey;
    description: TranslationKey;
    icon: LucideIcon;
    href?: string;
    /** The permissions of which the user's role needs one to see the section. */
    needs: string[];
}[] = [
    {
        title: 'nav.collections',
        description: 'dashboard.collections.description',
        icon: FileTextIcon,
        href: '/admin/collections',
        needs: ['entries', 'collections.manage'],
    },
    {
        title: 'nav.assets',
        description: 'dashboard.assets.description',
        icon: ImageIcon,
        href: '/admin/assets',
        needs: ['assets.edit', 'assets.manage'],
    },
    {
        title: 'nav.users',
        description: 'dashboard.users.description',
        icon: UsersIcon,
        href: '/admin/users',
        needs: ['users'],
    },
];

export default function Dashboard({ frameworkVersion, reviews }: Props) {
    const { name, auth } = usePage<SharedProps>().props;
    const can = useCan();
    const shown = sections.filter((section) =>
        section.needs.some((permission) =>
            permission === 'entries' ? editsEntries(auth.permissions) : can(permission),
        ),
    );
    const { t, locale } = useTranslation();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });

    return (
        <AdminLayout title={t('dashboard.title')}>
            <Head title={t('dashboard.title')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('dashboard.welcome', { name })}</h2>
                <p className="text-sm text-muted-foreground">{t('dashboard.intro', { version: frameworkVersion })}</p>
            </div>

            {reviews.length > 0 && (
                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center gap-2">
                            <ClipboardCheckIcon className="size-4 text-muted-foreground" />
                            {t('dashboard.reviews.title')}
                        </CardTitle>
                        <CardDescription>{t('dashboard.reviews.description')}</CardDescription>
                    </CardHeader>
                    <CardContent>
                        <ul className="flex flex-col divide-y">
                            {reviews.map((review) => (
                                <li
                                    key={`${review.collection}-${review.entry}`}
                                    className="flex flex-wrap items-center gap-x-3 gap-y-1 py-2.5 first:pt-0 last:pb-0"
                                >
                                    <Link
                                        href={`/admin/collections/${review.collection}/entries/${review.entry}/edit`}
                                        className="text-sm font-medium underline-offset-4 hover:underline"
                                    >
                                        {review.title}
                                    </Link>
                                    <Badge variant="secondary">{review.collection_title}</Badge>
                                    <Badge variant="outline">{review.step}</Badge>
                                    <span className="ml-auto text-sm text-muted-foreground">
                                        {t('entries.review.by', {
                                            name: review.by,
                                            date: dates.format(new Date(review.at)),
                                        })}
                                    </span>
                                </li>
                            ))}
                        </ul>
                    </CardContent>
                </Card>
            )}

            <div className="grid gap-4 md:grid-cols-3">
                {shown.map((section) => (
                    <Card key={section.title}>
                        <CardHeader>
                            <div className="flex items-center justify-between gap-2">
                                <CardTitle className="flex items-center gap-2">
                                    <section.icon className="size-4 text-muted-foreground" />
                                    {t(section.title)}
                                </CardTitle>
                                {!section.href && <Badge variant="secondary">{t('dashboard.planned')}</Badge>}
                            </div>
                            <CardDescription>{t(section.description)}</CardDescription>
                        </CardHeader>
                        <CardContent className="text-sm text-muted-foreground">
                            {section.href ? (
                                <Link
                                    href={section.href}
                                    className="font-medium text-foreground underline-offset-4 hover:underline"
                                >
                                    {t('dashboard.open')}
                                </Link>
                            ) : (
                                t('dashboard.not_set_up')
                            )}
                        </CardContent>
                    </Card>
                ))}
            </div>
        </AdminLayout>
    );
}
