import { router, usePage } from '@inertiajs/react';
import { GlobeIcon, SearchIcon } from 'lucide-react';
import { useState } from 'react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** From this many websites on, the menu has a box to search them. */
const searchable = 10;

/** Chooses the website whose content the admin shows. Hidden while there is only one to choose. */
export function WebsiteSwitcher() {
    const { websites, website, collection } = usePage<SharedProps & { collection?: { handle: string } }>().props;
    const { component } = usePage();
    const { t } = useTranslation();
    const [term, setTerm] = useState('');
    const [open, setOpen] = useState(false);

    if (websites.length < 2) {
        return null;
    }

    const wanted = term.trim().toLowerCase();
    const matches = websites.filter((option) =>
        [option.name, option.handle, option.lang, option.url].some((text) => text.toLowerCase().includes(wanted)),
    );

    function show(open: boolean) {
        setOpen(open);

        if (!open) {
            setTerm('');
        }
    }

    function choose(handle: string) {
        show(false);
        router.put(
            '/admin/website',
            { website: handle },
            {
                preserveScroll: true,
                // An entry belongs to one website, so from an entry the switch leads to the other website's list.
                onSuccess: () => {
                    if (collection && component.startsWith('Admin/Entries/') && component !== 'Admin/Entries/Index') {
                        router.visit(`/admin/collections/${collection.handle}/entries`);
                    }
                },
            },
        );
    }

    return (
        <DropdownMenu open={open} onOpenChange={show}>
            <DropdownMenuTrigger render={<Button variant="outline" size="sm" aria-label={t('websites.switch')} />}>
                <GlobeIcon />
                {websites.find((option) => option.handle === website)?.name}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-64">
                {websites.length >= searchable && (
                    <div className="relative p-1 pb-2">
                        <SearchIcon className="pointer-events-none absolute top-1/2 left-4 size-4 -translate-y-[calc(50%+2px)] text-muted-foreground" />
                        <Input
                            type="search"
                            autoFocus
                            aria-label={t('websites.search')}
                            placeholder={t('websites.search')}
                            className="pl-9"
                            value={term}
                            onChange={(event) => setTerm(event.target.value)}
                            // The menu would otherwise take the letters to jump to an item.
                            onKeyDown={(event) => {
                                if (event.key === 'Enter' && matches.length === 1) {
                                    choose(matches[0].handle);
                                } else if (!['ArrowDown', 'ArrowUp', 'Escape', 'Tab'].includes(event.key)) {
                                    event.stopPropagation();
                                }
                            }}
                        />
                    </div>
                )}
                <DropdownMenuRadioGroup
                    value={website ?? ''}
                    onValueChange={choose}
                    className="max-h-80 overflow-y-auto"
                >
                    {matches.map((option) => (
                        <DropdownMenuRadioItem key={option.handle} value={option.handle}>
                            {option.name}
                            <span className="ml-auto text-xs text-muted-foreground">{option.lang}</span>
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
                {matches.length === 0 && (
                    <p className="px-3 py-2 text-sm text-muted-foreground">{t('websites.search.empty')}</p>
                )}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
