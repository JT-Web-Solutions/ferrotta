import { jsonHeaders } from '@/lib/http';
import type { Asset } from '@/types';

/** The file types the asset library takes, as a file input's `accept`. */
export const assetTypes = 'image/jpeg,image/png,image/gif,image/bmp,image/webp,application/pdf';

/** A file's size the way people read it, such as `1.4 MB`. */
export function fileSize(bytes: number, locale: string) {
    const units = ['byte', 'kilobyte', 'megabyte', 'gigabyte'];
    let size = bytes;
    let unit = 0;

    while (size >= 1024 && unit < units.length - 1) {
        size /= 1024;
        unit += 1;
    }

    return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: units[unit],
        unitDisplay: unit === 0 ? 'long' : 'short',
        maximumFractionDigits: unit < 2 ? 0 : 1,
    }).format(size);
}

/** Uploads one file to the asset library. The answer is the new asset, or a message that says why not. */
export async function uploadAsset(file: File): Promise<{ asset: Asset } | { problem: string }> {
    const body = new FormData();

    body.append('file', file);

    try {
        const response = await fetch('/admin/assets', { method: 'POST', headers: jsonHeaders(), body });
        const answer = (await response.json()) as Partial<Asset> & { errors?: Record<string, string[]> };

        if (response.ok && answer.id !== undefined) {
            return { asset: answer as Asset };
        }

        return { problem: answer.errors?.file?.[0] ?? 'assets.upload.failed' };
    } catch {
        return { problem: 'assets.upload.failed' };
    }
}
