import { Link, useForm, usePage } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { FormField } from '@/components/form-field';
import { ShortcutHint } from '@/components/shortcut-hint';
import { Button } from '@/components/ui/button';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { assetsUrl } from '@/lib/assets';
import { toHandle } from '@/lib/field-types';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps, Texts } from '@/types';

interface Props {
    /** The container being changed. Without one, the form creates a container. */
    container?: { handle: string; title: Texts; disk: string; path: string; private: boolean; assets: number };
    /** The names of the disks a container can keep its files on. */
    disks: string[];
}

/** The settings of an asset container: its name, and where its files are kept. */
export function AssetContainerForm({ container, disks }: Props) {
    const { t, message } = useTranslation();
    const { locales } = usePage<SharedProps>().props;
    // The handle follows the English name until it's typed by hand.
    const [handleEdited, setHandleEdited] = useState(false);
    const form = useForm<{ handle: string; title: Texts; disk: string; path: string; private: boolean }>({
        handle: container?.handle ?? '',
        title: container?.title ?? { en: '', de: '' },
        disk: container?.disk ?? disks[0] ?? '',
        path: container?.path ?? '',
        private: container?.private ?? false,
    });
    const errors = form.errors as Record<string, string | undefined>;
    // The files stay where they are, so a container that holds some can't move elsewhere.
    const settled = (container?.assets ?? 0) > 0;

    function submit(event: FormEvent) {
        event.preventDefault();

        if (container) {
            form.put(`/admin/asset-containers/${container.handle}`, { preserveScroll: true });
        } else {
            form.post('/admin/asset-containers');
        }
    }

    return (
        <form onSubmit={submit} data-save className="flex flex-col gap-5">
            {locales.map((language) => (
                <FormField
                    key={language}
                    label={`${t('collections.name')} (${t(`locales.${language}`)})`}
                    name={`title-${language}`}
                    required={language === 'en'}
                    autoFocus={language === 'en' && !container}
                    value={form.data.title[language] ?? ''}
                    onChange={(event) =>
                        form.setData({
                            ...form.data,
                            title: { ...form.data.title, [language]: event.target.value },
                            handle:
                                language === 'en' && !container && !handleEdited
                                    ? toHandle(event.target.value)
                                    : form.data.handle,
                        })
                    }
                    error={errors[`title.${language}`]}
                />
            ))}

            {!container && (
                <div className="flex flex-col gap-2">
                    <FormField
                        label={t('collections.handle')}
                        name="handle"
                        className="font-mono"
                        required
                        value={form.data.handle}
                        onChange={(event) => {
                            setHandleEdited(true);
                            form.setData('handle', event.target.value);
                        }}
                        error={errors.handle}
                    />
                    <p className="text-sm text-muted-foreground">{t('assets.containers.handle.description')}</p>
                </div>
            )}

            <div className="flex flex-col gap-2">
                <div className="flex items-center gap-3">
                    <Switch
                        id="private"
                        disabled={container !== undefined}
                        checked={form.data.private}
                        onCheckedChange={(chosen) => form.setData('private', chosen)}
                    />
                    <Label htmlFor="private">{t('assets.containers.private')}</Label>
                </div>
                <p className="text-sm text-muted-foreground">{t('assets.containers.private.description')}</p>
            </div>

            <div className={form.data.private ? 'hidden' : 'flex flex-col gap-2'}>
                <Label htmlFor="disk">{t('assets.containers.disk')}</Label>
                <NativeSelect
                    id="disk"
                    className="w-full"
                    disabled={settled}
                    aria-invalid={errors.disk !== undefined}
                    value={form.data.disk}
                    onChange={(event) => form.setData('disk', event.target.value)}
                >
                    {disks.map((disk) => (
                        <NativeSelectOption key={disk} value={disk}>
                            {disk}
                        </NativeSelectOption>
                    ))}
                </NativeSelect>
                {errors.disk && (
                    <p role="alert" className="text-sm text-destructive">
                        {message(errors.disk)}
                    </p>
                )}
                <p className="text-sm text-muted-foreground">{t('assets.containers.disk.description')}</p>
            </div>

            <div className="flex flex-col gap-2">
                <FormField
                    label={t('assets.containers.path')}
                    name="path"
                    className="font-mono"
                    required
                    disabled={settled}
                    value={form.data.path}
                    onChange={(event) => form.setData('path', event.target.value)}
                    error={errors.path}
                />
                <p className="text-sm text-muted-foreground">
                    {t(settled ? 'assets.containers.settled' : 'assets.containers.path.description')}
                </p>
            </div>

            <div className="flex gap-3">
                <Button type="submit" disabled={form.processing}>
                    {t(container ? 'common.save' : 'assets.containers.create.submit')}
                    <ShortcutHint shortcut="s" />
                </Button>
                <Button
                    variant="outline"
                    nativeButton={false}
                    render={<Link href={container ? assetsUrl(container.handle) : '/admin/assets'} />}
                >
                    {t(container ? 'assets.back' : 'common.cancel')}
                </Button>
            </div>
        </form>
    );
}
