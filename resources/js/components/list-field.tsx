import { PlusIcon, Trash2Icon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';

interface Props {
    id: string;
    /** The most items the list may have, if it has a limit. */
    max: number | null;
    value: string[];
    invalid?: boolean;
    onChange: (items: string[]) => void;
}

/** Short texts in an order, such as the steps of a recipe. Enter in the last one starts the next. */
export function ListField({ id, max, value, invalid = false, onChange }: Props) {
    const { t } = useTranslation();
    const full = max !== null && value.length >= max;

    function add() {
        if (!full) {
            onChange([...value, '']);
        }
    }

    return (
        <div className="flex flex-col gap-2">
            {value.map((item, position) => (
                // Items have nothing else to tell them apart, and they're never reordered.
                // eslint-disable-next-line react/no-array-index-key
                <div key={position} className="flex items-center gap-2">
                    <Input
                        id={position === 0 ? id : undefined}
                        aria-label={t('fields.list.item', { number: position + 1 })}
                        aria-invalid={invalid}
                        // A new item is one the editor asked for, so typing goes on there.
                        autoFocus={item === '' && position === value.length - 1}
                        value={item}
                        onChange={(event) =>
                            onChange(value.map((other, at) => (at === position ? event.target.value : other)))
                        }
                        onKeyDown={(event) => {
                            // Enter starts the next item instead of saving the whole entry.
                            if (event.key === 'Enter') {
                                event.preventDefault();

                                if (position === value.length - 1 && item.trim() !== '') {
                                    add();
                                }
                            }
                        }}
                    />
                    <Button
                        type="button"
                        variant="ghost"
                        size="icon"
                        aria-label={t('fields.list.remove')}
                        title={t('fields.list.remove')}
                        onClick={() => onChange(value.filter((_, at) => at !== position))}
                    >
                        <Trash2Icon />
                    </Button>
                </div>
            ))}
            {!full && (
                <div>
                    <Button type="button" variant="outline" size="sm" onClick={add}>
                        <PlusIcon />
                        {t('fields.list.add')}
                    </Button>
                </div>
            )}
        </div>
    );
}
