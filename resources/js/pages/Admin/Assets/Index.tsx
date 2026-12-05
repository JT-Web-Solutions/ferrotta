import { Head, Link, router, usePage } from '@inertiajs/react';
import {
    ChevronRightIcon,
    FolderIcon,
    FolderInputIcon,
    FolderPlusIcon,
    PencilIcon,
    PlusIcon,
    SettingsIcon,
    Trash2Icon,
    UploadIcon,
    XIcon,
} from 'lucide-react';
import { type DragEvent, type FormEvent, useEffect, useRef, useState } from 'react';

import { AssetThumbnail } from '@/components/asset-thumbnail';
import { FormField } from '@/components/form-field';
import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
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
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import AdminLayout from '@/layouts/admin-layout';
import { assetsUrl, assetTypes, fileSize, uploadAsset } from '@/lib/assets';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { Asset, AssetContainer, Paginator, SharedProps } from '@/types';
import { cn } from 'cn';

interface Props {
    assets: Paginator<Asset>;
    containers: AssetContainer[];
    /** The handle of the container being shown. */
    container: string;
    /** The folder being shown. It has no id at the container's root. */
    folder: { id: number | null; path: string };
    /** The folders directly inside the one being shown. */
    folders: { id: number; name: string; path: string }[];
    /** The paths of all of the container's folders, which chosen files can move to. */
    all_folders: string[];
    /** Every tag used in the container. */
    tags: string[];
    /** The text the list is filtered by, if any. */
    search: string | null;
    tag: string | null;
    /** The container's pictures that nobody has described yet, and whether the list shows only those. */
    undescribed: { showing: boolean; count: number };
}

