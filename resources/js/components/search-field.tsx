import { SearchIcon } from 'lucide-react';

import { ShortcutHint } from '@/components/shortcut-hint';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';

interface Props {
    value: string;
    onChange: (value: string) => void;
}

/** The search box of a list. ⌘/Ctrl+F moves the focus here. */
export function SearchField({ value, onChange }: Props) {
    const { t } = useTranslation();

    return (
        <div className="relative w-full max-w-sm">
            <SearchIcon className="pointer-events-none absolute top-1/2 left-3 size-4 -translate-y-1/2 text-muted-foreground" />
            <Input
                type="search"
                data-search
                aria-label={t('common.search')}
                placeholder={t('common.search')}
                className="pr-16 pl-9"
                value={value}
                onChange={(event) => onChange(event.target.value)}
            />
            <ShortcutHint shortcut="f" className="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2" />
        </div>
    );
}
