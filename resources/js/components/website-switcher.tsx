import { router, usePage } from '@inertiajs/react';
import { GlobeIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuRadioGroup,
    DropdownMenuRadioItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** Chooses the website whose content the admin shows. Hidden while there is only one. */
export function WebsiteSwitcher() {
    const { websites, website, collection } = usePage<SharedProps & { collection?: { handle: string } }>().props;
    const { component } = usePage();
    const { t } = useTranslation();

    if (websites.length < 2) {
        return null;
    }

    function choose(handle: string) {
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
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="outline" size="sm" aria-label={t('websites.switch')} />}>
                <GlobeIcon />
                {websites.find((option) => option.handle === website)?.name}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end" className="w-56">
                <DropdownMenuRadioGroup value={website} onValueChange={choose}>
                    {websites.map((option) => (
                        <DropdownMenuRadioItem key={option.handle} value={option.handle}>
                            {option.name}
                            <span className="ml-auto text-xs text-muted-foreground">{option.lang}</span>
                        </DropdownMenuRadioItem>
                    ))}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