export default function Index({
    assets,
    containers,
    container,
    folder,
    folders,
    all_folders: allFolders,
    tags,
    search,
    tag,
    undescribed,
}: Props) {
    const { t, locale, message } = useTranslation();
    const can = useCan();
    const administrator = can('assets.manage');
    const editor = can('assets.edit');
    const { max_upload_mb: maxUpload } = usePage<SharedProps>().props;
    const input = useRef<HTMLInputElement>(null);
    const [term, setTerm] = useState(search ?? '');
    const [uploading, setUploading] = useState(0);
    const [problems, setProblems] = useState<{ name: string; problem: string }[]>([]);
    const [dropping, setDropping] = useState(false);
    /** The folder form that's open: for a new folder, or to rename the one being shown. */
    const [naming, setNaming] = useState<'new' | 'rename' | null>(null);
    const [folderName, setFolderName] = useState('');
    const [folderError, setFolderError] = useState<string>();
    const [selected, setSelected] = useState<number[]>([]);
    const [target, setTarget] = useState<string | null>(null);
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);

    // Another page or another folder shows other files, so nothing of the old choice stays.
    useEffect(() => {
        setSelected([]);
        setTarget(null);
    }, [assets]);

    function toggle(id: number, chosen: boolean) {
        setSelected((before) => (chosen ? [...before, id] : before.filter((other) => other !== id)));
    }

    function moveSelected() {
        router.put('/admin/selected-assets', { ids: selected, folder: target ?? '' }, { preserveScroll: true });
    }

    function deleteSelected() {
        router.delete('/admin/selected-assets', { data: { ids: selected }, preserveScroll: true });
    }

    const current = containers.find((other) => other.handle === container);
    const filtered = search !== null || tag !== null || undescribed.showing;
    const parts = folder.path ? folder.path.split('/') : [];

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching assets once typing pauses. */
    function searchFor(next: string) {
        setTerm(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get(
                assetsUrl(container, folder.path, next.trim() ? { search: next.trim() } : {}),
                {},
                {
                    preserveState: true,
                    preserveScroll: true,
                    replace: true,
                },
            );
        }, 250);
    }

    /** Uploads the files one after another, so one that fails doesn't take the others with it. */
    async function upload(files: File[]) {
        const failed: { name: string; problem: string }[] = [];

        setProblems([]);
        setUploading(files.length);

        for (const [index, file] of files.entries()) {
            const answer = await uploadAsset(file, { container, folder: folder.path });

            if ('problem' in answer) {
                failed.push({ name: file.name, problem: answer.problem });
            }

            setUploading(files.length - index - 1);
        }

        setProblems(failed);
        setTerm('');
        // The new files come first, which is page one of the folder's unfiltered list.
        router.get(assetsUrl(container, folder.path), {}, { preserveState: true, preserveScroll: true });
    }

    function drop(event: DragEvent) {
        event.preventDefault();
        setDropping(false);

        if (event.dataTransfer.files.length > 0) {
            void upload([...event.dataTransfer.files]);
        }
    }

    function openFolderForm(kind: 'new' | 'rename') {
        setNaming(kind);
        setFolderName(kind === 'rename' ? (parts.at(-1) ?? '') : '');
        setFolderError(undefined);
    }

    function saveFolder(event: FormEvent) {
        event.preventDefault();

        const options = {
            preserveScroll: true,
            onSuccess: () => setNaming(null),
            onError: (errors: Record<string, string>) => setFolderError(errors.name),
        };

        if (naming === 'rename' && folder.id !== null) {
            router.put(`/admin/asset-folders/${folder.id}`, { name: folderName }, options);
        } else {
            router.post('/admin/asset-folders', { container, parent: folder.path, name: folderName }, options);
        }
    }

    return (
        <AdminLayout title={t('nav.assets')}>
            <Head title={t('nav.assets')} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h2 className="text-2xl font-semibold tracking-tight">{t('nav.assets')}</h2>
                    <p className="text-sm text-muted-foreground">{t('assets.description')}</p>
                </div>
                <div className={cn('flex flex-wrap gap-3', !editor && 'hidden')}>
                    <Button variant="outline" onClick={() => openFolderForm('new')}>
                        <FolderPlusIcon />
                        {t('assets.folders.create')}
                    </Button>
                    <Button disabled={uploading > 0} onClick={() => input.current?.click()}>
                        <UploadIcon />
                        {uploading > 0 ? t('assets.uploading', { count: uploading }) : t('assets.upload')}
                    </Button>
                </div>
                <input
                    ref={input}
                    type="file"
                    multiple
                    accept={assetTypes}
                    className="hidden"
                    onChange={(event) => {
                        const files = [...(event.target.files ?? [])];

                        if (files.length > 0) {
                            void upload(files);
                        }

                        // Choosing the same files again should upload them again.
                        event.target.value = '';
                    }}
                />
            </div>

            <div className="flex flex-wrap items-center gap-2 border-b pb-3">
                {containers.map((other) => (
                    <Button
                        key={other.handle}
                        variant={other.handle === container ? 'secondary' : 'ghost'}
                        nativeButton={false}
                        render={<Link href={assetsUrl(other.handle)} />}
                    >
                        {other.title}
                    </Button>
                ))}
                {administrator && (
                    <div className="ml-auto flex gap-2">
                        <Button
                            variant="ghost"
                            nativeButton={false}
                            render={<Link href={`/admin/asset-containers/${container}/edit`} />}
                        >
                            <SettingsIcon />
                            {t('assets.containers.edit')}
                        </Button>
                        <Button
                            variant="ghost"
                            nativeButton={false}
                            render={<Link href="/admin/asset-containers/create" />}
                        >
                            <PlusIcon />
                            {t('assets.containers.create')}
                        </Button>
                    </div>
                )}
            </div>

            <div className="flex flex-wrap items-center gap-1 text-sm">
                <Link
                    href={assetsUrl(container)}
                    className={cn('underline-offset-4 hover:underline', parts.length === 0 && 'font-medium')}
                >
                    {current?.title ?? container}
                </Link>
                {parts.map((part, index) => (
                    <span key={parts.slice(0, index + 1).join('/')} className="flex items-center gap-1">
                        <ChevronRightIcon className="size-4 text-muted-foreground" />
                        <Link
                            href={assetsUrl(container, parts.slice(0, index + 1).join('/'))}
                            className={cn(
                                'underline-offset-4 hover:underline',
                                index === parts.length - 1 && 'font-medium',
                            )}
                        >
                            {part}
                        </Link>
                    </span>
                ))}
                {editor && folder.id !== null && (
                    <span className="ml-2 flex gap-1">
                        <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('assets.folders.rename')}
                            title={t('assets.folders.rename')}
                            onClick={() => openFolderForm('rename')}
                        >
                            <PencilIcon />
                        </Button>
                        <Button
                            variant="ghost"
                            size="icon"
                            aria-label={t('assets.folders.delete')}
                            title={t('assets.folders.delete')}
                            onClick={() => router.delete(`/admin/asset-folders/${folder.id}`)}
                        >
                            <Trash2Icon />
                        </Button>
                    </span>
                )}
            </div>

            {naming && (
                <form onSubmit={saveFolder} className="flex flex-wrap items-end gap-3 rounded-lg border bg-card p-4">
                    <div className="min-w-56 flex-1">
                        <FormField
                            label={t(naming === 'new' ? 'assets.folders.create' : 'assets.folders.rename')}
                            name="folder-name"
                            autoFocus
                            required
                            placeholder={t('assets.folders.name')}
                            value={folderName}
                            onChange={(event) => setFolderName(event.target.value)}
                            error={folderError}
                        />
                    </div>
                    <Button type="submit">{t('common.save')}</Button>
                    <Button type="button" variant="outline" onClick={() => setNaming(null)}>
                        {t('common.cancel')}
                    </Button>
                </form>
            )}

            {problems.length > 0 && (
                <ul role="alert" className="flex flex-col gap-1 text-sm text-destructive">
                    {problems.map(({ name, problem }) => (
                        <li key={name}>
                            <span className="font-medium">{name}:</span>{' '}
                            {message(problem)?.replaceAll(':max', String(maxUpload))}
                        </li>
                    ))}
                </ul>
            )}

            <div className="flex flex-wrap items-center gap-3">
                <SearchField value={term} onChange={searchFor} />
                {(undescribed.count > 0 || undescribed.showing) && (
                    <Link href={assetsUrl(container, folder.path, undescribed.showing ? {} : { alt: 'missing' })}>
                        <Badge variant={undescribed.showing ? 'default' : 'outline'} className="h-7 px-3">
                            {t('assets.undescribed', { count: undescribed.count })}
                            {undescribed.showing && <XIcon />}
                        </Badge>
                    </Link>
                )}
                {tags.length > 0 && (
                    <ul className="flex flex-wrap items-center gap-2" aria-label={t('assets.tags')}>
                        {tags.map((other) => (
                            <li key={other}>
                                <Link href={assetsUrl(container, folder.path, other === tag ? {} : { tag: other })}>
                                    <Badge variant={other === tag ? 'default' : 'secondary'} className="h-7 px-3">
                                        {other}
                                        {other === tag && <XIcon />}
                                    </Badge>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>

            {selected.length > 0 && (
                <div
                    role="region"
                    aria-label={t('assets.selection.title')}
                    className="flex flex-wrap items-center gap-3 rounded-lg border bg-card px-4 py-3"
                >
                    <span className="mr-auto text-sm font-medium">
                        {t('assets.selection.count', { count: selected.length })}
                    </span>
                    {target === null ? (
                        <Button type="button" variant="outline" size="sm" onClick={() => setTarget(folder.path)}>
                            <FolderInputIcon />
                            {t('assets.selection.move')}
                        </Button>
                    ) : (
                        <>
                            <NativeSelect
                                aria-label={t('assets.selection.folder')}
                                value={target}
                                onChange={(event) => setTarget(event.target.value)}
                            >
                                <NativeSelectOption value="">{current?.title ?? container}</NativeSelectOption>
                                {allFolders.map((path) => (
                                    <NativeSelectOption key={path} value={path}>
                                        {path}
                                    </NativeSelectOption>
                                ))}
                            </NativeSelect>
                            <Button type="button" size="sm" onClick={moveSelected}>
                                {t('assets.selection.move_here')}
                            </Button>
                        </>
                    )}
                    <AlertDialog>
                        <AlertDialogTrigger render={<Button type="button" variant="outline" size="sm" />}>
                            <Trash2Icon />
                            {t('assets.selection.delete')}
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>{t('assets.selection.delete.title')}</AlertDialogTitle>
                                <AlertDialogDescription>
                                    {t('assets.selection.delete.description', { count: selected.length })}
                                </AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                <AlertDialogAction variant="destructive" onClick={deleteSelected}>
                                    {t('assets.selection.delete.confirm')}
                                </AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                    <Button type="button" variant="ghost" size="sm" onClick={() => setSelected([])}>
                        <XIcon />
                        {t('assets.selection.clear')}
                    </Button>
                </div>
            )}

            <div
                onDragOver={(event) => {
                    event.preventDefault();
                    setDropping(editor);
                }}
                onDragLeave={() => setDropping(false)}
                onDrop={editor ? drop : (event) => event.preventDefault()}
                className={cn(
                    'flex flex-col gap-6 rounded-lg',
                    dropping && 'outline-2 outline-offset-4 outline-ring outline-dashed',
                )}
            >
                {!filtered && folders.length > 0 && (
                    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                        {folders.map((other) => (
                            <li key={other.id}>
                                <Link
                                    href={assetsUrl(container, other.path)}
                                    className="flex h-12 items-center gap-3 rounded-lg border bg-card px-3 outline-none hover:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                                >
                                    <FolderIcon className="size-4 shrink-0 text-muted-foreground" />
                                    <span className="truncate text-sm font-medium">{other.name}</span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}

                {assets.data.length === 0 ? (
                    <p className="rounded-lg border border-dashed px-6 py-16 text-center text-sm text-muted-foreground">
                        {t(filtered ? 'assets.search.empty' : 'assets.empty')}
                    </p>
                ) : (
                    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                        {assets.data.map((asset) => (
                            <li key={asset.id} className="group/asset relative">
                                <span
                                    className={cn(
                                        'absolute top-2 left-2 z-10 flex rounded-md bg-background/90 p-1.5 shadow-sm transition-opacity',
                                        !editor && 'hidden',
                                        !selected.includes(asset.id) &&
                                            selected.length === 0 &&
                                            'opacity-0 group-focus-within/asset:opacity-100 group-hover/asset:opacity-100',
                                    )}
                                >
                                    <Checkbox
                                        aria-label={t('assets.selection.one', { name: asset.name })}
                                        checked={selected.includes(asset.id)}
                                        onCheckedChange={(chosen) => toggle(asset.id, chosen)}
                                    />
                                </span>
                                <Link
                                    href={`/admin/assets/${asset.id}/edit`}
                                    className="group flex flex-col overflow-hidden rounded-lg border bg-card outline-none hover:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                                >
                                    <AssetThumbnail asset={asset} className="aspect-square w-full" />
                                    <span className="flex flex-col gap-0.5 border-t px-3 py-2">
                                        <span className="truncate text-sm font-medium">{asset.name}</span>
                                        <span className="truncate text-xs text-muted-foreground">
                                            {fileSize(asset.size, locale)}
                                            {filtered && asset.folder && ` · ${asset.folder}`}
                                        </span>
                                    </span>
                                </Link>
                            </li>
                        ))}
                    </ul>
                )}
            </div>

            <Pagination paginator={assets} />
        </AdminLayout>
    );
}
