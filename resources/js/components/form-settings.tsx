import { FormField } from '@/components/form-field';
import type { Errors } from '@/components/blueprint-fields';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { NativeSelect, NativeSelectOption } from '@/components/ui/native-select';
import { Switch } from '@/components/ui/switch';
import { Textarea } from '@/components/ui/textarea';
import { useTranslation } from '@/lib/i18n';
import type { FormSettings as Settings, Locale } from '@/types';

interface Props {
    settings: Settings;
    /** The form's saved email fields, one of which can hold the address a confirmation goes to. */
    emailFields: { handle: string; label: string }[];
    locales: Locale[];
    /** Whether a CAPTCHA service is set up in `.env`. Without one the switch protects nothing. */
    captchaReady: boolean;
    errors: Errors;
    onChange: (settings: Settings) => void;
}

/** What a form says around its questions and what happens with the answers. */
export function FormSettings({ settings, emailFields, locales, captchaReady, errors, onChange }: Props) {
    const { t, message } = useTranslation();
    const change = (changed: Partial<Settings>) => onChange({ ...settings, ...changed });
    const confirm = (changed: Partial<Settings['confirmation']>) =>
        change({ confirmation: { ...settings.confirmation, ...changed } });
    const language = (name: Locale) => t(`locales.${name}`);

    return (
        <>
            <Card>
                <CardHeader>
                    <CardTitle>{t('forms.after')}</CardTitle>
                    <CardDescription>{t('forms.after.description')}</CardDescription>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-2">
                    {locales.map((name) => (
                        <FormField
                            key={name}
                            label={`${t('forms.submit_text')} (${language(name)})`}
                            name={`submit-${name}`}
                            placeholder={t('forms.submit_text.placeholder')}
                            value={settings.submit[name]}
                            onChange={(event) => change({ submit: { ...settings.submit, [name]: event.target.value } })}
                        />
                    ))}
                    {locales.map((name) => (
                        <div key={name} className="flex flex-col gap-2">
                            <Label htmlFor={`success-${name}`}>{`${t('forms.success')} (${language(name)})`}</Label>
                            <Textarea
                                id={`success-${name}`}
                                rows={3}
                                placeholder={t('forms.success.placeholder')}
                                value={settings.success[name]}
                                onChange={(event) =>
                                    change({ success: { ...settings.success, [name]: event.target.value } })
                                }
                            />
                        </div>
                    ))}
                    <div className="flex flex-col gap-2 sm:col-span-2">
                        <FormField
                            label={t('forms.redirect')}
                            name="redirect"
                            className="font-mono"
                            placeholder="/thanks"
                            value={settings.redirect ?? ''}
                            onChange={(event) => change({ redirect: event.target.value })}
                            error={errors.redirect}
                        />
                        <p className="text-sm text-muted-foreground">{t('forms.redirect.description')}</p>
                    </div>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t('forms.answers')}</CardTitle>
                    <CardDescription>{t('forms.answers.description')}</CardDescription>
                </CardHeader>
                <CardContent className="grid gap-5 sm:grid-cols-2">
                    <div className="flex flex-col gap-2 sm:col-span-2">
                        <div className="flex h-10 items-center gap-3">
                            <Switch
                                id="store"
                                checked={settings.store}
                                onCheckedChange={(store) => change({ store })}
                                aria-describedby="store-description"
                            />
                            <Label htmlFor="store">{t('forms.store')}</Label>
                        </div>
                        <p id="store-description" className="text-sm text-muted-foreground">
                            {t('forms.store.description')}
                        </p>
                        {errors.store && <p className="text-sm text-destructive">{message(errors.store)}</p>}
                    </div>

                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('forms.notify')}
                            name="notify"
                            placeholder="office@example.com"
                            value={settings.notify}
                            onChange={(event) => change({ notify: event.target.value })}
                            error={errors.notify}
                        />
                        <p className="text-sm text-muted-foreground">{t('forms.notify.description')}</p>
                    </div>

                    <div className="flex flex-col gap-2">
                        <FormField
                            label={t('forms.webhook')}
                            name="webhook"
                            className="font-mono"
                            placeholder="https://"
                            value={settings.webhook ?? ''}
                            onChange={(event) => change({ webhook: event.target.value })}
                            error={errors.webhook}
                        />
                        <p className="text-sm text-muted-foreground">{t('forms.webhook.description')}</p>
                    </div>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t('forms.confirmation')}</CardTitle>
                    <CardDescription>{t('forms.confirmation.description')}</CardDescription>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-2">
                    <div className="flex flex-col gap-2 sm:col-span-2">
                        <Label htmlFor="confirmation-field">{t('forms.confirmation.field')}</Label>
                        <NativeSelect
                            id="confirmation-field"
                            value={settings.confirmation.field ?? ''}
                            aria-invalid={errors['confirmation.field'] !== undefined}
                            onChange={(event) => confirm({ field: event.target.value || null })}
                        >
                            <NativeSelectOption value="">{t('forms.confirmation.none')}</NativeSelectOption>
                            {emailFields.map((field) => (
                                <NativeSelectOption key={field.handle} value={field.handle}>
                                    {field.label}
                                </NativeSelectOption>
                            ))}
                        </NativeSelect>
                        {errors['confirmation.field'] ? (
                            <p className="text-sm text-destructive">{message(errors['confirmation.field'])}</p>
                        ) : (
                            <p className="text-sm text-muted-foreground">{t('forms.confirmation.field.description')}</p>
                        )}
                    </div>

                    {settings.confirmation.field && (
                        <>
                            {locales.map((name) => (
                                <FormField
                                    key={name}
                                    label={`${t('forms.confirmation.subject')} (${language(name)})`}
                                    name={`confirmation-subject-${name}`}
                                    value={settings.confirmation.subject[name]}
                                    onChange={(event) =>
                                        confirm({
                                            subject: { ...settings.confirmation.subject, [name]: event.target.value },
                                        })
                                    }
                                />
                            ))}
                            {locales.map((name) => (
                                <div key={name} className="flex flex-col gap-2">
                                    <Label htmlFor={`confirmation-text-${name}`}>
                                        {`${t('forms.confirmation.text')} (${language(name)})`}
                                    </Label>
                                    <Textarea
                                        id={`confirmation-text-${name}`}
                                        rows={6}
                                        value={settings.confirmation.text[name]}
                                        onChange={(event) =>
                                            confirm({
                                                text: { ...settings.confirmation.text, [name]: event.target.value },
                                            })
                                        }
                                    />
                                </div>
                            ))}
                            <p className="text-sm text-muted-foreground sm:col-span-2">
                                {t('forms.confirmation.text.description')}
                            </p>
                        </>
                    )}
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t('forms.protection')}</CardTitle>
                    <CardDescription>{t('forms.protection.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-2">
                    <div className="flex h-10 items-center gap-3">
                        <Switch
                            id="captcha"
                            checked={settings.captcha}
                            onCheckedChange={(captcha) => change({ captcha })}
                            aria-describedby="captcha-description"
                        />
                        <Label htmlFor="captcha">{t('forms.captcha')}</Label>
                    </div>
                    <p id="captcha-description" className="text-sm text-muted-foreground">
                        {t(captchaReady ? 'forms.captcha.description' : 'forms.captcha.not_ready')}
                    </p>
                </CardContent>
            </Card>

            <Card>
                <CardHeader>
                    <CardTitle>{t('forms.limits')}</CardTitle>
                    <CardDescription>{t('forms.limits.description')}</CardDescription>
                </CardHeader>
                <CardContent className="grid gap-4 sm:grid-cols-2">
                    <FormField
                        label={t('forms.max_submissions')}
                        name="max_submissions"
                        type="number"
                        min={1}
                        value={settings.max_submissions ?? ''}
                        onChange={(event) => {
                            const max = Number.parseInt(event.target.value, 10);

                            change({ max_submissions: Number.isNaN(max) ? null : max });
                        }}
                        error={errors.max_submissions}
                    />
                    <FormField
                        label={t('forms.closes_on')}
                        name="closes_on"
                        type="date"
                        value={settings.closes_on ?? ''}
                        onChange={(event) => change({ closes_on: event.target.value || null })}
                        error={errors.closes_on}
                    />
                </CardContent>
            </Card>
        </>
    );
}
