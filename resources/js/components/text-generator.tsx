import { usePage } from '@inertiajs/react';
import DOMPurify from 'dompurify';
import { LoaderCircleIcon, SparklesIcon } from 'lucide-react';
import { marked } from 'marked';
import { createContext, useContext, useId, useMemo, useState } from 'react';

import { ToolbarButton } from '@/components/toolbar-button';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import { Label } from '@/components/ui/label';
import { Textarea } from '@/components/ui/textarea';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import { useViewOnly } from '@/lib/view-only';
import type { SharedProps } from '@/types';

/** The kinds of field a text can be written for, which decide how the text is formatted. */
export type WrittenKind = 'text' | 'textarea' | 'markdown' | 'richtext';

/** The title of what the fields belong to, such as the entry's, which tells the AI service what the page is about. */
export const WrittenFor = createContext('');

/** Has the AI service write a text. Nothing is saved; the answer is a draft. */
async function write(brief: {
    about: string;
    kind: WrittenKind;
    field: string;
    title: string;
}): Promise<{ text: string } | { problem: string }> {
    try {
        const response = await fetch('/admin/generated-texts', {
            method: 'POST',
            headers: { ...jsonHeaders(), 'Content-Type': 'application/json' },
            body: JSON.stringify(brief),
        });
        const answer = (await response.json()) as { text?: string; errors?: Record<string, string[]> };

        return response.ok && answer.text
            ? { text: answer.text }
            : { problem: Object.values(answer.errors ?? {})[0]?.[0] ?? 'ai.write.failed' };
    } catch {
        return { problem: 'ai.write.failed' };
    }
}

/** The field's text with the draft after it. */
function appended(kind: WrittenKind, current: string, draft: string) {
    switch (kind) {
        case 'text':
            return `${current.trimEnd()} ${draft}`;
        case 'richtext':
            return current + draft;
        default:
            return `${current.trimEnd()}\n\n${draft}`;
    }
}

interface Props {
    kind: WrittenKind;
    /** The label of the field the text is for. */
    field: string;
    /** What the field holds now. */
    current: string;
    onApply: (text: string) => void;
    /** Whether the button sits in an editor's toolbar, rather than next to a control. */
    toolbar?: boolean;
}

/**
 * A button that opens a popup in which an AI service writes a text for a field: the editor says what
 * it's about, reads the draft, and decides whether it goes into the field. Without an AI service,
 * and for someone who only looks, there is no button.
 */
export function TextGenerator({ kind, field, current, onApply, toolbar = false }: Props) {
    const { t, message } = useTranslation();
    const { ai } = usePage<SharedProps>().props;
    const viewOnly = useViewOnly();
    const title = useContext(WrittenFor);
    const aboutId = useId();
    const problemId = useId();
    const [open, setOpen] = useState(false);
    const [about, setAbout] = useState('');
    const [writing, setWriting] = useState(false);
    const [problem, setProblem] = useState<string>();
    const [draft, setDraft] = useState<string>();

    const preview = useMemo(() => {
        if (draft === undefined || kind === 'text' || kind === 'textarea') {
            return undefined;
        }

        return DOMPurify.sanitize(kind === 'markdown' ? marked.parse(draft, { async: false }) : draft);
    }, [draft, kind]);

    if (!ai || viewOnly) {
        return null;
    }

    const filled = current.trim() !== '';

    async function generate() {
        if (about.trim() === '' || writing) {
            return;
        }

        setWriting(true);
        setProblem(undefined);

        const answer = await write({ about, kind, field, title });

        if ('text' in answer) {
            setDraft(answer.text);
        } else {
            setProblem(answer.problem);
        }

        setWriting(false);
    }

    function apply(text: string) {
        onApply(text);
        setOpen(false);
        setAbout('');
        setDraft(undefined);
        setProblem(undefined);
    }

    return (
        <>
            {toolbar ? (
                <ToolbarButton label={t('ai.write')} icon={SparklesIcon} onClick={() => setOpen(true)} />
            ) : (
                <Button
                    type="button"
                    variant="outline"
                    size="icon"
                    className="shrink-0"
                    title={t('ai.write')}
                    aria-label={t('ai.write')}
                    onClick={() => setOpen(true)}
                >
                    <SparklesIcon />
                </Button>
            )}

            <Dialog open={open} onOpenChange={setOpen}>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>{t('ai.write.title', { field })}</DialogTitle>
                        <DialogDescription>{t('ai.write.description')}</DialogDescription>
                    </DialogHeader>

                    <div className="flex flex-col gap-2">
                        <Label htmlFor={aboutId}>{t('ai.write.about')}</Label>
                        <Textarea
                            id={aboutId}
                            value={about}
                            maxLength={2000}
                            placeholder={t('ai.write.about.placeholder')}
                            aria-invalid={problem !== undefined}
                            aria-describedby={problem ? problemId : undefined}
                            onChange={(event) => setAbout(event.target.value)}
                            onKeyDown={(event) => {
                                if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                                    event.preventDefault();
                                    event.stopPropagation();
                                    void generate();
                                }
                            }}
                        />
                        {problem && (
                            <p id={problemId} role="alert" className="text-sm text-destructive">
                                {message(problem)}
                            </p>
                        )}
                    </div>

                    {draft !== undefined && (
                        <div className="flex flex-col gap-2">
                            <p className="text-sm font-medium">{t('ai.write.draft')}</p>
                            {preview === undefined ? (
                                <p className="max-h-72 overflow-y-auto rounded-lg border bg-background px-3 py-2.5 text-sm leading-relaxed whitespace-pre-wrap">
                                    {draft}
                                </p>
                            ) : (
                                <div
                                    className="rich-content max-h-72 overflow-y-auto rounded-lg border bg-background px-3 py-2.5"
                                    // The HTML was sanitized above.
                                    dangerouslySetInnerHTML={{ __html: preview }}
                                />
                            )}
                            <p className="text-sm text-muted-foreground">{t('ai.write.draft.description')}</p>
                        </div>
                    )}

                    <DialogFooter>
                        <DialogClose render={<Button type="button" variant="ghost" />}>
                            {t('common.cancel')}
                        </DialogClose>
                        <Button
                            type="button"
                            variant={draft === undefined ? 'default' : 'outline'}
                            disabled={writing || about.trim() === ''}
                            onClick={generate}
                        >
                            {writing ? <LoaderCircleIcon className="animate-spin" /> : <SparklesIcon />}
                            {t(
                                writing
                                    ? 'ai.write.writing'
                                    : draft === undefined
                                      ? 'ai.write.generate'
                                      : 'ai.write.again',
                            )}
                        </Button>
                        {draft !== undefined && filled && (
                            <Button
                                type="button"
                                variant="outline"
                                disabled={writing}
                                onClick={() => apply(appended(kind, current, draft))}
                            >
                                {t('ai.write.append')}
                            </Button>
                        )}
                        {draft !== undefined && (
                            <Button type="button" disabled={writing} onClick={() => apply(draft)}>
                                {t(filled ? 'ai.write.replace' : 'ai.write.apply')}
                            </Button>
                        )}
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </>
    );
}
