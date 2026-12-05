import { BrandMark } from '@/components/brand-mark';
import { Link, router, usePage } from '@inertiajs/react';
import {
    ChevronsUpDownIcon,
    CircleHelpIcon,
    CornerUpRightIcon,
    EyeIcon,
    FileTextIcon,
    ClipboardListIcon,
    GlobeIcon,
    HistoryIcon,
    ImageIcon,
    KeyRoundIcon,
    LayoutDashboardIcon,
    LogOutIcon,
    type LucideIcon,
    NavigationIcon,
    SettingsIcon,
    ShieldCheckIcon,
    TagsIcon,
    Undo2Icon,
    UsersIcon,
    WorkflowIcon,
    VenetianMaskIcon,
} from 'lucide-react';
import { Fragment, type ReactNode, useState } from 'react';

import { AdminSearch } from '@/components/admin-search';
import { DocsPanel } from '@/components/docs-panel';
import { LocaleSwitcher } from '@/components/locale-switcher';
import { WebsiteSwitcher } from '@/components/website-switcher';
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
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarProvider,
    SidebarRail,
    SidebarSeparator,
    SidebarTrigger,
} from '@/components/ui/sidebar';
import { TooltipProvider } from '@/components/ui/tooltip';
import { seesEntries, useCan } from '@/lib/auth';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { useShortcut } from '@/lib/shortcuts';
import { ViewOnly } from '@/lib/view-only';
import type { SharedProps } from '@/types';

interface NavItem {
    title: TranslationKey;
    icon: LucideIcon;
    href: string;
    /** Another address whose pages belong to the section. */
    also?: string;
    /** The permissions of which the user's role needs one to see the section. Without any, everyone sees it. */
    needs?: string[];
    /** Whether a line sets the section apart from the ones before it. */
    divided?: boolean;
}

