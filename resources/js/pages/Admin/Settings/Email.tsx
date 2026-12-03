import { useForm } from '@inertiajs/react';
import { SendIcon } from 'lucide-react';
import type { FormEvent } from 'react';

import { FormField } from '@/components/form-field';
import { SettingsPage } from '@/components/settings-page';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslation } from '@/lib/i18n';

interface Variable {
    /** The variable's name in the `.env` file. */
    name: string;
    /** Nothing for a variable that isn't set. A secret that's set arrives empty. */
    value: string | null;
    secret: boolean;
}

interface Props {
    variables: Variable[];
    /** Whether the mailer delivers email rather than writing it to the log. */
    sends: boolean;
    /** The signed-in person's address, as a first guess for where the test goes. */
    to: string;
}

export default function Email({ variables, sends, to }: Props) {
    const { t } = useTranslation();
    const form = useForm({ to });

    function submit(event: FormEvent) {
        event.preventDefault();
        form.post('/admin/settings/email/tests', { preserveScroll: true });
    }

    return (
        <SettingsPage title={t('settings.email.title')}>
            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.email.title')}</CardTitle>
                    <CardDescription>{t('settings.email.description')}</CardDescription>
                </CardHeader>
                <CardContent className="flex flex-col gap-4">
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead>{t('settings.email.variable')}</TableHead>
                                <TableHead>{t('settings.email.value')}</TableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {variables.map((variable) => (
                                <TableRow key={variable.name}>
                                    <TableCell className="font-mono">{variable.name}</TableCell>
                                    <TableCell>
                                        {variable.value === null ? (
                                            <span className="text-muted-foreground">{t('settings.email.not_set')}</span>
                                        ) : variable.secret ? (
                                            <span className="text-muted-foreground">{t('settings.email.set')}</span>
                                        ) : (
                                            <span className="font-mono break-all">{variable.value}</span>
                                        )}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                    {!sends && (
                        <p className="rounded-lg border bg-muted px-3 py-2.5 text-sm">{t('settings.email.log')}</p>
                    )}
                </CardContent>
            </Card>

            <Card className="w-full max-w-2xl">
                <CardHeader>
                    <CardTitle>{t('settings.email.test.title')}</CardTitle>
                    <CardDescription>{t('settings.email.test.description')}</CardDescription>
                </CardHeader>
                <CardContent>
                    <form onSubmit={submit} noValidate className="flex flex-col gap-4">
                        <div className="max-w-sm">
                            <FormField
                                label={t('settings.email.test.to')}
                                name="to"
                                type="email"
                                autoComplete="email"
                                required
                                value={form.data.to}
                                onChange={(event) => form.setData('to', event.target.value)}
                                error={form.errors.to}
                            />
                        </div>
                        <div>
                            <Button type="submit" disabled={form.processing}>
                                <SendIcon />
                                {t('settings.email.test.submit')}
                            </Button>
                        </div>
                    </form>
                </CardContent>
            </Card>
        </SettingsPage>
    );
}
