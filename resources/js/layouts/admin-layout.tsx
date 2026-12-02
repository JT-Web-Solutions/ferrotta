import { Link, router, usePage } from '@inertiajs/react';
import {
    ChevronsUpDownIcon,
    FileTextIcon,
    ImageIcon,
    KeyRoundIcon,
    LayoutDashboardIcon,
    LogOutIcon,
    type LucideIcon,
    NavigationIcon,
    SettingsIcon,
    UsersIcon,
} from 'lucide-react';
import type { ReactNode } from 'react';

import { LocaleSwitcher } from '@/components/locale-switcher';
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
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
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
            { title: 'nav.collections', icon: FileTextIcon },
            { title: 'nav.navigation', icon: NavigationIcon },
            { title: 'nav.assets', icon: ImageIcon },
        ],
    },
    {
        label: 'nav.system',
        items: [
            { title: 'nav.users', icon: UsersIcon },
            { title: 'nav.settings', icon: SettingsIcon },
        ],
    },
];

interface Props {
    title: string;
    children: ReactNode;
}

export default function AdminLayout({ title, children }: Props) {
    const { url, props } = usePage<SharedProps>();
    const { name, auth } = props;
    const { t } = useTranslation();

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
                                                        isActive={url === item.href}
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

                <SidebarInset>
                    <header className="flex h-14 shrink-0 items-center gap-2 border-b px-4">
                        <SidebarTrigger className="-ml-1" />
                        <Separator orientation="vertical" className="mr-2 data-[orientation=vertical]:h-4" />
                        <h1 className="text-sm font-medium">{title}</h1>
                        <div className="ml-auto">
                            <LocaleSwitcher />
                        </div>
                    </header>
                    <main className="flex flex-1 flex-col gap-6 p-6">{children}</main>
                </SidebarInset>
            </SidebarProvider>
            <Toaster />
        </TooltipProvider>
    );
}
