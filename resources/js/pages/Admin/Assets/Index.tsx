import { Head, Link, router } from '@inertiajs/react';
import { UploadIcon } from 'lucide-react';
import { type DragEvent, useEffect, useRef, useState } from 'react';

import { AssetThumbnail } from '@/components/asset-thumbnail';
import { Pagination } from '@/components/pagination';
import { SearchField } from '@/components/search-field';
import { Button } from '@/components/ui/button';
import AdminLayout from '@/layouts/admin-layout';
import { assetTypes, fileSize, uploadAsset } from '@/lib/assets';
import { useTranslation } from '@/lib/i18n';
import type { Asset, Paginator } from '@/types';
import { cn } from 'cn';

interface Props {
    assets: Paginator<Asset>;
    /** The text the list is filtered by, if any. */
    search: string | null;
}

export default function Index({ assets, search }: Props) {
    const { t, locale, message } = useTranslation();
    const input = useRef<HTMLInputElement>(null);
    const [term, setTerm] = useState(search ?? '');
    const [uploading, setUploading] = useState(0);
    const [problems, setProblems] = useState<{ name: string; problem: string }[]>([]);
    const [dropping, setDropping] = useState(false);
    const pending = useRef<ReturnType<typeof setTimeout>>(undefined);

    useEffect(() => () => clearTimeout(pending.current), []);

    /** Asks the server for the matching assets once typing pauses. */
    function searchFor(next: string) {
        setTerm(next);
        clearTimeout(pending.current);

        pending.current = setTimeout(() => {
            router.get('/admin/assets', next.trim() ? { search: next.trim() } : {}, {
                preserveState: true,
                preserveScroll: true,
                replace: true,
            });
        }, 250);
    }

    /** Uploads the files one after another, so one that fails doesn't take the others with it. */
    async function upload(files: File[]) {
        const failed: { name: string; problem: string }[] = [];

        setProblems([]);
        setUploading(files.length);

        for (const [index, file] of files.entries()) {
            const answer = await uploadAsset(file);

            if ('problem' in answer) {
                failed.push({ name: file.name, problem: answer.problem });
            }

            setUploading(files.length - index - 1);
        }

        setProblems(failed);
        // The new files come first, which is page one of the unfiltered list.
        router.get('/admin/assets', {}, { preserveState: true, preserveScroll: true });
        setTerm('');
    }

    function drop(event: DragEvent) {
        event.preventDefault();
        setDropping(false);

        if (event.dataTransfer.files.length > 0) {
            void upload([...event.dataTransfer.files]);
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
                <Button disabled={uploading > 0} onClick={() => input.current?.click()}>
                    <UploadIcon />
                    {uploading > 0 ? t('assets.uploading', { count: uploading }) : t('assets.upload')}
                </Button>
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

            {problems.length > 0 && (
                <ul role="alert" className="flex flex-col gap-1 text-sm text-destructive">
                    {problems.map(({ name, problem }) => (
                        <li key={name}>
                            <span className="font-medium">{name}:</span> {message(problem)}
                        </li>
                    ))}
                </ul>
            )}

            {(assets.total > 0 || search) && <SearchField value={term} onChange={searchFor} />}

            <div
                onDragOver={(event) => {
                    event.preventDefault();
                    setDropping(true);
                }}
                onDragLeave={() => setDropping(false)}
                onDrop={drop}
                className={cn('rounded-lg', dropping && 'outline-2 outline-offset-4 outline-ring outline-dashed')}
            >
                {assets.data.length === 0 ? (
                    <p className="rounded-lg border border-dashed px-6 py-16 text-center text-sm text-muted-foreground">
                        {t(search ? 'assets.search.empty' : 'assets.empty')}
                    </p>
                ) : (
                    <ul className="grid grid-cols-2 gap-4 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6">
                        {assets.data.map((asset) => (
                            <li key={asset.id}>
                                <Link
                                    href={`/admin/assets/${asset.id}/edit`}
                                    className="group flex flex-col overflow-hidden rounded-lg border bg-card outline-none hover:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                                >
                                    <AssetThumbnail asset={asset} className="aspect-square w-full" />
                                    <span className="flex flex-col gap-0.5 border-t px-3 py-2">
                                        <span className="truncate text-sm font-medium">{asset.name}</span>
                                        <span className="text-xs text-muted-foreground">
                                            {fileSize(asset.size, locale)}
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