const navigation: { label: TranslationKey; items: NavItem[] }[] = [
    {
        label: 'nav.overview',
        items: [{ title: 'nav.dashboard', icon: LayoutDashboardIcon, href: '/admin' }],
    },
    {
        label: 'nav.content',
        items: [
            {
                title: 'nav.collections',
                icon: FileTextIcon,
                href: '/admin/collections',
                needs: ['entries', 'collections.manage'],
            },
            {
                title: 'nav.taxonomies',
                icon: TagsIcon,
                href: '/admin/taxonomies',
                needs: ['taxonomies.view', 'taxonomies.manage'],
            },
            {
                title: 'nav.navigation',
                icon: NavigationIcon,
                href: '/admin/navigation',
                needs: ['navigation.view', 'navigation.manage'],
            },
            {
                title: 'nav.assets',
                icon: ImageIcon,
                href: '/admin/assets',
                needs: ['assets.view', 'assets.manage'],
                divided: true,
            },
            {
                title: 'nav.globals',
                icon: GlobeIcon,
                href: '/admin/globals',
                needs: ['globals.view', 'globals.manage'],
            },
            {
                title: 'nav.forms',
                icon: ClipboardListIcon,
                href: '/admin/forms',
                needs: ['forms.view', 'forms.manage'],
            },
            {
                title: 'nav.redirects',
                icon: CornerUpRightIcon,
                href: '/admin/redirects',
                needs: ['redirects.view'],
            },
        ],
    },
    {
        label: 'nav.system',
        items: [
            { title: 'nav.workflows', icon: WorkflowIcon, href: '/admin/workflows', needs: ['collections.manage'] },
            { title: 'nav.users', icon: UsersIcon, href: '/admin/users', also: '/admin/roles', needs: ['users'] },
            { title: 'nav.activity', icon: HistoryIcon, href: '/admin/activity', needs: ['users'] },
            { title: 'nav.settings', icon: SettingsIcon, href: '/admin/settings', needs: ['settings'] },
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

    if (component === 'Admin/Entries/Import') {
        return 'import';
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

    if (component.startsWith('Admin/Taxonomies/') || component.startsWith('Admin/Terms/')) {
        return 'taxonomies';
    }

    if (component.startsWith('Admin/Workflows/')) {
        return 'versions';
    }

    if (component.startsWith('Admin/Forms/')) {
        return 'forms';
    }

    if (component.startsWith('Admin/Redirects/')) {
        return 'redirects';
    }

    if (component.startsWith('Admin/Users/') || component.startsWith('Admin/Roles/')) {
        return 'users';
    }

    if (component.startsWith('Admin/Activity/')) {
        return 'activity';
    }

    if (component === 'Admin/TwoFactor') {
        return 'two-factor';
    }

    if (component === 'Admin/Settings/Api') {
        return 'api';
    }

    if (component.startsWith('Admin/Settings/')) {
        return 'settings';
    }

    return component === 'Admin/Password' ? 'passwords' : 'admin';
}

interface Props {
    title: string;
    /** Whether the user's role lets them see the page without changing what it shows. */
    viewOnly?: boolean;
    children: ReactNode;
}

export default function AdminLayout({ title, viewOnly = false, children }: Props) {
    const { url, component, props } = usePage<SharedProps>();
    const { name, auth, logo } = props;
    const { t } = useTranslation();
    const [docsOpen, setDocsOpen] = useState(false);
    const can = useCan();
    // The entries of a single collection are enough to see the collections.
    const allowed = (permission: string) =>
        permission === 'entries' ? seesEntries(auth.permissions) : can(permission);

    // A group disappears when the user's role includes none of its sections.
    const sections = navigation
        .map((group) => ({
            ...group,
            items: group.items.filter((item) => !item.needs || item.needs.some(allowed)),
        }))
        .filter((group) => group.items.length > 0);

    // Saving only takes the shortcut on pages that have something to save.
    useShortcut('s', () => {
        const form = document.querySelector<HTMLFormElement>('form[data-save]');

        form?.requestSubmit();

        return form !== null;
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
                                    {logo ? (
                                        <img
                                            src={logo}
                                            alt=""
                                            className="h-8 max-w-24 shrink-0 object-contain object-left"
                                        />
                                    ) : (
                                        <BrandMark className="size-8!" />
                                    )}
                                    <span className="truncate font-semibold tracking-wide">{name}</span>
                                </SidebarMenuButton>
                            </SidebarMenuItem>
                        </SidebarMenu>
                    </SidebarHeader>

                    <SidebarContent>
                        {sections.map((group) => (
                            <SidebarGroup key={group.label}>
                                <SidebarGroupLabel>{t(group.label)}</SidebarGroupLabel>
                                <SidebarGroupContent>
                                    <SidebarMenu>
                                        {group.items.map((item, index) => (
                                            <Fragment key={item.title}>
                                                {/* No line above a section that the user's role leaves standing first. */}
                                                {item.divided && index > 0 && <SidebarSeparator className="my-1" />}
                                                <SidebarMenuItem>
                                                    <SidebarMenuButton
                                                        tooltip={t(item.title)}
                                                        isActive={
                                                            isCurrent(url, item.href) ||
                                                            (item.also !== undefined && isCurrent(url, item.also))
                                                        }
                                                        render={<Link href={item.href} />}
                                                    >
                                                        <item.icon />
                                                        <span>{t(item.title)}</span>
                                                    </SidebarMenuButton>
                                                </SidebarMenuItem>
                                            </Fragment>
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
                                                <span className="truncate text-xs text-sidebar-foreground/60">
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
                                            <DropdownMenuItem render={<Link href="/admin/two-factor" />}>
                                                <ShieldCheckIcon />
                                                {t('two_factor.title')}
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
                    {auth.user && auth.impersonator && (
                        <div
                            role="status"
                            className="sticky top-0 z-20 flex min-h-11 flex-wrap items-center justify-center gap-x-4 gap-y-1 bg-amber-400 px-4 py-1.5 text-sm font-medium text-amber-950"
                        >
                            <span className="flex items-center gap-2">
                                <VenetianMaskIcon className="size-4" aria-hidden />
                                {t('users.impersonating', { name: auth.user.name })}
                            </span>
                            <Button
                                size="sm"
                                variant="outline"
                                className="border-amber-950/25 bg-transparent text-amber-950 hover:bg-amber-950/10 hover:text-amber-950"
                                onClick={() => router.delete('/admin/impersonation')}
                            >
                                <Undo2Icon />
                                {t('users.impersonation.leave', { name: auth.impersonator.name })}
                            </Button>
                        </div>
                    )}
                    {/* The search sits in the middle, whatever the title and the buttons beside it take. */}
                    <header className="grid h-14 shrink-0 grid-cols-[minmax(0,1fr)_minmax(8rem,28rem)_minmax(0,1fr)] items-center gap-4 border-b px-4">
                        <div className="flex min-w-0 items-center gap-2">
                            <SidebarTrigger className="-ml-1" />
                            <Separator orientation="vertical" className="mr-2 data-[orientation=vertical]:h-4" />
                            <h1 className="truncate text-sm font-medium">{title}</h1>
                        </div>
                        <AdminSearch />
                        <div className="flex items-center justify-end gap-2">
                            <Button variant="ghost" onClick={() => setDocsOpen(true)}>
                                <CircleHelpIcon />
                                <span className="hidden lg:inline">{t('docs.title')}</span>
                                <ShortcutHint shortcut="k" className="hidden lg:inline" />
                            </Button>
                            <WebsiteSwitcher />
                            <LocaleSwitcher />
                        </div>
                    </header>
                    <main className="flex min-w-0 flex-1 flex-col gap-6 p-6">
                        {viewOnly ? (
                            <>
                                <p className="flex items-center gap-2 rounded-md border bg-muted/50 px-3 py-2 text-sm text-muted-foreground">
                                    <EyeIcon className="size-4 shrink-0" />
                                    {t('common.view_only')}
                                </p>
                                {/* Disables every field and button of the page at once. */}
                                <fieldset disabled className="flex min-w-0 flex-col gap-6">
                                    <ViewOnly value>{children}</ViewOnly>
                                </fieldset>
                            </>
                        ) : (
                            children
                        )}
                    </main>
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
