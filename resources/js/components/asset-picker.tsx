import { useEffect, useState } from 'react';

import { AssetThumbnail } from '@/components/asset-thumbnail';
import { Input } from '@/components/ui/input';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';
import type { Asset } from '@/types';

interface Props {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    onChoose: (asset: Asset) => void;
    /** Whether every kind of file is offered. Otherwise only pictures are. */
    any?: boolean;
}

/** Lets a field take a file that's already in the asset library. */
export function AssetPicker({ open, onOpenChange, onChoose, any = false }: Props) {
    const { t } = useTranslation();
    const [term, setTerm] = useState('');
    const [assets, setAssets] = useState<Asset[] | null>(null);

    useEffect(() => {
        if (!open) {
            return;
        }

        let current = true;
        const query = new URLSearchParams({
            ...(term.trim() ? { search: term.trim() } : {}),
            ...(any ? { kind: 'any' } : {}),
        });
        const pending = setTimeout(
            () => {
                void fetch(`/admin/asset-options?${query}`, { headers: jsonHeaders() })
                    .then((response) => (response.ok ? (response.json() as Promise<Asset[]>) : []))
                    .then((found) => {
                        if (current) {
                            setAssets(found);
                        }
                    });
            },
            term ? 200 : 0,
        );

        return () => {
            current = false;
            clearTimeout(pending);
        };
    }, [open, term, any]);

    return (
        <Sheet open={open} onOpenChange={onOpenChange}>
            <SheetContent className="gap-0 data-[side=right]:w-full data-[side=right]:sm:max-w-2xl">
                <SheetHeader className="border-b">
                    <SheetTitle>{t('assets.picker.title')}</SheetTitle>
                    <SheetDescription>
                        {t(any ? 'assets.picker.description_any' : 'assets.picker.description')}
                    </SheetDescription>
                    <Input
                        type="search"
                        aria-label={t('common.search')}
                        placeholder={t('common.search')}
                        className="mt-2"
                        value={term}
                        onChange={(event) => setTerm(event.target.value)}
                    />
                </SheetHeader>
                <div className="flex-1 overflow-y-auto p-4">
                    {assets !== null && assets.length === 0 && (
                        <p className="rounded-lg border border-dashed px-6 py-10 text-center text-sm text-muted-foreground">
                            {t(
                                term.trim()
                                    ? 'assets.search.empty'
                                    : any
                                      ? 'assets.picker.empty_any'
                                      : 'assets.picker.empty',
                            )}
                        </p>
                    )}
                    <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3">
                        {assets?.map((asset) => (
                            <li key={asset.id}>
                                <button
                                    type="button"
                                    onClick={() => {
                                        onChoose(asset);
                                        onOpenChange(false);
                                    }}
                                    className="flex w-full flex-col overflow-hidden rounded-lg border bg-card text-left outline-none hover:border-ring focus-visible:ring-3 focus-visible:ring-ring/50"
                                >
                                    <AssetThumbnail asset={asset} className="aspect-square w-full" />
                                    <span className="flex flex-col gap-0.5 border-t px-3 py-2">
                                        <span className="truncate text-sm font-medium">{asset.name}</span>
                                        {asset.folder && (
                                            <span className="truncate text-xs text-muted-foreground">
                                                {asset.folder}
                                            </span>
                                        )}
                                    </span>
                                </button>
                            </li>
                        ))}
                    </ul>
                </div>
            </SheetContent>
        </Sheet>
    );
}
