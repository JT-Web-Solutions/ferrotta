/** A point of a picture, in percent from its left and top edge. */
export interface Focus {
    x: number;
    y: number;
}

/** A part of a picture, in the picture's own pixels. */
export interface Crop {
    x: number;
    y: number;
    width: number;
    height: number;
}

export interface Size {
    width: number;
    height: number;
}

/** The smallest side a crop may have, in pixels. */
export const MIN_SIDE = 8;

const between = (value: number, low: number, high: number) => Math.min(high, Math.max(low, value));

/** Rounds a crop to whole pixels and keeps it inside the picture. */
export function fitted(crop: Crop, size: Size): Crop {
    const width = between(Math.round(crop.width), 1, size.width);
    const height = between(Math.round(crop.height), 1, size.height);

    return {
        x: between(Math.round(crop.x), 0, size.width - width),
        y: between(Math.round(crop.y), 0, size.height - height),
        width,
        height,
    };
}

/** Whether a crop is the whole picture, which is the same as none. */
export function isWhole(crop: Crop, size: Size) {
    return crop.x === 0 && crop.y === 0 && crop.width === size.width && crop.height === size.height;
}

/**
 * The crop spanned between a fixed corner and the pointer. With a ratio of width to height, the
 * crop keeps that shape and stays as large as the picture's edges allow.
 */
export function spanned(anchor: Focus, pointer: Focus, size: Size, ratio: number | null): Crop {
    const right = pointer.x >= anchor.x;
    const down = pointer.y >= anchor.y;
    const roomX = right ? size.width - anchor.x : anchor.x;
    const roomY = down ? size.height - anchor.y : anchor.y;
    let width = between(Math.abs(pointer.x - anchor.x), MIN_SIDE, Math.max(MIN_SIDE, roomX));
    let height = between(Math.abs(pointer.y - anchor.y), MIN_SIDE, Math.max(MIN_SIDE, roomY));

    if (ratio) {
        height = width / ratio;

        if (height > roomY) {
            height = roomY;
            width = height * ratio;
        }
    }

    return { x: right ? anchor.x : anchor.x - width, y: down ? anchor.y : anchor.y - height, width, height };
}

/** The largest crop of a shape that fits the picture, centered where the given crop is. */
export function reshaped(crop: Crop, size: Size, ratio: number): Crop {
    let width = crop.width;
    let height = width / ratio;

    if (height > size.height) {
        height = size.height;
        width = height * ratio;
    }

    return fitted(
        { x: crop.x + crop.width / 2 - width / 2, y: crop.y + crop.height / 2 - height / 2, width, height },
        size,
    );
}

/**
 * The part of an area that stays when it's cut to another shape: as large as possible, and as
 * close around the focal point as the area's edges allow. The site crops pictures the same way.
 */
export function around(focus: Focus, area: Crop, ratio: number): Crop {
    let width = area.width;
    let height = area.height;

    if (area.width / area.height > ratio) {
        width = area.height * ratio;
    } else {
        height = area.width / ratio;
    }

    const start = (percent: number, full: number, part: number) =>
        between((full * percent) / 100 - part / 2, 0, full - part);

    return {
        x: area.x + start(focus.x, area.width, width),
        y: area.y + start(focus.y, area.height, height),
        width,
        height,
    };
}

/** A focal point given for the whole picture, as percent of an area inside it. */
export function focusWithin(focus: Focus, area: Crop, size: Size): Focus {
    const within = (percent: number, full: number, start: number, part: number) =>
        between((((full * percent) / 100 - start) / part) * 100, 0, 100);

    return {
        x: within(focus.x, size.width, area.x, area.width),
        y: within(focus.y, size.height, area.y, area.height),
    };
}
