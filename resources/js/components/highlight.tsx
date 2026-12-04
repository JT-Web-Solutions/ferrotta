import { Fragment } from 'react';

interface Props {
    text: string;
    /** The words that were searched for, in lowercase. */
    words: string[];
}

/** A text with every place marked that holds one of the words a search asked for. */
export function Highlight({ text, words }: Props) {
    const sought = words.filter((word) => word.length > 0);

    if (sought.length === 0) {
        return text;
    }

    const lowered = text.toLowerCase();
    const parts: { text: string; found: boolean }[] = [];
    let at = 0;

    while (at < text.length) {
        // The earliest place a word starts at, and the longest word that starts there.
        const next = sought
            .map((word) => ({ start: lowered.indexOf(word, at), length: word.length }))
            .filter((match) => match.start >= 0)
            .sort((a, b) => a.start - b.start || b.length - a.length)[0];

        if (!next) {
            break;
        }

        if (next.start > at) {
            parts.push({ text: text.slice(at, next.start), found: false });
        }

        parts.push({ text: text.slice(next.start, next.start + next.length), found: true });
        at = next.start + next.length;
    }

    if (at < text.length) {
        parts.push({ text: text.slice(at), found: false });
    }

    return parts.map((part, index) =>
        part.found ? (
            <mark key={index} className="rounded-xs bg-yellow-200 text-inherit dark:bg-yellow-500/40">
                {part.text}
            </mark>
        ) : (
            <Fragment key={index}>{part.text}</Fragment>
        ),
    );
}
