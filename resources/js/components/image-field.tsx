import { ImageIcon, ImagesIcon, Trash2Icon, UploadIcon } from 'lucide-react';
import { useRef, useState } from 'react';

import { AssetPicker } from '@/components/asset-picker';
import { Button } from '@/components/ui/button';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import { cn } from 'cn';

interface Props {
    id: string;
    /** The image's path on the public disk, or nothing. */
    value: string;
    invalid?: boolean;
    onChange: (path: string) => void;
}

/** Holds one image: a new upload, or a picture from the asset library. */
export function ImageField({ id, value, invalid = false, onChange }: Props) {
    const { t, message } = useTranslation();
    const input = useRef<HTMLInputElement>(null);
    const [uploading, setUploading] = useState(false);
    const [problem, setProblem] = useState<string | null>(null);
    const [choosing, setChoosing] = useState(false);

    async function upload(file: File) {
        const body = new FormData();

        body.append('image', file);
        setUploading(true);
        setProblem(null);

        try {
            const response = await fetch('/admin/uploads', { method: 'POST', headers: jsonHeaders(), body });
            const answer = (await response.json()) as { path?: string; errors?: Record<string, string[]> };

            if (response.ok && answer.path) {
                onChange(answer.path);
            } else {
                setProblem(answer.errors?.image?.[0] ?? 'entries.image.failed');
            }
        } catch {
            setProblem('entries.image.failed');
        } finally {
            setUploading(false);
        }
    }

    return (
        <div className="flex flex-col gap-3">
            <div
                className={cn(
                    'flex flex-wrap items-center gap-4 rounded-lg border border-input p-3',
                    invalid && 'border-destructive',
                )}
            >
                {value ? (
                    <img src={`/storage/${value}`} alt="" className="h-24 max-w-48 rounded-md border object-contain" />
                ) : (
                    <span className="flex size-24 items-center justify-center rounded-md bg-muted text-muted-foreground">
                        <ImageIcon className="size-6" />
                    </span>
                )}

                <div className="flex flex-col gap-2">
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
                                    : value
                                      ? 'entries.image.replace'
                                      : 'entries.image.upload',
                            )}
                        </Button>
                        <Button type="button" variant="outline" onClick={() => setChoosing(true)}>
                            <ImagesIcon />
                            {t('entries.image.choose')}
                        </Button>
                        {value && (
                            <Button type="button" variant="ghost" onClick={() => onChange('')}>
                                <Trash2Icon />
                                {t('entries.image.remove')}
                            </Button>
                        )}
                    </div>
                    <p className="text-sm text-muted-foreground">{t('entries.image.hint')}</p>
                </div>
            </div>

            <input
                ref={input}
                type="file"
                accept="image/jpeg,image/png,image/gif,image/bmp,image/webp"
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

            <AssetPicker
                open={choosing}
                onOpenChange={setChoosing}
                onChoose={(asset) => {
                    setProblem(null);
                    onChange(asset.path);
                }}
            />

            {problem && (
                <p role="alert" className="text-sm text-destructive">
                    {message(problem)}
                </p>
            )}
        </div>
    );
}
