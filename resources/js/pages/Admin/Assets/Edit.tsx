import { Form, Head, Link, router } from '@inertiajs/react';
import {
    CheckIcon,
    CopyIcon,
    ExternalLinkIcon,
    LoaderCircleIcon,
    LockIcon,
    RefreshCwIcon,
    SparklesIcon,
    Trash2Icon,
} from 'lucide-react';
import { useRef, useState } from 'react';

import { AssetThumbnail } from '@/components/asset-thumbnail';
import { PictureEditor } from '@/components/picture-editor';
import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { TagsInput } from '@/components/tags-input';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
    AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import AdminLayout from '@/layouts/admin-layout';
import { assetsUrl, fileSize, suggestAlt } from '@/lib/assets';
import type { Crop, Focus } from '@/lib/crop';
import { useCan } from '@/lib/auth';
import { useTranslation } from '@/lib/i18n';
import type { Asset, AssetContainer } from '@/types';

interface Usage {
    id: number;
    title: string;
    collection: string;
    collection_title: string;
}

interface Props {
    asset: Asset;
    /** The entries that show the asset. */
    entries: Usage[];
    /** The paths of every folder in the asset's container. */
    folders: string[];
    containers: AssetContainer[];
    /** Every tag used in the asset's container. */
    tags: string[];
    /** Whether an AI service is set up that can suggest a description of this picture. */
    suggestions: boolean;
    /** A link to a private file that works for anyone, and the days it does. */
    shared: { url: string; days: number } | null;
}

