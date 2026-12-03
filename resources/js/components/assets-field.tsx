import { usePage } from '@inertiajs/react';
import { ArrowDownIcon, ArrowUpIcon, FilesIcon, ImagesIcon, UploadIcon, XIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { AssetPicker } from '@/components/asset-picker';
import { AssetThumbnail } from '@/components/asset-thumbnail';
import { Button } from '@/components/ui/button';
import { assetTypes, fileSize, imageTypes, uploadAsset } from '@/lib/assets';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import type { Asset, SharedProps } from '@/types';
import { cn } from 'cn';

interface Props {
    id: string;
    /** The ids of the files in the asset library, in the order the site shows them. */
    value: number[];
    /** Whether the field takes pictures only, as a gallery does. */
    picturesOnly: boolean;
    /** The most files the field may hold, if it has a limit. */
    max: number | null;
    invalid?: boolean;
    onChange: (assets: number[]) => void;
}

/** Holds several files from the asset library in an order of their own: a gallery, or downloads. */
export function AssetsField({ id, value, picturesOnly, max, invalid = false, onChange }: Props) {
    const { t, locale, message } = useTranslation();
    const { max_upload_mb: maxUpload } = usePage<SharedProps>().props;
    const input = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [problem, setProblem] = useState<string | null>(null);
    const [choosing, setChoosing] = useState(false);
    /** What's known about the files the field holds, by id. */
    const [known, setKnown] = useState<Record<number, Asset>>({});

    const unknown = value.filter((asset) => !(asset in known));
    const lookup = unknown.join(',');
    const full = max !== null && value.length >= max;

    useEffect(() => {
        if (!lookup) {
            return;
        }

        let current = true;

        void fetch(`/admin/asset-options?ids=${lookup}`, { headers: jsonHeaders() })
            .then((response) => (response.ok ? (response.json() as Promise<Asset[]>) : []))
            .then((found) => {
                if (current) {
                    setKnown((known) => ({ ...known, ...Object.fromEntries(found.map((asset) => [asset.id, asset])) }));
                }
            })
            .catch(() => undefined);

        return () => {
            current = false;
        };
    }, [lookup]);

    function add(chosen: Asset[]) {
        const fresh = chosen.filter((asset) => !value.includes(asset.id));
        const room = max === null ? fresh.length : Math.max(max - value.length, 0);

        setKnown((known) => ({ ...known, ...Object.fromEntries(chosen.map((asset) => [asset.id, asset])) }));
        onChange([...value, ...fresh.slice(0, room).map((asset) => asset.id)]);
    }

    function move(index: number, by: -1 | 1) {
        const moved = [...value];

        [moved[index], moved[index + by]] = [moved[index + by], moved[index]];
        onChange(moved);
    }

    async function upload(files: File[]) {
        setUploading(true);
        setProblem(null);

        const uploaded: Asset[] = [];

        for (const file of files) {
            const answer = await uploadAsset(file, picturesOnly ? { only: 'image' } : {});

            if ('asset' in answer) {
                uploaded.push(answer.asset);
            } else {
                setProblem(answer.problem);
            }
        }

        add(uploaded);
        setUploading(false);
    }

    return (
        <div className="flex flex-col gap-3">
            <div className={cn('flex flex-col rounded-lg border border-input', invalid && 'border-destructive')}>
                {value.length === 0 && (
                    <p className="px-4 py-6 text-center text-sm text-muted-foreground">
                        {t(picturesOnly ? 'entries.assets.empty_images' : 'entries.assets.empty_files')}
                    </p>
                )}

                <ul className="divide-y">
                    {value.map((asset, index) => {
                        const file = known[asset];

                        return (
                            <li key={asset} className="flex items-center gap-3 p-2">
                                {file ? (
                                    <AssetThumbnail asset={file} className="size-14 shrink-0 rounded-md border" />
                                ) : (
                                    <span className="size-14 shrink-0 rounded-md bg-muted" />
                                )}
                                <span className="flex min-w-0 flex-1 flex-col">
                                    <span className="truncate text-sm font-medium">
                                        {file?.name ?? (lookup ? '…' : t('entries.assets.missing'))}
                                    </span>
                                    {file && (
                                        <span className="text-xs text-muted-foreground">
                                            {fileSize(file.size, locale)}
                                        </span>
                                    )}
                                </span>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    disabled={index === 0}
                                    aria-label={t('entries.assets.move_up')}
                                    title={t('entries.assets.move_up')}
                                    onClick={() => move(index, -1)}
                                >
                                    <ArrowUpIcon />
                                </Button>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    disabled={index === value.length - 1}
                                    aria-label={t('entries.assets.move_down')}
                                    title={t('entries.assets.move_down')}
                                    onClick={() => move(index, 1)}
                                >
                                    <ArrowDownIcon />
                                </Button>
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={t('entries.assets.remove')}
                                    title={t('entries.assets.remove')}
                                    onClick={() => onChange(value.filter((other) => other !== asset))}
                                >
                                    <XIcon />
                                </Button>
                            </li>
                        );
                    })}
                </ul>
            </div>

            <div className="flex flex-wrap items-center gap-2">
                <Button
                    id={id}
                    type="button"
                    variant="outline"
                    disabled={uploading || full}
                    onClick={() => input.current?.click()}
                >
                    <UploadIcon />
                    {t(uploading ? 'entries.image.uploading' : 'entries.assets.upload')}
                </Button>
                <Button type="button" variant="outline" disabled={full} onClick={() => setChoosing(true)}>
                    {picturesOnly ? <ImagesIcon /> : <FilesIcon />}
                    {t('entries.image.choose')}
                </Button>
                <p className="text-sm text-muted-foreground">
                    {max === null
                        ? t('entries.assets.hint', { max: maxUpload })
                        : t('entries.assets.hint_max', { count: value.length, most: max })}
                </p>
            </div>

            <input
                ref={input}
                type="file"
                multiple
                accept={picturesOnly ? imageTypes : assetTypes}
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

            <AssetPicker
                open={choosing}
                onOpenChange={setChoosing}
                onChoose={(asset) => add([asset])}
                any={!picturesOnly}
            />

            {problem && (
                <p role="alert" className="text-sm text-destructive">
                    {message(problem)?.replaceAll(':max', String(maxUpload))}
                </p>
            )}
        </div>
    );
}
