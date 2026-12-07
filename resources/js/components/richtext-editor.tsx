import { usePage } from '@inertiajs/react';
import Image from '@tiptap/extension-image';
import { TableKit } from '@tiptap/extension-table';
import type { Editor } from '@tiptap/react';
import { EditorContent, useEditor, useEditorState } from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import type { LucideIcon } from 'lucide-react';
import {
    BoldIcon,
    Heading2Icon,
    Heading3Icon,
    ImageIcon,
    ItalicIcon,
    LinkIcon,
    ListIcon,
    ListOrderedIcon,
    Redo2Icon,
    StrikethroughIcon,
    TableIcon,
    TextQuoteIcon,
    Undo2Icon,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useEffect, useRef, useState } from 'react';

import { AssetPicker } from '@/components/asset-picker';
import { ToolbarButton } from '@/components/toolbar-button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { imageTypes, uploadAsset } from '@/lib/assets';
import { useViewOnly } from '@/lib/view-only';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import type { Asset, SharedProps } from '@/types';
import { cn } from 'cn';

/**
 * A picture in the text is an asset, named in `data-asset`. The site writes the tag anew from the
 * asset, so only pictures that name one are taken, such as from pasted text.
 */
const Picture = Image.extend({
    addAttributes() {
        return {
            ...this.parent?.(),
            asset: {
                default: null,
                parseHTML: (element) => Number(element.getAttribute('data-asset')) || null,
                renderHTML: ({ asset }: { asset: number | null }) => (asset ? { 'data-asset': asset } : {}),
            },
        };
    },
    parseHTML() {
        return [{ tag: 'img[data-asset]' }];
    },
});

/** Marks a change the editor made by itself, which is no edit of the person writing. */
const silent = 'silent';

/**
 * Shows the text's pictures from where their assets are now. The address in the stored text is
 * the one from when the picture was put in, and an asset may have moved since.
 */
async function refreshPictures(editor: Editor) {
    const ids = new Set<number>();

    editor.state.doc.descendants((node) => {
        if (node.type.name === 'image' && node.attrs.asset) {
            ids.add(node.attrs.asset as number);
        }
    });

    if (ids.size === 0) {
        return;
    }

    const response = await fetch(`/admin/asset-options?ids=${[...ids].join(',')}`, { headers: jsonHeaders() });
    const assets = response.ok ? ((await response.json()) as Asset[]) : [];

    if (editor.isDestroyed) {
        return;
    }

    const transaction = editor.state.tr.setMeta(silent, true).setMeta('addToHistory', false);

    editor.state.doc.descendants((node, position) => {
        const asset = node.type.name === 'image' && assets.find((asset) => asset.id === node.attrs.asset);

        if (asset && asset.url && asset.url !== node.attrs.src) {
            transaction.setNodeMarkup(position, undefined, { ...node.attrs, src: asset.url });
        }
    });

    if (transaction.docChanged) {
        editor.view.dispatch(transaction);
    }
}

interface Props {
    id: string;
    value: string;
    invalid?: boolean;
    describedBy?: string;
    onChange: (html: string) => void;
    /** More buttons for the end of the toolbar. */
    tools?: ReactNode;
}

