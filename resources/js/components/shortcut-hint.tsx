import { shortcutLabel } from '@/lib/shortcuts';
import { cn } from 'cn';

/** Shows a shortcut next to the control it triggers, such as `⌘S` on a save button. */
export function ShortcutHint({ shortcut, className }: { shortcut: string; className?: string }) {
    return (
        <kbd className={cn('font-sans text-xs font-normal opacity-60', className)} aria-hidden="true">
            {shortcutLabel(shortcut)}
        </kbd>
    );
}
