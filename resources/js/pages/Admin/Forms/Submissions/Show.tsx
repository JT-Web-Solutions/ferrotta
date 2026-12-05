import { Head, Link, router } from '@inertiajs/react';
import { PaperclipIcon, Trash2Icon } from 'lucide-react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import AdminLayout from '@/layouts/admin-layout';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

interface Props {
    form: { handle: string; title: string };
    submission: {
        id: number;
        created_at: string;
        /** The questions with their answers as people read them. */
        answers: { handle: string; label: string; value: string; file: boolean }[];
    };
}

export default function Show({ form, submission }: Props) {
    const { t, locale } = useTranslation();
    const deletes = useCan()('forms.submissions');
    const sent = new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeStyle: 'short' }).format(
        new Date(submission.created_at),
    );
    const list = `/admin/forms/${form.handle}/submissions`;

    return (
        <AdminLayout title={t('forms.title')}>
            <Head title={form.title} />

            <Card className="w-full max-w-3xl">
                <CardHeader>
                    <CardTitle>{form.title}</CardTitle>
                    <CardDescription>{t('forms.submission.sent', { date: sent })}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-6">
                    <dl className="flex flex-col gap-4">
                        {submission.answers.map((answer) => (
                            <div key={answer.handle} className="flex flex-col gap-1">
                                <dt className="text-sm font-medium">{answer.label}</dt>
                                <dd className="text-sm whitespace-pre-line text-muted-foreground">
                                    {answer.file ? (
                                        // A download isn't a page, so the browser fetches it itself.
                                        <a
                                            href={`${list}/${submission.id}/files/${answer.handle}`}
                                            className="inline-flex items-center gap-1.5 text-foreground underline underline-offset-4"
                                            download
                                        >
                                            <PaperclipIcon className="size-4" />
                                            {answer.value}
                                        </a>
                                    ) : (
                                        answer.value || '–'
                                    )}
                                </dd>
                            </div>
                        ))}
                    </dl>

                    <div className="flex flex-wrap items-center gap-3">
                        <Button variant="outline" nativeButton={false} render={<Link href={list} />}>
                            {t('forms.submission.back')}
                        </Button>
                        <div className={cn('ml-auto', !deletes && 'hidden')}>
                            <AlertDialog>
                                <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                    <Trash2Icon />
                                    {t('forms.submission.delete')}
                                </AlertDialogTrigger>
                                <AlertDialogContent>
                                    <AlertDialogHeader>
                                        <AlertDialogTitle>{t('forms.submission.delete.title')}</AlertDialogTitle>
                                        <AlertDialogDescription>
                                            {t('forms.submission.delete.description')}
                                        </AlertDialogDescription>
                                    </AlertDialogHeader>
                                    <AlertDialogFooter>
                                        <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                        <AlertDialogAction
                                            variant="destructive"
                                            onClick={() => router.delete(`${list}/${submission.id}`)}
                                        >
                                            {t('forms.submission.delete')}
                                        </AlertDialogAction>
                                    </AlertDialogFooter>
                                </AlertDialogContent>
                            </AlertDialog>
                        </div>
                    </div>
                </CardContent>
            </Card>
        </AdminLayout>
    );
}
