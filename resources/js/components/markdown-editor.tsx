import DOMPurify from 'dompurify';
import {
    BoldIcon,
    CodeIcon,
    HeadingIcon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    TextQuoteIcon,
} from 'lucide-react';
import { marked } from 'marked';
import type { ReactNode } from 'react';
import { useMemo, useRef, useState } from 'react';

import { ToolbarButton } from '@/components/toolbar-button';
import { useTranslation } from '@/lib/i18n';
import { cn } from 'cn';

interface Props {
    id: string;
    value: string;
    invalid?: boolean;
    describedBy?: string;
    onChange: (markdown: string) => void;
    /** More buttons for the end of the toolbar. */
    tools?: ReactNode;
}

/** A Markdown editor: a plain text box with shortcuts for common syntax and a preview. */
export function MarkdownEditor({ id, value, invalid = false, describedBy, onChange, tools }: Props) {
    const { t } = useTranslation();
    const textarea = useRef<HTMLTextAreaElement>(null);
    const [previewing, setPreviewing] = useState(false);

    const preview = useMemo(
        () => (previewing ? DOMPurify.sanitize(marked.parse(value, { async: false })) : ''),
        [previewing, value],
    );

    /** Replaces the selection and then selects the given part of the new text. */
    function replace(start: number, end: number, text: string, selectFrom: number, selectTo: number) {
        onChange(value.slice(0, start) + text + value.slice(end));

        requestAnimationFrame(() => {
            textarea.current?.focus();
            textarea.current?.setSelectionRange(selectFrom, selectTo);
        });
    }

    /** Wraps the selection, such as in `**` for bold. */
    function wrap(before: string, after: string, placeholder: string) {
        const start = textarea.current?.selectionStart ?? value.length;
        const end = textarea.current?.selectionEnd ?? value.length;
        const selected = value.slice(start, end) || placeholder;

        replace(start, end, before + selected + after, start + before.length, start + before.length + selected.length);
    }

    /** Starts every selected line with a marker, such as `- ` for a list. */
    function prefixLines(marker: (line: number) => string) {
        const selectionStart = textarea.current?.selectionStart ?? value.length;
        const selectionEnd = textarea.current?.selectionEnd ?? value.length;
        const start = value.lastIndexOf('\n', selectionStart - 1) + 1;
        const nextBreak = value.indexOf('\n', selectionEnd);
        const end = nextBreak === -1 ? value.length : nextBreak;
        const text = value
            .slice(start, end)
            .split('\n')
            .map((line, index) => marker(index) + line)
            .join('\n');

        replace(start, end, text, start + text.length, start + text.length);
    }

    return (
        <div
            className={cn(
                'rounded-lg border border-input transition-colors focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50 dark:bg-input/30',
                invalid && 'border-destructive ring-3 ring-destructive/20',
            )}
        >
            <div className="flex flex-wrap items-center gap-0.5 border-b px-1.5 py-1.5">
                <ToolbarButton
                    label={t('editor.bold')}
                    icon={BoldIcon}
                    disabled={previewing}
                    onClick={() => wrap('**', '**', t('editor.bold'))}
                />
                <ToolbarButton
                    label={t('editor.italic')}
                    icon={ItalicIcon}
                    disabled={previewing}
                    onClick={() => wrap('_', '_', t('editor.italic'))}
                />
                <ToolbarButton
                    label={t('editor.code')}
                    icon={CodeIcon}
                    disabled={previewing}
                    onClick={() => wrap('`', '`', t('editor.code'))}
                />
                <ToolbarButton
                    label={t('editor.link')}
                    icon={LinkIcon}
                    disabled={previewing}
                    onClick={() => wrap('[', '](https://)', t('editor.link'))}
                />
                <span aria-hidden="true" className="mx-1 h-5 w-px bg-border" />
                <ToolbarButton
                    label={t('editor.heading')}
                    icon={HeadingIcon}
                    disabled={previewing}
                    onClick={() => prefixLines(() => '## ')}
                />
                <ToolbarButton
                    label={t('editor.bullet_list')}
                    icon={ListIcon}
                    disabled={previewing}
                    onClick={() => prefixLines(() => '- ')}
                />
                <ToolbarButton
                    label={t('editor.ordered_list')}
                    icon={ListOrderedIcon}
                    disabled={previewing}
                    onClick={() => prefixLines((line) => `${line + 1}. `)}
                />
                <ToolbarButton
                    label={t('editor.quote')}
                    icon={TextQuoteIcon}
                    disabled={previewing}
                    onClick={() => prefixLines(() => '> ')}
                />
                {tools && (
                    <>
                        <span aria-hidden="true" className="mx-1 h-5 w-px bg-border" />
                        {tools}
                    </>
                )}

                <div className="ml-auto flex gap-0.5 rounded-md bg-muted p-0.5 text-sm">
                    <ModeButton active={!previewing} onClick={() => setPreviewing(false)}>
                        {t('editor.write')}
                    </ModeButton>
                    <ModeButton active={previewing} onClick={() => setPreviewing(true)}>
                        {t('editor.preview')}
                    </ModeButton>
                </div>
            </div>

            <textarea
                ref={textarea}
                id={id}
                value={value}
                hidden={previewing}
                aria-invalid={invalid}
                aria-describedby={describedBy}
                onChange={(event) => onChange(event.target.value)}
                className="block field-sizing-content min-h-64 w-full resize-none bg-transparent px-3 py-2.5 font-mono text-sm outline-none"
            />

            {previewing &&
                (preview === '' ? (
                    <p className="min-h-64 px-3 py-2.5 text-sm text-muted-foreground">{t('editor.preview.empty')}</p>
                ) : (
                    <div
                        className="rich-content min-h-64 px-3 py-2.5"
                        // The HTML was sanitized above.
                        dangerouslySetInnerHTML={{ __html: preview }}
                    />
                ))}
        </div>
    );
}

function ModeButton({ active, onClick, children }: { active: boolean; onClick: () => void; children: string }) {
    return (
        <button
            type="button"
            aria-pressed={active}
            onClick={onClick}
            className={cn(
                'rounded px-2.5 py-1 text-muted-foreground outline-none focus-visible:ring-3 focus-visible:ring-ring/50',
                active && 'bg-background text-foreground shadow-xs',
            )}
        >
            {children}
        </button>
    );
}
