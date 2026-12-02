import { usePage } from '@inertiajs/react';
import { ImageIcon, ImagesIcon, Trash2Icon, UploadIcon } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { AssetPicker } from '@/components/asset-picker';
import { Button } from '@/components/ui/button';
import { imageTypes, uploadAsset } from '@/lib/assets';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import type { Asset, SharedProps } from '@/types';
import { cn } from 'cn';

interface Props {
    id: string;
    /**
     * The id of the picture in the asset library, or nothing. An entry saved before the library
     * existed holds the file's path on the public disk instead.
     */
    value: number | string | null;
    invalid?: boolean;
    onChange: (asset: number | null) => void;
}

/** Holds one image: a new upload, or a picture from the asset library. */
export function ImageField({ id, value, invalid = false, onChange }: Props) {
    const { t, message } = useTranslation();
    const { max_upload_mb: maxUpload } = usePage<SharedProps>().props;
    const input = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [problem, setProblem] = useState<string | null>(null);
    const [choosing, setChoosing] = useState(false);
    /** The picture the field holds, once it's known. */
    const [asset, setAsset] = useState<Asset | null>(null);

    const filled = value !== null && value !== '';
    const known = typeof value === 'number' && asset?.id === value ? asset : null;
    const preview = typeof value === 'string' && value ? `/storage/${value}` : known?.url;

    useEffect(() => {
        if (typeof value !== 'number' || asset?.id === value) {
            return;
        }

        let current = true;

        void fetch(`/admin/asset-options?ids=${value}`, { headers: jsonHeaders() })
            .then((response) => (response.ok ? (response.json() as Promise<Asset[]>) : []))
            .then(([found]) => {
                if (current && found) {
                    setAsset(found);
                }
            })
            .catch(() => undefined);

        return () => {
            current = false;
        };
    }, [value, asset]);

    function take(chosen: Asset) {
        setProblem(null);
        setAsset(chosen);
        onChange(chosen.id);
    }

    async function upload(file: File) {
        setUploading(true);
        setProblem(null);

        const answer = await uploadAsset(file, { only: 'image' });

        if ('asset' in answer) {
            take(answer.asset);
        } else {
            setProblem(answer.problem);
        }

        setUploading(false);
    }

    return (
        <div className="flex flex-col gap-3">
            <div
                className={cn(
                    'flex flex-wrap items-center gap-4 rounded-lg border border-input p-3',
                    invalid && 'border-destructive',
                )}
            >
                {preview ? (
                    <img src={preview} alt="" className="h-24 max-w-48 rounded-md border object-contain" />
                ) : (
                    <span className="flex size-24 items-center justify-center rounded-md bg-muted text-muted-foreground">
                        <ImageIcon className="size-6" />
                    </span>
                )}

                <div className="flex min-w-0 flex-col gap-2">
                    {known && <p className="truncate text-sm font-medium">{known.name}</p>}
                    <div className="flex flex-wrap gap-2">
                        <Button
                            id={id}
                            type="button"
                            variant="outline"
                            disabled={uploading}
                            onClick={() => input.current?.click()}
                        >
                            <UploadIcon />
                            {t(
                                uploading
                                    ? 'entries.image.uploading'
                                    : filled
                                      ? 'entries.image.replace'
                                      : 'entries.image.upload',
                            )}
                        </Button>
                        <Button type="button" variant="outline" onClick={() => setChoosing(true)}>
                            <ImagesIcon />
                            {t('entries.image.choose')}
                        </Button>
                        {filled && (
                            <Button type="button" variant="ghost" onClick={() => onChange(null)}>
                                <Trash2Icon />
                                {t('entries.image.remove')}
                            </Button>
                        )}
                    </div>
                    <p className="text-sm text-muted-foreground">{t('entries.image.hint', { max: maxUpload })}</p>
                </div>
            </div>

            <input
                ref={input}
                type="file"
                accept={imageTypes}
                className="hidden"
                onChange={(event) => {
                    const file = event.target.files?.[0];

                    if (file) {
                        void upload(file);
                    }

                    // Choosing the same file again should upload it again.
                    event.target.value = '';
                }}
            />

            <AssetPicker open={choosing} onOpenChange={setChoosing} onChoose={take} />

            {problem && (
                <p role="alert" className="text-sm text-destructive">
                    {message(problem)?.replaceAll(':max', String(maxUpload))}
                </p>
            )}
        </div>
    );
}
