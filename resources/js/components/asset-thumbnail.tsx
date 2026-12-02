import { FileTextIcon } from 'lucide-react';

import type { Asset } from '@/types';
import { cn } from 'cn';

/** A picture's preview, or an icon for a file that has none. */
export function AssetThumbnail({ asset, className }: { asset: Asset; className?: string }) {
    return (
        <span className={cn('flex items-center justify-center overflow-hidden bg-muted', className)}>
            {asset.image ? (
                <img src={asset.url} alt="" loading="lazy" className="size-full object-contain" />
            ) : (
                <FileTextIcon className="size-8 text-muted-foreground" />
            )}
        </span>
    );
}
