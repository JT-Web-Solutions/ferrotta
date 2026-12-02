import type { LucideIcon } from 'lucide-react';

import { cn } from 'cn';

interface Props {
    label: string;
    icon: LucideIcon;
    active?: boolean;
    disabled?: boolean;
    onClick: () => void;
}

/** An icon button in an editor's toolbar. */
export function ToolbarButton({ label, icon: Icon, active = false, disabled = false, onClick }: Props) {
    return (
        <button
            type="button"
            title={label}
            aria-label={label}
            aria-pressed={active}
            disabled={disabled}
            // Keeps the text selection in the editor while the button is pressed.
            onMouseDown={(event) => event.preventDefault()}
            onClick={onClick}
            className={cn(
                'inline-flex size-8 items-center justify-center rounded-md text-muted-foreground transition-colors outline-none hover:bg-muted hover:text-foreground focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-40',
                active && 'bg-muted text-foreground',
            )}
        >
            <Icon className="size-4" />
        </button>
    );
}
