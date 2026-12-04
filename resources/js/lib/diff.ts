/** A stretch of a text that two versions share, or that only one of them has. */
export interface Part {
    text: string;
    changed: boolean;
}

/** Beyond this many words on either side, texts are shown whole instead of being compared word by word. */
const LIMIT = 4000;

/**
 * Compares two texts word by word, and gives back both with what the other one lacks marked.
 *
 * The words both share are found as their longest common run, which is what people see as
 * "the same text with a few changes".
 */
export function compare(before: string, after: string): { before: Part[]; after: Part[] } {
    const left = before.split(/(\s+)/).filter(Boolean);
    const right = after.split(/(\s+)/).filter(Boolean);

    if (left.length > LIMIT || right.length > LIMIT) {
        return { before: [{ text: before, changed: true }], after: [{ text: after, changed: true }] };
    }

    // shared[i][j] is how many words the texts share from word i of one and word j of the other on.
    const shared: number[][] = Array.from({ length: left.length + 1 }, () => Array<number>(right.length + 1).fill(0));

    for (let i = left.length - 1; i >= 0; i -= 1) {
        for (let j = right.length - 1; j >= 0; j -= 1) {
            shared[i][j] =
                left[i] === right[j] ? shared[i + 1][j + 1] + 1 : Math.max(shared[i + 1][j], shared[i][j + 1]);
        }
    }

    const parts = { before: [] as Part[], after: [] as Part[] };
    const add = (side: Part[], text: string, changed: boolean) => {
        const last = side.at(-1);

        if (last && last.changed === changed) {
            last.text += text;
        } else {
            side.push({ text, changed });
        }
    };

    let i = 0;
    let j = 0;

    while (i < left.length || j < right.length) {
        if (i < left.length && j < right.length && left[i] === right[j]) {
            add(parts.before, left[i], false);
            add(parts.after, right[j], false);
            i += 1;
            j += 1;
        } else if (j >= right.length || (i < left.length && shared[i + 1][j] >= shared[i][j + 1])) {
            add(parts.before, left[i], true);
            i += 1;
        } else {
            add(parts.after, right[j], true);
            j += 1;
        }
    }

    return parts;
}