/** A WYSIWYG editor that hands back its content as HTML. */
export function RichtextEditor({ id, value, invalid = false, describedBy, onChange, tools }: Props) {
    const { t, message } = useTranslation();
    const { max_upload_mb: maxUpload } = usePage<SharedProps>().props;
    const file = useRef<HTMLInputElement>(null);
    const [choosing, setChoosing] = useState(false);
    const [uploading, setUploading] = useState(false);
    const [problem, setProblem] = useState<string | null>(null);

    const viewOnly = useViewOnly();
    const editor = useEditor({
        extensions: [
            StarterKit.configure({ heading: { levels: [2, 3] }, link: { openOnClick: false } }),
            Picture,
            TableKit.configure({ table: { resizable: false } }),
        ],
        content: value,
        editable: !viewOnly,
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
        onUpdate: ({ editor, transaction }) => {
            if (!transaction.getMeta(silent)) {
                onChange(editor.isEmpty ? '' : editor.getHTML());
            }
        },
    });

    useEffect(() => {
        if (editor) {
            void refreshPictures(editor).catch(() => undefined);
        }
    }, [editor]);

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
            image: editor?.isActive('image') ?? false,
            table: editor?.isActive('table') ?? false,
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

    function insertPicture(asset: Asset) {
        setProblem(null);

        if (editor && asset.url) {
            editor
                .chain()
                .focus()
                .insertContent({ type: 'image', attrs: { src: asset.url, alt: asset.alt, asset: asset.id } })
                .run();
        }
    }

    async function upload(chosen: File) {
        setUploading(true);
        setProblem(null);

        const answer = await uploadAsset(chosen, { only: 'image' });

        if ('asset' in answer) {
            insertPicture(answer.asset);
        } else {
            setProblem(answer.problem);
        }

        setUploading(false);
    }

    const table = () => editor?.chain().focus();

    return (
        <div className="flex flex-col gap-2">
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
                    <ToolbarMenu label={t('editor.image')} icon={ImageIcon} active={state?.image} disabled={uploading}>
                        <DropdownMenuItem onClick={() => file.current?.click()}>
                            {t('editor.image.upload')}
                        </DropdownMenuItem>
                        <DropdownMenuItem onClick={() => setChoosing(true)}>
                            {t('editor.image.choose')}
                        </DropdownMenuItem>
                    </ToolbarMenu>
                    <ToolbarMenu label={t('editor.table')} icon={TableIcon} active={state?.table}>
                        <DropdownMenuItem
                            onClick={() => table()?.insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run()}
                        >
                            {t('editor.table.insert')}
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.addRowBefore().run()}>
                            {t('editor.table.row_above')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.addRowAfter().run()}>
                            {t('editor.table.row_below')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.addColumnBefore().run()}>
                            {t('editor.table.column_left')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.addColumnAfter().run()}>
                            {t('editor.table.column_right')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.toggleHeaderRow().run()}>
                            {t('editor.table.header_row')}
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.deleteRow().run()}>
                            {t('editor.table.delete_row')}
                        </DropdownMenuItem>
                        <DropdownMenuItem disabled={!state?.table} onClick={() => table()?.deleteColumn().run()}>
                            {t('editor.table.delete_column')}
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            variant="destructive"
                            disabled={!state?.table}
                            onClick={() => table()?.deleteTable().run()}
                        >
                            {t('editor.table.delete')}
                        </DropdownMenuItem>
                    </ToolbarMenu>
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
                    {tools && (
                        <>
                            <Divider />
                            {tools}
                        </>
                    )}
                </div>
                <EditorContent editor={editor} />
            </div>

            <input
                ref={file}
                type="file"
                accept={imageTypes}
                className="hidden"
                onChange={(event) => {
                    const chosen = event.target.files?.[0];

                    if (chosen) {
                        void upload(chosen);
                    }

                    // Choosing the same file again should upload it again.
                    event.target.value = '';
                }}
            />

            <AssetPicker open={choosing} onOpenChange={setChoosing} onChoose={insertPicture} />

            {problem && (
                <p role="alert" className="text-sm text-destructive">
                    {message(problem)?.replaceAll(':max', String(maxUpload))}
                </p>
            )}
        </div>
    );
}

interface MenuProps {
    label: string;
    icon: LucideIcon;
    active?: boolean;
    disabled?: boolean;
    children: ReactNode;
}

/** An icon button in the toolbar that opens a menu of things to do. */
function ToolbarMenu({ label, icon: Icon, active = false, disabled = false, children }: MenuProps) {
    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <button
                        type="button"
                        title={label}
                        aria-label={label}
                        disabled={disabled}
                        className={cn(
                            'inline-flex size-8 items-center justify-center rounded-md text-muted-foreground transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-40',
                            active && 'bg-muted text-foreground',
                        )}
                    />
                }
            >
                <Icon className="size-4" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-56">
                {children}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function Divider() {
    return <span aria-hidden="true" className="mx-1 h-5 w-px bg-border" />;
}
