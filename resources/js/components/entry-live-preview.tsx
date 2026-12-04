import { useEffect, useRef, useState } from 'react';

import { jsonHeaders } from '@/lib/http';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** Where the form's values are sent to be drawn as the entry's page. */
    url: string;
    /** What the form holds, as it would be saved. */
    values: unknown;
}

/** The entry's page next to its form, drawn again whenever typing pauses. Nothing is saved for it. */
export function EntryLivePreview({ url, values }: Props) {
    const { t } = useTranslation();
    const frame = useRef<HTMLIFrameElement>(null);
    /** Whether the form holds something that can't be saved, so the page shown is an earlier state. */
    const [stale, setStale] = useState(false);
    const body = JSON.stringify(values);

    useEffect(() => {
        const request = new AbortController();

        const pending = setTimeout(() => {
            fetch(url, {
                method: 'POST',
                headers: { ...jsonHeaders(), 'Content-Type': 'application/json' },
                body,
                signal: request.signal,
            })
                .then(async (response) => {
                    if (!response.ok) {
                        setStale(true);

                        return;
                    }

                    const page = await response.text();
                    const shown = frame.current;

                    if (shown) {
                        // The page is drawn anew, and stays where the editor had scrolled to.
                        const top = shown.contentWindow?.scrollY ?? 0;

                        shown.onload = () => shown.contentWindow?.scrollTo(0, top);
                        shown.srcdoc = page;
                    }

                    setStale(false);
                })
                .catch(() => {
                    // A request that was overtaken by the next one, or a connection that dropped.
                });
        }, 400);

        return () => {
            clearTimeout(pending);
            request.abort();
        };
    }, [url, body]);

    return (
        <div className="sticky top-20 flex h-[calc(100svh-7rem)] flex-col gap-2">
            {/* Without scripts, nothing in the page can reach into the admin around it. */}
            <iframe
                ref={frame}
                title={t('entries.live_preview')}
                sandbox="allow-same-origin"
                className="min-h-0 flex-1 rounded-lg border bg-white"
            />
            <p className="text-sm text-muted-foreground" role="status">
                {t(stale ? 'entries.live_preview.stale' : 'entries.live_preview.description')}
            </p>
        </div>
    );
}
