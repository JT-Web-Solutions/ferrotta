import { jsonHeaders } from '@/lib/http';
import type { Asset } from '@/types';

/** The pictures an image field takes, as a file input's `accept`. */
export const imageTypes = 'image/jpeg,image/png,image/gif,image/bmp,image/webp,image/svg+xml,.svg';

/** The file types the asset library takes, as a file input's `accept`. */
export const assetTypes = `${imageTypes},application/pdf,video/mp4,video/webm,video/quicktime`;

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

/** The address of the list that shows a folder of a container. */
export function assetsUrl(container: string, folder = '', filters: Record<string, string> = {}) {
    const query = new URLSearchParams({ container, ...(folder ? { folder } : {}), ...filters });

    return `/admin/assets?${query}`;
}

interface Destination {
    container?: string;
    folder?: string;
    /** Set by an image field, which takes pictures only. */
    only?: 'image';
}

/** Uploads one file to the asset library. The answer is the new asset, or a message that says why not. */
/** Asks the AI service what a picture shows. Nothing is saved; the answer is a suggestion. */
export async function suggestAlt(asset: number): Promise<{ alt: string } | { problem: string }> {
    try {
        const response = await fetch(`/admin/assets/${asset}/alt-text`, { method: 'POST', headers: jsonHeaders() });
        const answer = (await response.json()) as { alt?: string; errors?: Record<string, string[]> };

        return response.ok && answer.alt
            ? { alt: answer.alt }
            : { problem: answer.errors?.alt?.[0] ?? 'assets.alt.suggest.failed' };
    } catch {
        return { problem: 'assets.alt.suggest.failed' };
    }
}

export async function uploadAsset(
    file: File,
    { container, folder, only }: Destination = {},
): Promise<{ asset: Asset } | { problem: string }> {
    const body = new FormData();

    body.append('file', file);

    for (const [name, value] of Object.entries({ container, folder, only })) {
        if (value) {
            body.append(name, value);
        }
    }

    try {
        const response = await fetch('/admin/assets', { method: 'POST', headers: jsonHeaders(), body });

        // The server turns away a request that's too large before it reads what's in it.
        if (response.status === 413) {
            return { problem: 'validation.asset_too_large' };
        }

        const answer = (await response.json()) as Partial<Asset> & { errors?: Record<string, string[]> };

        if (response.ok && answer.id !== undefined) {
            return { asset: answer as Asset };
        }

        return { problem: Object.values(answer.errors ?? {})[0]?.[0] ?? 'assets.upload.failed' };
    } catch {
        return { problem: 'assets.upload.failed' };
    }
}
