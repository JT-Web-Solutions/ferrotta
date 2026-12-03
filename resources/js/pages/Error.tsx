import { Head, usePage } from '@inertiajs/react';
import {
    ArrowLeftIcon,
    ClockIcon,
    CompassIcon,
    GaugeIcon,
    type LucideIcon,
    ServerCrashIcon,
    ShieldOffIcon,
    TriangleAlertIcon,
    WrenchIcon,
} from 'lucide-react';

import { LocaleSwitcher } from '@/components/locale-switcher';
import { Button } from '@/components/ui/button';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

/** The statuses that have a text of their own. Every other one is explained by its class. */
const known: Record<number, LucideIcon> = {
    403: ShieldOffIcon,
    404: CompassIcon,
    419: ClockIcon,
    429: GaugeIcon,
    500: ServerCrashIcon,
    503: WrenchIcon,
};

export default function Error({ error }: Props) {
    const { url, props } = usePage<SharedProps>();
    const { t } = useTranslation();
    const { status } = error;
    const Icon = known[status] ?? TriangleAlertIcon;
    const text = status in known ? status : status >= 500 ? '5xx' : '4xx';
    const title = t(`errors.${text}.title` as TranslationKey);
    const inAdmin = url.startsWith('/admin');
    // A page that expired works again once it's loaded anew, so that's the way out of it.
    const expired = status === 419;

    return (
        <div className="flex min-h-svh flex-col bg-muted/40">
            <Head title={title} />

            <header className="flex items-center justify-between p-4">
                <p className="px-2 font-semibold tracking-wide">{props.name}</p>
                <LocaleSwitcher />
            </header>

            <main className="flex flex-1 items-center justify-center px-6 pb-24">
                <div className="flex w-full max-w-md flex-col items-center gap-6 text-center">
                    <span className="flex size-16 items-center justify-center rounded-2xl border bg-background shadow-xs">
                        <Icon className="size-7 text-muted-foreground" aria-hidden />
                    </span>

                    <div className="flex flex-col gap-3">
                        <p className="font-mono text-sm tracking-widest text-muted-foreground">
                            {t('errors.status', { status })}
                        </p>
                        <h1 className="text-3xl font-semibold tracking-tight text-balance">{title}</h1>
                        <p className="text-pretty text-muted-foreground">
                            {t(`errors.${text}.description` as TranslationKey)}
                        </p>
                    </div>

                    <div className="flex flex-wrap justify-center gap-3">
                        {expired ? (
                            <Button size="lg" onClick={() => window.location.reload()}>
                                {t('errors.reload')}
                            </Button>
                        ) : (
                            <>
                                <Button size="lg" variant="outline" onClick={() => window.history.back()}>
                                    <ArrowLeftIcon />
                                    {t('errors.back')}
                                </Button>
                                {/* A full page load, so nothing of the page that failed is kept. */}
                                <Button size="lg" nativeButton={false} render={<a href={inAdmin ? '/admin' : '/'} />}>
                                    {t(inAdmin ? 'errors.dashboard' : 'errors.home')}
                                </Button>
                            </>
                        )}
                    </div>
                </div>
            </main>
        </div>
    );
}
