import { PlusIcon, Trash2Icon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';

interface Props {
    id: string;
    /** The table's rows, each with the same number of cells. */
    value: string[][];
    invalid?: boolean;
    onChange: (rows: string[][]) => void;
}

/** Rows of cells that each hold a short text. Whether the first row is a heading is the template's choice. */
export function TableField({ id, value, invalid = false, onChange }: Props) {
    const { t } = useTranslation();
    const columns = Math.max(0, ...value.map((row) => row.length));

    function setCell(row: number, column: number, text: string) {
        onChange(
            value.map((cells, at) =>
                at === row ? cells.map((cell, index) => (index === column ? text : cell)) : cells,
            ),
        );
    }

    if (value.length === 0) {
        return (
            <div>
                <Button type="button" variant="outline" size="sm" onClick={() => onChange([['', '']])}>
                    <PlusIcon />
                    {t('fields.table.start')}
                </Button>
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-2">
            <div className="overflow-x-auto rounded-lg border p-2">
                <table className="w-full border-separate border-spacing-1">
                    <thead>
                        <tr>
                            {Array.from({ length: columns }, (_, column) => (
                                <th key={column} className="text-center font-normal">
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        disabled={columns === 1}
                                        aria-label={t('fields.table.remove_column', { number: column + 1 })}
                                        title={t('fields.table.remove_column', { number: column + 1 })}
                                        onClick={() =>
                                            onChange(value.map((row) => row.filter((_, at) => at !== column)))
                                        }
                                    >
                                        <Trash2Icon />
                                    </Button>
                                </th>
                            ))}
                            <th />
                        </tr>
                    </thead>
                    <tbody>
                        {value.map((row, position) => (
                            // Rows have nothing else to tell them apart, and they're never reordered.
                            // eslint-disable-next-line react/no-array-index-key
                            <tr key={position}>
                                {Array.from({ length: columns }, (_, column) => (
                                    <td key={column} className="min-w-32">
                                        <Input
                                            id={position === 0 && column === 0 ? id : undefined}
                                            aria-label={t('fields.table.cell', {
                                                row: position + 1,
                                                column: column + 1,
                                            })}
                                            aria-invalid={invalid}
                                            value={row[column] ?? ''}
                                            onChange={(event) => setCell(position, column, event.target.value)}
                                            onKeyDown={(event) => {
                                                // Enter stays in the table instead of saving the whole entry.
                                                if (event.key === 'Enter') {
                                                    event.preventDefault();
                                                }
                                            }}
                                        />
                                    </td>
                                ))}
                                <td className="w-px">
                                    <Button
                                        type="button"
                                        variant="ghost"
                                        size="icon"
                                        aria-label={t('fields.table.remove_row', { number: position + 1 })}
                                        title={t('fields.table.remove_row', { number: position + 1 })}
                                        onClick={() => onChange(value.filter((_, at) => at !== position))}
                                    >
                                        <Trash2Icon />
                                    </Button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>
            </div>
            <div className="flex flex-wrap gap-2">
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => onChange([...value, Array.from({ length: columns }, () => '')])}
                >
                    <PlusIcon />
                    {t('fields.table.add_row')}
                </Button>
                <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    disabled={columns >= 20}
                    onClick={() => onChange(value.map((row) => [...row, '']))}
                >
                    <PlusIcon />
                    {t('fields.table.add_column')}
                </Button>
            </div>
        </div>
    );
}
