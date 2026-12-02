import { CropIcon, CrosshairIcon } from 'lucide-react';
import { type KeyboardEvent, type PointerEvent, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { around, type Crop, fitted, type Focus, focusWithin, isWhole, reshaped, type Size, spanned } from '@/lib/crop';
import { useTranslation } from '@/lib/i18n';
import { cn } from 'cn';

interface Props {
    url: string;
    /** The picture's size in pixels, if the server knows it. */
    size: Size | null;
    /** Whether the picture can be cropped. An SVG, for one, can't. */
    croppable: boolean;
    focus: Focus;
    /** The part of the picture that's shown. Nothing while that's all of it. */
    crop: Crop | null;
    onFocusChange: (focus: Focus) => void;
    onCropChange: (crop: Crop | null) => void;
}

const SHAPES: [string, number][] = [
    ['16:9', 16 / 9],
    ['3:2', 3 / 2],
    ['4:3', 4 / 3],
    ['1:1', 1],
    ['3:4', 3 / 4],
    ['9:16', 9 / 16],
];

const CORNERS = [
    ['nw', 'left-0.5 top-0.5 cursor-nwse-resize'],
    ['ne', 'right-0.5 top-0.5 cursor-nesw-resize'],
    ['sw', 'left-0.5 bottom-0.5 cursor-nesw-resize'],
    ['se', 'right-0.5 bottom-0.5 cursor-nwse-resize'],
] as const;

type Drag =
    | { kind: 'move'; from: Focus; crop: Crop }
    /** The corner across from the one being dragged stays where it is. */
    | { kind: 'span'; anchor: Focus };

const percent = (value: number) => Math.min(100, Math.max(0, Math.round(value)));

/** Shows a picture and lets its crop and its focal point be set. */
export function PictureEditor({ url, size, croppable, focus, crop, onFocusChange, onCropChange }: Props) {
    const { t } = useTranslation();
    const stage = useRef<HTMLDivElement>(null);
    const drag = useRef<Drag | null>(null);
    const [mode, setMode] = useState<'focus' | 'crop'>('focus');
    const [shape, setShape] = useState('');
    /** The size the browser reports once the picture has loaded, for pictures the server didn't measure. */
    const [loaded, setLoaded] = useState<Size | null>(null);

    const full = size ?? loaded;
    const ratio = SHAPES.find(([name]) => name === shape)?.[1] ?? null;
    const whole: Crop | null = full ? { x: 0, y: 0, ...full } : null;
    const area = crop ?? whole;

    /** Where the pointer is, in the picture's own pixels. */
    function pointAt(event: PointerEvent): Focus | null {
        const box = stage.current?.getBoundingClientRect();

        if (!box || !full || box.width === 0 || box.height === 0) {
            return null;
        }

        return {
            x: Math.min(full.width, Math.max(0, ((event.clientX - box.left) / box.width) * full.width)),
            y: Math.min(full.height, Math.max(0, ((event.clientY - box.top) / box.height) * full.height)),
        };
    }

    function setCrop(next: Crop) {
        if (full) {
            const whole = fitted(next, full);

            onCropChange(isWhole(whole, full) ? null : whole);
        }
    }

    function setFocusAt(point: Focus) {
        if (!full || !area) {
            return;
        }

        // The focal point stays inside what's shown of the picture.
        onFocusChange({
            x: percent((Math.min(area.x + area.width, Math.max(area.x, point.x)) / full.width) * 100),
            y: percent((Math.min(area.y + area.height, Math.max(area.y, point.y)) / full.height) * 100),
        });
    }

    function press(event: PointerEvent<HTMLDivElement>) {
        const point = pointAt(event);

        if (!point || !area) {
            return;
        }

        if (mode === 'focus') {
            setFocusAt(point);

            return;
        }

        const handle = (event.target as HTMLElement).dataset.handle;

        // While the frame is the whole picture there's nothing to move, so a press draws a new frame.
        if (handle === 'move' && crop) {
            drag.current = { kind: 'move', from: point, crop: area };
        } else if (handle && handle !== 'move') {
            drag.current = {
                kind: 'span',
                anchor: {
                    x: handle.includes('w') ? area.x + area.width : area.x,
                    y: handle.includes('n') ? area.y + area.height : area.y,
                },
            };
        } else {
            // Pressing outside the crop starts a new one there.
            drag.current = { kind: 'span', anchor: point };
        }

        event.currentTarget.setPointerCapture(event.pointerId);
        event.preventDefault();
    }

    function move(event: PointerEvent<HTMLDivElement>) {
        const point = pointAt(event);
        const current = drag.current;

        if (!point || !current || !full) {
            return;
        }

        if (current.kind === 'move') {
            setCrop({
                ...current.crop,
                x: current.crop.x + point.x - current.from.x,
                y: current.crop.y + point.y - current.from.y,
            });
        } else {
            setCrop(spanned(current.anchor, point, full, ratio));
        }
    }

    function nudge(event: KeyboardEvent) {
        const steps: Record<string, [number, number]> = {
            ArrowLeft: [-1, 0],
            ArrowRight: [1, 0],
            ArrowUp: [0, -1],
            ArrowDown: [0, 1],
        };
        const step = steps[event.key];

        if (step && mode === 'focus' && full) {
            event.preventDefault();

            const by = event.shiftKey ? 10 : 1;

            setFocusAt({
                x: ((focus.x + step[0] * by) / 100) * full.width,
                y: ((focus.y + step[1] * by) / 100) * full.height,
            });
        }
    }

    function chooseShape(name: string) {
        const chosen = SHAPES.find(([other]) => other === name)?.[1];

        setShape(name);

        if (chosen && area && full) {
            setCrop(reshaped(area, full, chosen));
        }
    }

    const sides = [
        ['x', 'assets.crop.left'],
        ['y', 'assets.crop.top'],
        ['width', 'assets.crop.width'],
        ['height', 'assets.crop.height'],
    ] as const;

    return (
        <div className="flex flex-col gap-4">
            {croppable && (
                <div className="flex flex-wrap gap-2" role="group" aria-label={t('assets.editor.mode')}>
                    <Button
                        type="button"
                        variant={mode === 'focus' ? 'secondary' : 'ghost'}
                        aria-pressed={mode === 'focus'}
                        onClick={() => setMode('focus')}
                    >
                        <CrosshairIcon />
                        {t('assets.focus')}
                    </Button>
                    <Button
                        type="button"
                        variant={mode === 'crop' ? 'secondary' : 'ghost'}
                        aria-pressed={mode === 'crop'}
                        onClick={() => setMode('crop')}
                    >
                        <CropIcon />
                        {t('assets.crop')}
                    </Button>
                </div>
            )}

            <div className="flex justify-center rounded-lg border bg-muted p-2">
                <div
                    ref={stage}
                    role="application"
                    tabIndex={0}
                    aria-label={
                        mode === 'focus' ? t('assets.focus.set', { x: focus.x, y: focus.y }) : t('assets.crop.set')
                    }
                    className={cn(
                        'relative touch-none overflow-hidden rounded-md outline-none select-none focus-visible:ring-3 focus-visible:ring-ring/50',
                        'cursor-crosshair',
                    )}
                    onPointerDown={press}
                    onPointerMove={move}
                    onPointerUp={() => (drag.current = null)}
                    onPointerCancel={() => (drag.current = null)}
                    onKeyDown={nudge}
                >
                    <img
                        src={url}
                        alt=""
                        draggable={false}
                        className="block max-h-[28rem] max-w-full"
                        onLoad={(event) =>
                            setLoaded({
                                width: event.currentTarget.naturalWidth,
                                height: event.currentTarget.naturalHeight,
                            })
                        }
                    />

                    {full && area && (crop || mode === 'crop') && (
                        <div
                            data-handle={mode === 'crop' ? 'move' : undefined}
                            className={cn(
                                'absolute shadow-[0_0_0_9999px_rgb(0_0_0/0.55)] outline-1 outline-white',
                                mode !== 'crop' && 'pointer-events-none',
                                mode === 'crop' && crop && 'cursor-move',
                            )}
                            style={{
                                left: `${(area.x / full.width) * 100}%`,
                                top: `${(area.y / full.height) * 100}%`,
                                width: `${(area.width / full.width) * 100}%`,
                                height: `${(area.height / full.height) * 100}%`,
                            }}
                        >
                            {mode === 'crop' &&
                                CORNERS.map(([corner, place]) => (
                                    <span
                                        key={corner}
                                        data-handle={corner}
                                        className={cn(
                                            // The handles sit inside the frame, so they stay in reach at the picture's edges.
                                            'absolute size-4 rounded-full border-2 border-white bg-primary shadow',
                                            place,
                                        )}
                                    />
                                ))}
                        </div>
                    )}

                    {mode === 'focus' && (
                        <span
                            aria-hidden="true"
                            className="pointer-events-none absolute size-6 -translate-x-1/2 -translate-y-1/2 rounded-full border-2 border-white bg-primary/60 shadow-[0_0_0_1px_rgb(0_0_0/0.5)]"
                            style={{ left: `${focus.x}%`, top: `${focus.y}%` }}
                        />
                    )}
                </div>
            </div>

            {mode === 'crop' && full && area && (
                <div className="flex flex-wrap items-end gap-3">
                    <div className="flex flex-col gap-2">
                        <Label htmlFor="crop-shape">{t('assets.crop.shape')}</Label>
                        <NativeSelect
                            id="crop-shape"
                            value={shape}
                            onChange={(event) => chooseShape(event.target.value)}
                        >
                            <NativeSelectOption value="">{t('assets.crop.shape.free')}</NativeSelectOption>
                            {SHAPES.map(([name]) => (
                                <NativeSelectOption key={name} value={name}>
                                    {name}
                                </NativeSelectOption>
                            ))}
                        </NativeSelect>
                    </div>
                    {sides.map(([side, label]) => (
                        <div key={side} className="flex w-24 flex-col gap-2">
                            <Label htmlFor={`crop-${side}`}>{t(label)}</Label>
                            <Input
                                id={`crop-${side}`}
                                type="number"
                                min={side === 'x' || side === 'y' ? 0 : 1}
                                max={side === 'x' || side === 'width' ? full.width : full.height}
                                value={Math.round(area[side])}
                                onChange={(event) => {
                                    const value = Number(event.target.value);

                                    if (Number.isFinite(value)) {
                                        setCrop({ ...area, [side]: value });
                                    }
                                }}
                            />
                        </div>
                    ))}
                    <Button type="button" variant="outline" disabled={!crop} onClick={() => onCropChange(null)}>
                        {t('assets.crop.reset')}
                    </Button>
                </div>
            )}

            <div className="flex flex-wrap items-end gap-4">
                {full &&
                    area &&
                    (
                        [
                            [16 / 9, 'w-40'],
                            [1, 'w-24'],
                            [3 / 4, 'w-20'],
                        ] as const
                    ).map(([preview, width]) => {
                        const part = around(focusWithin(focus, area, full), area, preview);

                        return (
                            <span
                                key={preview}
                                className={cn('relative block overflow-hidden rounded-md border bg-muted', width)}
                                style={{ aspectRatio: preview }}
                            >
                                <img
                                    src={url}
                                    alt=""
                                    className="absolute max-w-none"
                                    style={{
                                        width: `${(full.width / part.width) * 100}%`,
                                        left: `${(-part.x / part.width) * 100}%`,
                                        top: `${(-part.y / part.height) * 100}%`,
                                    }}
                                />
                            </span>
                        );
                    })}
                <div className="flex min-w-48 flex-1 flex-col items-start gap-2">
                    <p className="text-sm text-muted-foreground">
                        {t(mode === 'crop' ? 'assets.crop.description' : 'assets.focus.description')}
                    </p>
                    {mode === 'focus' && (
                        <Button
                            type="button"
                            variant="outline"
                            disabled={focus.x === 50 && focus.y === 50}
                            onClick={() => onFocusChange({ x: 50, y: 50 })}
                        >
                            {t('assets.focus.reset')}
                        </Button>
                    )}
                </div>
            </div>
        </div>
    );
}
