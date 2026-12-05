import { BrandMark } from '@/components/brand-mark';
import { Head, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { LocaleSwitcher } from '@/components/locale-switcher';
import { StatusMessage } from '@/components/status-message';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import type { SharedProps } from '@/types';

interface Props {
    title: string;
    description: string;
    children: ReactNode;
}

/** The centered card used by pages that are open to people who aren't signed in. */
export default function GuestLayout({ title, description, children }: Props) {
    const { name, logo } = usePage<SharedProps>().props;

    return (
        <div className="flex min-h-svh flex-col bg-muted/40">
            <Head title={title} />

            <header className="flex justify-end p-4">
                <LocaleSwitcher />
            </header>

            <main className="flex flex-1 items-center justify-center px-4 pb-16">
                <div className="flex w-full max-w-sm flex-col gap-6">
                    {logo ? (
                        <img src={logo} alt={name} className="mx-auto max-h-16 max-w-56 object-contain" />
                    ) : (
                        <p className="flex items-center justify-center gap-2.5 text-xl font-semibold tracking-tight">
                            <BrandMark className="size-9" />
                            {name}
                        </p>
                    )}

                    <Card>
                        <CardHeader>
                            <CardTitle>{title}</CardTitle>
                            <CardDescription>{description}</CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            <StatusMessage />
                            {children}
                        </CardContent>
                    </Card>
                </div>
            </main>
        </div>
    );
}
