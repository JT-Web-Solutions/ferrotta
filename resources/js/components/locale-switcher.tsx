import { router, usePage } from '@inertiajs/react';
import { LanguagesIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslation } from '@/lib/i18n';
import type { Locale, SharedProps } from '@/types';

// Each language is named in its own language so people can find theirs.
const names: Record<Locale, string> = { en: 'English', de: 'Deutsch' };

export function LocaleSwitcher() {
    const { locales } = usePage<SharedProps>().props;
    const { locale, t } = useTranslation();

    return (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="ghost" size="sm" aria-label={t('locale.label')} />}>
                <LanguagesIcon />
                {names[locale]}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-36">
                <DropdownMenuRadioGroup
                    value={locale}
                    onValueChange={(value: Locale) =>
                        router.put('/locale', { locale: value }, { preserveScroll: true })
                    }
                >
                    {locales.map((option) => (
                        <DropdownMenuRadioItem key={option} value={option}>
                            {names[option]}
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
