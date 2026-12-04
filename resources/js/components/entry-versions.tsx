import { router } from '@inertiajs/react';
import { CheckIcon, DiffIcon, HistoryIcon, RotateCcwIcon, Undo2Icon, XIcon } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { VersionComparison } from '@/components/version-comparison';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { Entry, EntryVersions as Versions, Field } from '@/types';
import { cn } from 'cn';

interface Props {
    /** The address of the entry in the admin, which its versions' actions are sent to. */
    entryUrl: string;
    entry: Entry;
    versions: Versions;
    /** The collection's fields, which name what changed between two versions. */
    fields: Field[];
}

/** What a dialog asks before something is done to the entry. */
interface Question {
    title: string;
    description: string;
    confirm: string;
    destructive?: boolean;
    /** Whether the dialog asks for a few words, and whether it needs them. */
    note?: 'optional' | 'required';
    run: (note: string) => void;
}

/** Where an entry stands: the approval it waits for, its changes that aren't live, and its history. */
export function EntryVersions({ entryUrl, entry, versions, fields }: Props) {
    const [compared, setCompared] = useState<number | null>(null);
    const { t, locale } = useTranslation();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const [question, setQuestion] = useState<Question | null>(null);
    const [note, setNote] = useState('');
    const review = versions.review;
    const locked = review !== null && !review.may_decide;
    const live = entry.published || entry.publish_at !== null;
    const options = { preserveScroll: true };

    function ask(next: Question) {
        setNote('');
        setQuestion(next);
    }

    const rejection = versions.history[0]?.event === 'rejected' ? versions.history[0] : null;

    let status: ReactNode = null;

    if (versions.changed && !review) {
        status = t('entries.versions.changed.description');
    } else if (!live && !review) {
        status = t('entries.versions.draft.description');
    }

    return (
        <>
            {review && (
                <Card>
                    <CardHeader>
                        <CardTitle>{t('entries.review.title')}</CardTitle>
                        <CardDescription>
                            {t('entries.review.by', { name: review.by, date: dates.format(new Date(review.at)) })}
                            {review.publish_at &&
                                ` ${t('entries.review.publish_at', { date: dates.format(new Date(review.publish_at)) })}`}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="flex flex-col gap-4">
                        <ol className="flex flex-col gap-2">
                            {review.steps.map((step, index) => (
                                // Steps may share a name, and their order is all that tells them apart.
                                // oxlint-disable-next-line react/no-array-index-key
                                <li key={index} className="flex items-center gap-3 text-sm">
                                    <span
                                        className={cn(
                                            'flex size-6 shrink-0 items-center justify-center rounded-full border text-xs font-medium',
                                            index < review.step && 'border-primary bg-primary text-primary-foreground',
                                            index === review.step && 'border-primary text-primary',
                                            index > review.step && 'text-muted-foreground',
                                        )}
                                    >
                                        {index < review.step ? <CheckIcon className="size-3.5" /> : index + 1}
                                    </span>
                                    <span
                                        className={cn(index === review.step ? 'font-medium' : 'text-muted-foreground')}
                                    >
                                        {step}
                                        {index === review.step && (
                                            <span className="font-normal text-muted-foreground">
                                                {' '}
                                                – {t('entries.review.waiting')}
                                            </span>
                                        )}
                                    </span>
                                </li>
                            ))}
                        </ol>

                        {locked && <p className="text-sm text-muted-foreground">{t('entries.review.locked')}</p>}

                        <div className="flex flex-wrap gap-2">
                            {review.may_decide && (
                                <>
                                    <Button
                                        type="button"
                                        size="sm"
                                        onClick={() =>
                                            ask({
                                                title: t('entries.review.approve.title'),
                                                description: t('entries.review.approve.description'),
                                                confirm: t('entries.review.approve'),
                                                note: 'optional',
                                                run: (note) => router.post(`${entryUrl}/approval`, { note }, options),
                                            })
                                        }
                                    >
                                        <CheckIcon />
                                        {t('entries.review.approve')}
                                    </Button>
                                    <Button
                                        type="button"
                                        size="sm"
                                        variant="outline"
                                        onClick={() =>
                                            ask({
                                                title: t('entries.review.reject.title'),
                                                description: t('entries.review.reject.description'),
                                                confirm: t('entries.review.reject'),
                                                destructive: true,
                                                note: 'required',
                                                run: (note) => router.post(`${entryUrl}/rejection`, { note }, options),
                                            })
                                        }
                                    >
                                        <XIcon />
                                        {t('entries.review.reject')}
                                    </Button>
                                </>
                            )}
                            {review.may_withdraw && (
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="ghost"
                                    onClick={() =>
                                        ask({
                                            title: t('entries.review.withdraw.title'),
                                            description: t('entries.review.withdraw.description'),
                                            confirm: t('entries.review.withdraw'),
                                            run: () => router.delete(`${entryUrl}/review`, options),
                                        })
                                    }
                                >
                                    <Undo2Icon />
                                    {t('entries.review.withdraw')}
                                </Button>
                            )}
                        </div>
                    </CardContent>
                </Card>
            )}

            {rejection && (
                <Card>
                    <CardHeader>
                        <CardTitle>{t('entries.review.rejected.title')}</CardTitle>
                        <CardDescription>
                            {t('entries.review.rejected.by', {
                                name: rejection.by,
                                date: dates.format(new Date(rejection.at)),
                            })}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="text-sm whitespace-pre-line">{rejection.note}</CardContent>
                </Card>
            )}

            <Card>
                <CardHeader>
                    <CardTitle className="flex items-center gap-2">
                        <HistoryIcon className="size-4 text-muted-foreground" />
                        {t('entries.versions.title')}
                    </CardTitle>
                    {status && <CardDescription>{status}</CardDescription>}
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    {(versions.changed || live) && !locked && (
                        <div className="flex flex-wrap gap-2">
                            {versions.changed && (
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="outline"
                                    onClick={() =>
                                        ask({
                                            title: t('entries.versions.discard.title'),
                                            description: t('entries.versions.discard.description'),
                                            confirm: t('entries.versions.discard'),
                                            destructive: true,
                                            run: () => router.delete(`${entryUrl}/draft`, options),
                                        })
                                    }
                                >
                                    <Undo2Icon />
                                    {t('entries.versions.discard')}
                                </Button>
                            )}
                            {live && (
                                <Button
                                    type="button"
                                    size="sm"
                                    variant="outline"
                                    onClick={() =>
                                        ask({
                                            title: t('entries.versions.unpublish.title'),
                                            description: t('entries.versions.unpublish.description'),
                                            confirm: t('entries.versions.unpublish'),
                                            destructive: true,
                                            run: () => router.delete(`${entryUrl}/publication`, options),
                                        })
                                    }
                                >
                                    {t('entries.versions.unpublish')}
                                </Button>
                            )}
                        </div>
                    )}

                    {versions.history.length === 0 ? (
                        <p className="text-sm text-muted-foreground">{t('entries.versions.empty')}</p>
                    ) : (
                        <ol className="flex flex-col divide-y">
                            {versions.history.map((version, index) => (
                                <li key={version.id} className="flex items-start gap-2 py-2.5 first:pt-0 last:pb-0">
                                    <div className="flex min-w-0 flex-col gap-0.5">
                                        <span className="text-sm font-medium">
                                            {t(`entries.history.${version.event}` as TranslationKey)}
                                        </span>
                                        <span className="text-xs text-muted-foreground">
                                            {version.by} · {dates.format(new Date(version.at))}
                                        </span>
                                        {version.note && (
                                            <span className="text-xs whitespace-pre-line text-muted-foreground">
                                                „{version.note}“
                                            </span>
                                        )}
                                    </div>
                                    {versions.history.length > 1 && (
                                        <Button
                                            type="button"
                                            size="icon-sm"
                                            variant="ghost"
                                            className="ml-auto shrink-0"
                                            title={t('entries.versions.compare')}
                                            aria-label={t('entries.versions.compare')}
                                            onClick={() => setCompared(version.id)}
                                        >
                                            <DiffIcon />
                                        </Button>
                                    )}
                                    {/* The newest version is what the form shows already. */}
                                    {index > 0 && !locked && (
                                        <Button
                                            type="button"
                                            size="icon-sm"
                                            variant="ghost"
                                            className="shrink-0"
                                            title={t('entries.versions.restore')}
                                            aria-label={t('entries.versions.restore')}
                                            onClick={() =>
                                                ask({
                                                    title: t('entries.versions.restore.title'),
                                                    description: t('entries.versions.restore.description', {
                                                        date: dates.format(new Date(version.at)),
                                                    }),
                                                    confirm: t('entries.versions.restore'),
                                                    run: () =>
                                                        router.post(
                                                            `${entryUrl}/revisions/${version.id}/restoration`,
                                                            {},
                                                            options,
                                                        ),
                                                })
                                            }
                                        >
                                            <RotateCcwIcon />
                                        </Button>
                                    )}
                                </li>
                            ))}
                        </ol>
                    )}
                </CardContent>
            </Card>

            <VersionComparison
                entryUrl={entryUrl}
                history={versions.history}
                fields={fields}
                version={compared}
                onClose={() => setCompared(null)}
            />

            <AlertDialog open={question !== null} onOpenChange={(open) => !open && setQuestion(null)}>
                {question && (
                    <AlertDialogContent>
                        <AlertDialogHeader>
                            <AlertDialogTitle>{question.title}</AlertDialogTitle>
                            <AlertDialogDescription>{question.description}</AlertDialogDescription>
                        </AlertDialogHeader>
                        {question.note && (
                            <div className="flex flex-col gap-2">
                                <Label htmlFor="version-note">
                                    {t(
                                        question.note === 'required'
                                            ? 'entries.review.note.required'
                                            : 'entries.review.note',
                                    )}
                                </Label>
                                <Textarea
                                    id="version-note"
                                    value={note}
                                    maxLength={2000}
                                    onChange={(event) => setNote(event.target.value)}
                                />
                            </div>
                        )}
                        <AlertDialogFooter>
                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                            <AlertDialogAction
                                variant={question.destructive ? 'destructive' : 'default'}
                                disabled={question.note === 'required' && note.trim() === ''}
                                onClick={() => {
                                    question.run(note.trim());
                                    setQuestion(null);
                                }}
                            >
                                {question.confirm}
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                )}
            </AlertDialog>
        </>
    );
}
