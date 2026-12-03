import { Link, router, usePage } from '@inertiajs/react';
import {
    ChevronsUpDownIcon,
    CircleHelpIcon,
    FileTextIcon,
    GlobeIcon,
    ImageIcon,
    KeyRoundIcon,
    LayoutDashboardIcon,
    LogOutIcon,
    type LucideIcon,
    NavigationIcon,
    SettingsIcon,
    UsersIcon,
} from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { DocsPanel } from '@/components/docs-panel';
import { LocaleSwitcher } from '@/components/locale-switcher';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Separator } from '@/components/ui/separator';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarGroup,
    SidebarGroupContent,
    SidebarGroupLabel,
    SidebarHeader,
    SidebarInset,
    SidebarMenu,
    SidebarMenuBadge,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarRail,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { useShortcut } from '@/lib/shortcuts';
import type { SharedProps } from '@/types';

interface NavItem {
    title: TranslationKey;
    icon: LucideIcon;
    /** Sections without an href are planned but not built yet. */
    href?: string;
}

const navigation: { label: TranslationKey; items: NavItem[] }[] = [
    {
        label: 'nav.overview',
        items: [{ title: 'nav.dashboard', icon: LayoutDashboardIcon, href: '/admin' }],
    },
    {
        label: 'nav.content',
        items: [
            { title: 'nav.collections', icon: FileTextIcon, href: '/admin/collections' },
            { title: 'nav.navigation', icon: NavigationIcon, href: '/admin/navigation' },
            { title: 'nav.globals', icon: GlobeIcon, href: '/admin/globals' },
            { title: 'nav.assets', icon: ImageIcon, href: '/admin/assets' },
        ],
    },
    {
        label: 'nav.system',
        items: [
            { title: 'nav.users', icon: UsersIcon },
            { title: 'nav.settings', icon: SettingsIcon, href: '/admin/settings' },
        ],
    },
];

/** The dashboard only matches itself; every other section also matches the pages below it. */
function isCurrent(url: string, href: string) {
    const path = url.split('?')[0];

    return href === '/admin' ? path === href : path === href || path.startsWith(`${href}/`);
}

/** The documentation page that explains the screen an Inertia page component draws. */
function docsPageFor(component: string) {
    if (component.startsWith('Admin/Collections/')) {
        return 'collections';
    }

    if (component.startsWith('Admin/Entries/')) {
        return 'entries';
    }

    if (component.startsWith('Admin/Assets/') || component.startsWith('Admin/AssetContainers/')) {
        return 'assets';
    }

    if (component.startsWith('Admin/Navigation/')) {
        return 'navigation';
    }

    if (component.startsWith('Admin/Globals/')) {
        return 'globals';
    }

    if (component.startsWith('Admin/Settings/')) {
        return 'settings';
    }

    return component === 'Admin/Password' ? 'passwords' : 'admin';
}

interface Props {
    title: string;
    children: ReactNode;
}

