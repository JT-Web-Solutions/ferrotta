import { useEffect, useEffectEvent } from 'react';

/** Apple keyboards use ⌘ where others use Ctrl. */
export function usesCommandKey() {
    return typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
}

/** How a shortcut is written on this device, such as `⌘S` or `Ctrl+S`. */
export function shortcutLabel(key: string) {
    return usesCommandKey() ? `⌘${key.toUpperCase()}` : `Ctrl+${key.toUpperCase()}`;
}

/**
 * Runs the handler for ⌘/Ctrl plus a letter, wherever the focus is.
 *
 * The handler says whether it took the shortcut. When it didn't, the browser does what it always does.
 */
export function useShortcut(key: string, handler: () => boolean) {
    const run = useEffectEvent(handler);

    useEffect(() => {
        function onKeyDown(event: KeyboardEvent) {
            const modifier = usesCommandKey() ? event.metaKey && !event.ctrlKey : event.ctrlKey && !event.metaKey;

            if (modifier && !event.altKey && !event.shiftKey && event.key.toLowerCase() === key && run()) {
                event.preventDefault();
            }
        }

        window.addEventListener('keydown', onKeyDown);

        return () => window.removeEventListener('keydown', onKeyDown);
    }, [key]);
}
