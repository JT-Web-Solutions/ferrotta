import { useState } from 'react';

import { AssetsField } from '@/components/assets-field';
import { EntriesPicker } from '@/components/entries-picker';
import { Input } from '@/components/ui/input';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { useTranslation } from '@/lib/i18n';

type Kind = 'url' | 'entry' | 'asset';

interface Props {
    id: string;
    /** The collection whose entries the link may lead to, if the field allows entries. */
    collection: string | null;
    /** An address as it is, or `entry::12` and `asset::7` for an entry and a file. */
    value: string;
    invalid?: boolean;
    describedBy?: string;
    onChange: (value: string) => void;
}

function kindOf(value: string): Kind {
    return value.startsWith('entry::') ? 'entry' : value.startsWith('asset::') ? 'asset' : 'url';
}

function idOf(value: string): number[] {
    const id = Number(value.split('::')[1]);

    return Number.isInteger(id) && id > 0 ? [id] : [];
}

/** Says where a button or a teaser leads: to an address, to an entry, or to a file from the asset library. */
export function LinkField({ id, collection, value, invalid = false, describedBy, onChange }: Props) {
    const { t } = useTranslation();
    const [kind, setKind] = useState<Kind>(() => kindOf(value));

    function choose(next: Kind) {
        setKind(next);
        // What was chosen for one kind means nothing to another.
        onChange('');
    }

    return (
        <div className="flex flex-col gap-2 sm:flex-row sm:items-start">
            <NativeSelect
                className="sm:w-40"
                aria-label={t('fields.link.kind')}
                value={kind}
                onChange={(event) => choose(event.target.value as Kind)}
            >
                <NativeSelectOption value="url">{t('fields.link.url')}</NativeSelectOption>
                {collection && <NativeSelectOption value="entry">{t('fields.link.entry')}</NativeSelectOption>}
                <NativeSelectOption value="asset">{t('fields.link.asset')}</NativeSelectOption>
            </NativeSelect>

            <div className="min-w-0 flex-1">
                {kind === 'url' && (
                    <Input
                        id={id}
                        placeholder={t('fields.link.placeholder')}
                        aria-invalid={invalid}
                        aria-describedby={describedBy}
                        value={kindOf(value) === 'url' ? value : ''}
                        onChange={(event) => onChange(event.target.value)}
                    />
                )}
                {kind === 'entry' && collection && (
                    <EntriesPicker
                        id={id}
                        collection={collection}
                        max={1}
                        value={kindOf(value) === 'entry' ? idOf(value) : []}
                        invalid={invalid}
                        onChange={(ids) => onChange(ids.length > 0 ? `entry::${ids[0]}` : '')}
                    />
                )}
                {kind === 'asset' && (
                    <AssetsField
                        id={id}
                        picturesOnly={false}
                        max={1}
                        value={kindOf(value) === 'asset' ? idOf(value) : []}
                        invalid={invalid}
                        onChange={(ids) => onChange(ids.length > 0 ? `asset::${ids[0]}` : '')}
                    />
                )}
            </div>
        </div>
    );
}