export default function AdminLayout({ title, children }: Props) {
    const { url, component, props } = usePage<SharedProps>();
    const { name, auth } = props;
    const { t } = useTranslation();
    const [docsOpen, setDocsOpen] = useState(false);

    // Saving and searching only take the shortcut on pages that have something to save or search.
    useShortcut('s', () => {
        const form = document.querySelector<HTMLFormElement>('form[data-save]');

        form?.requestSubmit();

        return form !== null;
    });

    useShortcut('f', () => {
        const search = document.querySelector<HTMLInputElement>('input[data-search]');

        search?.focus();
        search?.select();

        return search !== null;
    });

    useShortcut('k', () => {
        setDocsOpen(!docsOpen);

        return true;
    });

    return (
        <TooltipProvider>
            <SidebarProvider>
                <Sidebar collapsible="icon">
                    <SidebarHeader>
                        <SidebarMenu>
                            <SidebarMenuItem>
                                <SidebarMenuButton size="lg" render={<Link href="/admin" />}>
                                    <span className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sm font-semibold text-sidebar-primary-foreground">
                                        {name.charAt(0).toUpperCase()}
                                    </span>
                                    <span className="truncate font-semibold tracking-wide">{name}</span>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>

                    <SidebarContent>
                        {navigation.map((group) => (
                            <SidebarGroup key={group.label}>
                                <SidebarGroupLabel>{t(group.label)}</SidebarGroupLabel>
                                <SidebarGroupContent>
                                    <SidebarMenu>
                                        {group.items.map((item) => (
                                            <SidebarMenuItem key={item.title}>
                                                {item.href ? (
                                                    <SidebarMenuButton
                                                        tooltip={t(item.title)}
                                                        isActive={isCurrent(url, item.href)}
                                                        render={<Link href={item.href} />}
                                                    >
                                                        <item.icon />
                                                        <span>{t(item.title)}</span>
                                                    </SidebarMenuButton>
                                                ) : (
                                                    <>
                                                        <SidebarMenuButton
                                                            tooltip={t('nav.planned', { title: t(item.title) })}
                                                            disabled
                                                        >
                                                            <item.icon />
                                                            <span>{t(item.title)}</span>
                                                        </SidebarMenuButton>
                                                        <SidebarMenuBadge className="text-muted-foreground">
                                                            {t('nav.soon')}
                                                        </SidebarMenuBadge>
                                                    </>
                                                )}
                                            </SidebarMenuItem>
                                        ))}
                                    </SidebarMenu>
                                </SidebarGroupContent>
                            </SidebarGroup>
                        ))}
                    </SidebarContent>

                    {auth.user && (
                        <SidebarFooter>
                            <SidebarMenu>
                                <SidebarMenuItem>
                                    <DropdownMenu>
                                        <DropdownMenuTrigger render={<SidebarMenuButton size="lg" />}>
                                            <span className="grid flex-1 text-left leading-tight">
                                                <span className="truncate font-medium">{auth.user.name}</span>
                                                <span className="truncate text-xs text-muted-foreground">
                                                    {auth.user.email}
                                                </span>
                                            </span>
                                            <ChevronsUpDownIcon className="ml-auto" />
                                        </DropdownMenuTrigger>
                                        <DropdownMenuContent side="top" align="start">
                                            <DropdownMenuItem render={<Link href="/admin/password" />}>
                                                <KeyRoundIcon />
                                                {t('passwords.change.title')}
                                            </DropdownMenuItem>
                                            <DropdownMenuItem onClick={() => router.post('/admin/logout')}>
                                                <LogOutIcon />
                                                {t('auth.logout')}
                                            </DropdownMenuItem>
                                        </DropdownMenuContent>
                                    </DropdownMenu>
                                </SidebarMenuItem>
                            </SidebarMenu>
                        </SidebarFooter>
                    )}

                    <SidebarRail />
                </Sidebar>

                <SidebarInset className="min-w-0">
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <Separator orientation="vertical" className="mr-2 data-[orientation=vertical]:h-4" />
                        <h1 className="text-sm font-medium">{title}</h1>
                        <div className="ml-auto flex items-center gap-2">
                            <Button variant="ghost" onClick={() => setDocsOpen(true)}>
                                <CircleHelpIcon />
                                <span className="hidden sm:inline">{t('docs.title')}</span>
                                <ShortcutHint shortcut="k" className="hidden sm:inline" />
                            </Button>
                            <LocaleSwitcher />
                        </div>
                    </header>
                    <main className="flex min-w-0 flex-1 flex-col gap-6 p-6">{children}</main>
                    <footer className="flex flex-wrap gap-x-2 border-t px-6 py-3 text-xs text-muted-foreground">
                        <span>© {new Date().getFullYear()} Jens Twesmann (JT Websolutions)</span>
                        <span aria-hidden>·</span>
                        <span>
                            {t('settings.system.version')} {props.version}
                        </span>
                    </footer>
                </SidebarInset>
            </SidebarProvider>
            <DocsPanel open={docsOpen} startPage={docsPageFor(component)} onOpenChange={setDocsOpen} />
        </TooltipProvider>
    );
}
