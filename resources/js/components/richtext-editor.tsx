import { EditorContent, useEditor, useEditorState } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import {
    BoldIcon,
    Heading2Icon,
    Heading3Icon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    Redo2Icon,
    StrikethroughIcon,
    TextQuoteIcon,
    Undo2Icon,
} from 'lucide-react';

import { ToolbarButton } from '@/components/toolbar-button';
import { useTranslation } from '@/lib/i18n';
import { cn } from 'cn';

interface Props {
    id: string;
    value: string;
    invalid?: boolean;
    describedBy?: string;
    onChange: (html: string) => void;
}

/** A WYSIWYG editor that hands back its content as HTML. */
export function RichtextEditor({ id, value, invalid = false, describedBy, onChange }: Props) {
    const { t } = useTranslation();

    const editor = useEditor({
        extensions: [StarterKit.configure({ heading: { levels: [2, 3] }, link: { openOnClick: false } })],
        content: value,
        // The page may be rendered on the server first, where there is no editor to draw.
        immediatelyRender: false,
        editorProps: {
            attributes: {
                id,
                role: 'textbox',
                'aria-multiline': 'true',
                ...(describedBy ? { 'aria-describedby': describedBy } : {}),
                class: 'rich-content min-h-48 px-3 py-2.5 outline-none',
            },
        },
        onUpdate: ({ editor }) => onChange(editor.isEmpty ? '' : editor.getHTML()),
    });

    const state = useEditorState({
        editor,
        selector: ({ editor }) => ({
            bold: editor?.isActive('bold') ?? false,
            italic: editor?.isActive('italic') ?? false,
            strike: editor?.isActive('strike') ?? false,
            heading2: editor?.isActive('heading', { level: 2 }) ?? false,
            heading3: editor?.isActive('heading', { level: 3 }) ?? false,
            bulletList: editor?.isActive('bulletList') ?? false,
            orderedList: editor?.isActive('orderedList') ?? false,
            blockquote: editor?.isActive('blockquote') ?? false,
            link: editor?.isActive('link') ?? false,
            canUndo: editor?.can().undo() ?? false,
            canRedo: editor?.can().redo() ?? false,
        }),
    });

    function editLink() {
        if (!editor) {
            return;
        }

        const current = (editor.getAttributes('link').href as string | undefined) ?? '';
        const href = window.prompt(t('editor.link.prompt'), current);

        if (href === null) {
            return;
        }

        if (href.trim() === '') {
            editor.chain().focus().extendMarkRange('link').unsetLink().run();
        } else {
            editor.chain().focus().extendMarkRange('link').setLink({ href: href.trim() }).run();
        }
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
                    active={state?.bold}
                    onClick={() => editor?.chain().focus().toggleBold().run()}
                />
                <ToolbarButton
                    label={t('editor.italic')}
                    icon={ItalicIcon}
                    active={state?.italic}
                    onClick={() => editor?.chain().focus().toggleItalic().run()}
                />
                <ToolbarButton
                    label={t('editor.strike')}
                    icon={StrikethroughIcon}
                    active={state?.strike}
                    onClick={() => editor?.chain().focus().toggleStrike().run()}
                />
                <Divider />
                <ToolbarButton
                    label={t('editor.heading_2')}
                    icon={Heading2Icon}
                    active={state?.heading2}
                    onClick={() => editor?.chain().focus().toggleHeading({ level: 2 }).run()}
                />
                <ToolbarButton
                    label={t('editor.heading_3')}
                    icon={Heading3Icon}
                    active={state?.heading3}
                    onClick={() => editor?.chain().focus().toggleHeading({ level: 3 }).run()}
                />
                <Divider />
                <ToolbarButton
                    label={t('editor.bullet_list')}
                    icon={ListIcon}
                    active={state?.bulletList}
                    onClick={() => editor?.chain().focus().toggleBulletList().run()}
                />
                <ToolbarButton
                    label={t('editor.ordered_list')}
                    icon={ListOrderedIcon}
                    active={state?.orderedList}
                    onClick={() => editor?.chain().focus().toggleOrderedList().run()}
                />
                <ToolbarButton
                    label={t('editor.quote')}
                    icon={TextQuoteIcon}
                    active={state?.blockquote}
                    onClick={() => editor?.chain().focus().toggleBlockquote().run()}
                />
                <ToolbarButton label={t('editor.link')} icon={LinkIcon} active={state?.link} onClick={editLink} />
                <Divider />
                <ToolbarButton
                    label={t('editor.undo')}
                    icon={Undo2Icon}
                    disabled={!state?.canUndo}
                    onClick={() => editor?.chain().focus().undo().run()}
                />
                <ToolbarButton
                    label={t('editor.redo')}
                    icon={Redo2Icon}
                    disabled={!state?.canRedo}
                    onClick={() => editor?.chain().focus().redo().run()}
                />
            </div>
            <EditorContent editor={editor} />
        </div>
    );
}

function Divider() {
    return <span aria-hidden="true" className="mx-1 h-5 w-px bg-border" />;
}
