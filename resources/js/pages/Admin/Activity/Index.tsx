import { Head, router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
import { Card, CardContent } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import AdminLayout from '@/layouts/admin-layout';
import { useTranslation } from '@/lib/i18n';
import type { Activity, Paginator } from '@/types';

interface Props {
    activities: Paginator<Activity>;
    /** The text the list is filtered by, if any. */
    search: string | null;
}

export default function Index({ activities, search }: Props) {
    const { t, locale } = useTranslation();
    const [sought, setSought] = useState(search ?? '');
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching activities once typing pauses. */
    function searchFor(next: string) {
        setSought(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get('/admin/activity', next.trim() ? { search: next.trim() } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 250);
    }

    return (
        <AdminLayout title={t('activity.title')}>
            <Head title={t('activity.title')} />

            <div className="flex flex-col gap-1">
                <h2 className="text-2xl font-semibold tracking-tight">{t('activity.title')}</h2>
                <p className="text-sm text-muted-foreground">{t('activity.description')}</p>
            </div>

            {(activities.total > 0 || search) && <SearchField value={sought} onChange={searchFor} />}

            {activities.data.length === 0 ? (
                <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                    {t(search ? 'activity.search.empty' : 'activity.empty')}
                </p>
            ) : (
                <Card className="py-0">
                    <CardContent className="px-0">
                        <Table>
                            <TableHeader>
                                <TableRow>
                                    <TableHead>{t('activity.when')}</TableHead>
                                    <TableHead>{t('activity.who')}</TableHead>
                                    <TableHead>{t('activity.what')}</TableHead>
                                    <TableHead>{t('activity.subject')}</TableHead>
                                </TableRow>
                            </TableHeader>
                            <TableBody>
                                {activities.data.map((activity) => (
                                    <TableRow key={activity.id}>
                                        <TableCell className="whitespace-nowrap text-muted-foreground tabular-nums">
                                            {new Date(activity.created_at).toLocaleString(locale, {
                                                dateStyle: 'medium',
                                                timeStyle: 'short',
                                            })}
                                        </TableCell>
                                        <TableCell>
                                            <span className="font-medium">{activity.user_name}</span>
                                            {activity.impersonator && (
                                                <span className="block text-xs text-muted-foreground">
                                                    {t('activity.impersonated', { name: activity.impersonator })}
                                                </span>
                                            )}
                                        </TableCell>
                                        <TableCell>
                                            {t(`activity.kind.${activity.kind}`)}{' '}
                                            <span className="text-muted-foreground">
                                                {t(`activity.action.${activity.action}`)}
                                            </span>
                                        </TableCell>
                                        <TableCell className="max-w-md truncate">
                                            {activity.subject}
                                            {(activity.detail || activity.site) && (
                                                <span className="ml-2 text-xs text-muted-foreground">
                                                    {[activity.detail, activity.site].filter(Boolean).join(' · ')}
                                                </span>
                                            )}
                                        </TableCell>
                                    </TableRow>
                                ))}
                            </TableBody>
                        </Table>
                    </CardContent>
                </Card>
            )}

            <Pagination paginator={activities} />
        </AdminLayout>
    );
}
