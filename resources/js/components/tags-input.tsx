import { XIcon } from 'lucide-react';
import { type KeyboardEvent, useState } from 'react';

import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { useTranslation } from '@/lib/i18n';

interface Props {
    /** The form field the tags are sent as. */
    name: string;
    label: string;
    defaultValue: string[];
    /** Tags used elsewhere, offered while typing. */
    suggestions: string[];
    error?: string;
}

/** A list of tags, typed one at a time and sent with the surrounding form. */
export function TagsInput({ name, label, defaultValue, suggestions, error }: Props) {
    const { t, message } = useTranslation();
    const [tags, setTags] = useState(defaultValue);
    const [draft, setDraft] = useState('');
    const listId = `${name}-suggestions`;
    const pending = draft.replaceAll(',', '').trim();

    function add(text: string) {
        const tag = text.replaceAll(',', '').trim();

        if (tag && !tags.some((other) => other.toLowerCase() === tag.toLowerCase())) {
            setTags([...tags, tag]);
        }

        setDraft('');
    }

    function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
        if (event.key === 'Enter' || event.key === ',') {
            // Enter adds the tag instead of saving the form.
            if (draft.trim() || event.key === ',') {
                event.preventDefault();
                add(draft);
            }
        } else if (event.key === 'Backspace' && draft === '') {
            setTags(tags.slice(0, -1));
        }
    }

    return (
        <div className="flex flex-col gap-2">
            <Label htmlFor={name}>{label}</Label>
            {tags.length > 0 && (
                <ul className="flex flex-wrap gap-2">
                    {tags.map((tag) => (
                        <li key={tag}>
                            <Badge variant="secondary" className="h-7 gap-1 pr-1 pl-3">
                                {tag}
                                <button
                                    type="button"
                                    aria-label={t('assets.tags.remove', { tag })}
                                    className="rounded-full p-0.5 outline-none hover:bg-foreground/10 focus-visible:ring-3 focus-visible:ring-ring/50"
                                    onClick={() => setTags(tags.filter((other) => other !== tag))}
                                >
                                    <XIcon className="size-3" />
                                </button>
                            </Badge>
                            <input type="hidden" name={`${name}[]`} value={tag} />
                        </li>
                    ))}
                </ul>
            )}
            {/* A tag that's typed but not yet added is saved along with the rest. */}
            {pending && <input type="hidden" name={`${name}[]`} value={pending} />}
            <Input
                id={name}
                list={listId}
                value={draft}
                aria-invalid={error !== undefined}
                placeholder={t('assets.tags.placeholder')}
                onChange={(event) => setDraft(event.target.value)}
                onKeyDown={onKeyDown}
                onBlur={() => add(draft)}
            />
            <datalist id={listId}>
                {suggestions
                    .filter((tag) => !tags.includes(tag))
                    .map((tag) => (
                        <option key={tag} value={tag} />
                    ))}
            </datalist>
            {error && (
                <p role="alert" className="text-sm text-destructive">
                    {message(error)}
                </p>
            )}
        </div>
    );
}