export default function Edit({ asset, entries, folders, containers, tags, suggestions, shared }: Props) {
    const { t, locale, message } = useTranslation();
    const viewOnly = !useCan()('assets.edit');
    const replacement = useRef<HTMLInputElement>(null);
    const [replacing, setReplacing] = useState(false);
    const [replaceProblem, setReplaceProblem] = useState<string>();
    const [copied, setCopied] = useState(false);
    const [focus, setFocus] = useState<Focus>({ x: asset.focus_x, y: asset.focus_y });
    const [crop, setCrop] = useState<Crop | null>(
        asset.crop && { x: asset.crop[0], y: asset.crop[1], width: asset.crop[2], height: asset.crop[3] },
    );
    const [alt, setAlt] = useState(asset.alt ?? '');
    const [suggesting, setSuggesting] = useState(false);
    const [suggestionProblem, setSuggestionProblem] = useState<string>();
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const container = containers.find((other) => other.handle === asset.container);
    const back = assetsUrl(asset.container, asset.folder);

    async function suggest() {
        setSuggesting(true);
        setSuggestionProblem(undefined);

        const answer = await suggestAlt(asset.id);

        if ('alt' in answer) {
            setAlt(answer.alt);
        } else {
            setSuggestionProblem(answer.problem);
        }

        setSuggesting(false);
    }

    /** Puts another file of the same type in this one's place. */
    function replace(file: File) {
        setReplaceProblem(undefined);
        setReplacing(true);

        router.post(
            `/admin/assets/${asset.id}/file`,
            { file },
            {
                forceFormData: true,
                preserveScroll: true,
                onError: (errors) => setReplaceProblem(errors.file ?? 'assets.upload.failed'),
                onFinish: () => setReplacing(false),
            },
        );
    }

    async function copy() {
        const address = shared?.url ?? asset.url;

        if (!address) {
            return;
        }

        await navigator.clipboard.writeText(address);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    return (
        <AdminLayout title={t('nav.assets')} viewOnly={viewOnly}>
            <Head title={asset.name} />

            <div className="flex flex-wrap items-center justify-between gap-4">
                <h2 className="flex min-w-0 items-center gap-3 text-2xl font-semibold tracking-tight">
                    <span className="truncate">{asset.name}</span>
                    {asset.private && (
                        <Badge variant="outline">
                            <LockIcon />
                            {t('assets.private')}
                        </Badge>
                    )}
                </h2>
                {asset.url && (
                    <Button
                        variant="outline"
                        nativeButton={false}
                        render={<a href={asset.url} target="_blank" rel="noreferrer" />}
                    >
                        <ExternalLinkIcon />
                        {t('assets.open')}
                    </Button>
                )}
            </div>

            {!asset.url && (
                <p role="alert" className="text-sm text-destructive">
                    {t('assets.container_missing', { container: asset.container })}
                </p>
            )}

            <div className="grid items-start gap-6 lg:grid-cols-[minmax(0,2fr)_minmax(0,1fr)]">
                <div className="flex flex-col gap-6">
                    {asset.video && asset.url ? (
                        // An uploaded video comes without captions.
                        // oxlint-disable-next-line jsx-a11y/media-has-caption
                        <video src={asset.url} controls className="max-h-[28rem] w-full rounded-lg border bg-black" />
                    ) : asset.image && asset.url ? (
                        <PictureEditor
                            url={asset.url}
                            size={
                                asset.width !== null && asset.height !== null
                                    ? { width: asset.width, height: asset.height }
                                    : null
                            }
                            croppable={asset.croppable}
                            focus={focus}
                            crop={crop}
                            onFocusChange={setFocus}
                            onCropChange={setCrop}
                        />
                    ) : (
                        <AssetThumbnail asset={asset} className="max-h-[28rem] min-h-48 rounded-lg border" />
                    )}

                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.usage')}</CardTitle>
                            <CardDescription>
                                {t(entries.length > 0 ? 'assets.usage.description' : 'assets.usage.empty')}
                            </CardDescription>
                        </CardHeader>
                        {entries.length > 0 && (
                            <CardContent>
                                <ul className="flex flex-col divide-y">
                                    {entries.map((entry) => (
                                        <li key={entry.id} className="flex items-center gap-3 py-2">
                                            <Link
                                                href={`/admin/collections/${entry.collection}/entries/${entry.id}/edit`}
                                                className="min-w-0 truncate font-medium underline-offset-4 hover:underline"
                                            >
                                                {entry.title}
                                            </Link>
                                            <span className="ml-auto text-sm text-muted-foreground">
                                                {entry.collection_title}
                                            </span>
                                        </li>
                                    ))}
                                </ul>
                            </CardContent>
                        )}
                    </Card>
                </div>

                <div className="flex flex-col gap-6">
                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.details')}</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <Form
                                action={`/admin/assets/${asset.id}`}
                                method="put"
                                data-save
                                options={{ preserveScroll: true }}
                                className="flex flex-col gap-4"
                            >
                                {({ errors, processing }) => (
                                    <>
                                        <div className="flex flex-col gap-2">
                                            <FormField
                                                label={t('assets.name')}
                                                name="name"
                                                defaultValue={asset.name}
                                                required
                                                error={errors.name}
                                            />
                                            <p className="text-sm text-muted-foreground">
                                                {t('assets.name.description')}
                                            </p>
                                        </div>
                                        {asset.image && (
                                            <>
                                                <input type="hidden" name="focus_x" value={focus.x} />
                                                <input type="hidden" name="focus_y" value={focus.y} />
                                                {asset.croppable && (
                                                    <input
                                                        type="hidden"
                                                        name="crop"
                                                        value={(crop
                                                            ? [crop.x, crop.y, crop.width, crop.height]
                                                            : [0, 0, asset.width, asset.height]
                                                        ).join(',')}
                                                    />
                                                )}
                                            </>
                                        )}
                                        {asset.image && (
                                            <div className="flex flex-col gap-2">
                                                <FormField
                                                    label={t('assets.alt')}
                                                    name="alt"
                                                    value={alt}
                                                    onChange={(event) => setAlt(event.target.value)}
                                                    maxLength={255}
                                                    error={errors.alt ?? suggestionProblem}
                                                />
                                                <p className="text-sm text-muted-foreground">
                                                    {t('assets.alt.description')}
                                                </p>
                                                {suggestions && (
                                                    <div className="flex flex-wrap items-center gap-3">
                                                        <Button
                                                            type="button"
                                                            variant="outline"
                                                            disabled={suggesting}
                                                            onClick={suggest}
                                                        >
                                                            {suggesting ? (
                                                                <LoaderCircleIcon className="animate-spin" />
                                                            ) : (
                                                                <SparklesIcon />
                                                            )}
                                                            {t(
                                                                suggesting
                                                                    ? 'assets.alt.suggesting'
                                                                    : 'assets.alt.suggest',
                                                            )}
                                                        </Button>
                                                        <p className="text-sm text-muted-foreground">
                                                            {t('assets.alt.suggest.description')}
                                                        </p>
                                                    </div>
                                                )}
                                            </div>
                                        )}
                                        <div className="flex flex-col gap-2">
                                            <Label htmlFor="folder">{t('assets.folder')}</Label>
                                            <NativeSelect
                                                id="folder"
                                                name="folder"
                                                className="w-full"
                                                defaultValue={asset.folder}
                                                aria-invalid={errors.folder !== undefined}
                                            >
                                                <NativeSelectOption value="">
                                                    {t('assets.folder.root', {
                                                        container: container?.title ?? asset.container,
                                                    })}
                                                </NativeSelectOption>
                                                {folders.map((folder) => (
                                                    <NativeSelectOption key={folder} value={folder}>
                                                        {folder}
                                                    </NativeSelectOption>
                                                ))}
                                            </NativeSelect>
                                            <p className="text-sm text-muted-foreground">
                                                {t('assets.folder.description')}
                                            </p>
                                        </div>
                                        <TagsInput
                                            name="tags"
                                            label={t('assets.tags')}
                                            defaultValue={asset.tags}
                                            suggestions={tags}
                                            error={errors.tags}
                                        />
                                        <div className="flex flex-wrap items-center gap-3">
                                            <Button type="submit" disabled={processing}>
                                                {t('common.save')}
                                                <ShortcutHint shortcut="s" />
                                            </Button>
                                            <Button
                                                variant="outline"
                                                nativeButton={false}
                                                render={<Link href={back} />}
                                            >
                                                {t('assets.back')}
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        </CardContent>
                    </Card>

                    <Card>
                        <CardHeader>
                            <CardTitle>{t('assets.file')}</CardTitle>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4">
                            <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2 text-sm">
                                <dt className="text-muted-foreground">{t('assets.type')}</dt>
                                <dd className="font-mono">{asset.mime}</dd>
                                <dt className="text-muted-foreground">{t('assets.size')}</dt>
                                <dd>{fileSize(asset.size, locale)}</dd>
                                {asset.width !== null && asset.height !== null && (
                                    <>
                                        <dt className="text-muted-foreground">{t('assets.dimensions')}</dt>
                                        <dd>
                                            {asset.width} × {asset.height} px
                                        </dd>
                                    </>
                                )}
                                {asset.image && (
                                    <>
                                        <dt className="text-muted-foreground">{t('assets.focus')}</dt>
                                        <dd>
                                            {focus.x} % · {focus.y} %
                                        </dd>
                                    </>
                                )}
                                {crop && (
                                    <>
                                        <dt className="text-muted-foreground">{t('assets.crop')}</dt>
                                        <dd>
                                            {crop.width} × {crop.height} px
                                        </dd>
                                    </>
                                )}
                                <dt className="text-muted-foreground">{t('assets.uploaded_at')}</dt>
                                <dd>{dates.format(new Date(asset.created_at))}</dd>
                                <dt className="text-muted-foreground">{t('assets.container')}</dt>
                                <dd>{container?.title ?? asset.container}</dd>
                                {asset.url && !asset.private && (
                                    <>
                                        <dt className="text-muted-foreground">{t('assets.url')}</dt>
                                        <dd className="truncate font-mono" title={asset.url}>
                                            {asset.url}
                                        </dd>
                                    </>
                                )}
                            </dl>
                            {shared && (
                                <p className="text-sm text-muted-foreground">
                                    {t('assets.shared.description', { days: shared.days })}
                                </p>
                            )}
                            {replaceProblem && (
                                <p role="alert" className="text-sm text-destructive">
                                    {message(replaceProblem)}
                                </p>
                            )}
                            <input
                                ref={replacement}
                                type="file"
                                accept={asset.mime}
                                className="hidden"
                                onChange={(event) => {
                                    const file = event.target.files?.[0];

                                    if (file) {
                                        replace(file);
                                    }

                                    event.target.value = '';
                                }}
                            />
                            <div className="flex flex-wrap items-center gap-3">
                                {(shared || asset.url) && (
                                    <Button type="button" variant="outline" onClick={() => void copy()}>
                                        {copied ? <CheckIcon /> : <CopyIcon />}
                                        {t(
                                            copied
                                                ? 'assets.url.copied'
                                                : shared
                                                  ? 'assets.shared.copy'
                                                  : 'assets.url.copy',
                                        )}
                                    </Button>
                                )}
                                {asset.url && (
                                    <Button
                                        type="button"
                                        variant="outline"
                                        disabled={replacing}
                                        title={t('assets.replace.description')}
                                        onClick={() => replacement.current?.click()}
                                    >
                                        <RefreshCwIcon />
                                        {t(replacing ? 'assets.replacing' : 'assets.replace')}
                                    </Button>
                                )}
                                <AlertDialog>
                                    <AlertDialogTrigger render={<Button type="button" variant="ghost" />}>
                                        <Trash2Icon />
                                        {t('assets.delete')}
                                    </AlertDialogTrigger>
                                    <AlertDialogContent>
                                        <AlertDialogHeader>
                                            <AlertDialogTitle>{t('assets.delete.title')}</AlertDialogTitle>
                                            <AlertDialogDescription>
                                                {t(
                                                    entries.length > 0
                                                        ? 'assets.delete.used'
                                                        : 'assets.delete.description',
                                                    { name: asset.name, count: entries.length },
                                                )}
                                            </AlertDialogDescription>
                                        </AlertDialogHeader>
                                        <AlertDialogFooter>
                                            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
                                            <AlertDialogAction
                                                variant="destructive"
                                                onClick={() => router.delete(`/admin/assets/${asset.id}`)}
                                            >
                                                {t('assets.delete')}
                                            </AlertDialogAction>
                                        </AlertDialogFooter>
                                    </AlertDialogContent>
                                </AlertDialog>
                            </div>
                        </CardContent>
                    </Card>
                </div>
            </div>
        </AdminLayout>
    );
}
