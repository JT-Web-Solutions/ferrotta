# E-Mail

Diese Seite richtet sich an die Person, die die Website betreibt. Sie erklärt, wie du ferrotta E-Mails versenden lässt. Das ist nötig für die [Links zum Zurücksetzen des Passworts](passwords.md#ein-vergessenes-passwort-zurücksetzen).

Eine frische Installation versendet keine E-Mails. Stattdessen schreibt ferrotta jede E-Mail samt ihrem Link zum Zurücksetzen in die Log-Ausgabe des Servers. Zum Ausprobieren auf dem eigenen Rechner reicht das, für echte Benutzer nicht.

Für den echten E-Mail-Versand sind drei Schritte nötig: den Versandweg wählen, den Absender festlegen und den Queue-Worker laufen lassen.

## Den Versandweg wählen

ferrotta kann auf drei Wegen versenden. Welchen du nutzt, legst du mit `MAIL_MAILER` in deiner `.env`-Datei fest. Starte ferrotta nach einer Änderung neu.

| Weg | Wähle ihn, wenn | `MAIL_MAILER` |
| --- | --- | --- |
| [SMTP](#smtp) | Du hast ein Postfach bei deinem Hosting- oder E-Mail-Anbieter. Fast jeder Anbieter unterstützt SMTP. | `smtp` |
| [Mailgun](#mailgun) | Du hast ein Mailgun-Konto. | `mailgun` |
| [Resend](#resend) | Du hast ein Resend-Konto. | `resend` |

### SMTP

Dein E-Mail-Anbieter nennt diese Werte in seinen Hilfeseiten, meist unter „SMTP-Einstellungen“ oder „E-Mail-Programm einrichten“:

```ini
MAIL_MAILER=smtp
MAIL_HOST=smtp.example.com
MAIL_PORT=587
MAIL_USERNAME=hello@example.com
MAIL_PASSWORD=your-mailbox-password
```

| Einstellung | Was du einträgst |
| --- | --- |
| `MAIL_HOST` | Den SMTP-Server des Anbieters |
| `MAIL_PORT` | Den Port, den der Anbieter nennt. `587`, wenn du ihn weglässt |
| `MAIL_USERNAME` | Den Benutzernamen des Postfachs, oft die vollständige E-Mail-Adresse. Leer lassen bei einem Server, der keine Anmeldung verlangt |
| `MAIL_PASSWORD` | Das Passwort des Postfachs. Manche Anbieter verlangen hier ein eigenes „App-Passwort“ |
| `MAIL_ENCRYPTION` | Leer lassen, solange der Versand funktioniert. Siehe unten |

ferrotta verschlüsselt die Verbindung immer, es sei denn, du schaltest das ausdrücklich ab. Das Verfahren richtet sich nach dem Port: Port `465` ist von Anfang an verschlüsselt, jeder andere Port beginnt unverschlüsselt und wechselt per STARTTLS zur Verschlüsselung. Nutzt dein Anbieter eine ungewöhnliche Kombination, setze `MAIL_ENCRYPTION` selbst:

| Wert | Bedeutung |
| --- | --- |
| leer oder `tls` | Verschlüsselt, das Verfahren richtet sich wie oben beschrieben nach dem Port |
| `ssl` | Von Anfang an verschlüsselt, auf jedem Port |
| `starttls` | Beginnt unverschlüsselt und wechselt dann zur Verschlüsselung, auf jedem Port. Schlägt fehl, wenn der Server das nicht kann |
| `none` | Keine Verschlüsselung. Nur für ein Testwerkzeug auf dem eigenen Rechner; dein Passwort und deine E-Mails werden lesbar übertragen |

### Mailgun

Füge in Mailgun eine Versanddomain hinzu, verifiziere sie und erstelle dann einen API-Schlüssel.

```ini
MAIL_MAILER=mailgun
MAILGUN_DOMAIN=mg.example.com
MAILGUN_SECRET=your-api-key
MAILGUN_ENDPOINT=api.mailgun.net
```

| Einstellung | Was du einträgst |
| --- | --- |
| `MAILGUN_DOMAIN` | Die Versanddomain, die du in Mailgun verifiziert hast |
| `MAILGUN_SECRET` | Deinen Mailgun-API-Schlüssel |
| `MAILGUN_ENDPOINT` | `api.mailgun.net` für eine Domain in der US-Region, `api.eu.mailgun.net` für eine in der EU-Region |

Eine Domain in der EU-Region funktioniert nur mit dem EU-Endpunkt. Mit dem falschen lehnt Mailgun jede E-Mail ab.

### Resend

Verifiziere in Resend eine Versanddomain und erstelle dann einen API-Schlüssel.

```ini
MAIL_MAILER=resend
RESEND_API_KEY=your-api-key
```

## Den Absender festlegen

Jede E-Mail, die ferrotta versendet, kommt von einer einzigen Adresse:

```ini
MAIL_FROM_ADDRESS=hello@example.com
```

Nimm eine Adresse, von der dein Anbieter dich senden lässt: bei SMTP in der Regel die Adresse des Postfachs selbst, bei Mailgun oder Resend jede Adresse der Domain, die du verifiziert hast. E-Mails von anderen Adressen lehnen die Anbieter ab oder sortieren sie als Spam ein.

Der Name des Absenders ist der Name deiner Website aus `APP_NAME`.

## Den Queue-Worker laufen lassen

ferrotta übergibt E-Mails an einen Worker im Hintergrund, damit Seiten nicht auf den E-Mail-Anbieter warten müssen. Starte ihn neben dem Server und lass ihn laufen:

```sh
cargo run -- queue:work
```

Ohne ihn warten die E-Mails in der Queue und werden versendet, sobald der Worker startet.

## Prüfen, ob es funktioniert

Wähle im Admin **Einstellungen**, dann **E-Mail**, und nutze **Test-E-Mail senden**; siehe [Einstellungen](settings.md#eine-test-e-mail-senden). Die Seite zeigt auch, welche Werte ferrotta aus `.env` gelesen hat.

Oder schick dir aus dem Terminal eine Test-E-Mail:

```sh
cargo run -- mail:test you@example.com
```

Der Befehl versendet sofort, ohne den Queue-Worker, und wartet auf die Antwort deines Anbieters. Er gibt ``Test email sent to `you@example.com` through the `smtp` mailer.`` aus, wenn der Anbieter die E-Mail angenommen hat, andernfalls die Fehlermeldung des Anbieters. Mit `--locale de` erhältst du die deutsche Fassung.

Meldet der Befehl Erfolg, aber die E-Mails zum Zurücksetzen von der Anmeldeseite kommen nicht an, dann läuft der [Queue-Worker](#den-queue-worker-laufen-lassen) nicht.

## Wenn keine E-Mail ankommt

**Führe zuerst `mail:test` aus.** Der Befehl zeigt die Antwort des Anbieters direkt. Bei E-Mails, die der Admin versendet, erscheint ein fehlgeschlagener Versand mit dem Grund in der Ausgabe des Queue-Workers. Der Worker versucht eine fehlgeschlagene E-Mail von selbst erneut, sodass sie dich nach dem Korrigieren einer Einstellung noch erreichen kann.

| Was du siehst | Was du prüfst |
| --- | --- |
| Nichts passiert, und der Worker zeigt nichts an | Der Queue-Worker läuft nicht, oder `MAIL_MAILER` steht noch auf `log`. ferrotta liest die `.env`-Datei nur beim Start, starte also nach einer Änderung sowohl den Server als auch den Worker neu. |
| „the SMTP mailer needs a server“ | `MAIL_HOST` ist leer. |
| „the Mailgun mailer needs a domain and an API key“ | `MAILGUN_DOMAIN` oder `MAILGUN_SECRET` ist leer. |
| „`MAIL_ENCRYPTION` must be `tls`, `ssl`, `starttls`, or `none`“ | `MAIL_ENCRYPTION` hat einen anderen Wert. Leere die Einstellung oder nimm einen der vier Werte. |
| Ein SMTP-Fehler, der „authentication“ oder „credentials“ erwähnt | Benutzername oder Passwort ist falsch, oder der Anbieter verlangt ein App-Passwort. |
| Ein SMTP-Fehler zur Verbindung oder zu TLS | Host und Port passen nicht zusammen, oder der Port braucht ein anderes `MAIL_ENCRYPTION`. |
| Mailgun antwortet mit „401“ oder „Forbidden“ | Der API-Schlüssel ist falsch, oder `MAILGUN_ENDPOINT` passt nicht zur Region der Domain. |
| Der Worker meldet Erfolg, aber der Posteingang ist leer | Sieh im Spam-Ordner nach und prüfe, ob `MAIL_FROM_ADDRESS` eine Adresse ist, von der dein Anbieter dich senden lässt. |

Solange der E-Mail-Versand nicht funktioniert, kannst du jederzeit [ein Passwort im Terminal setzen](passwords.md#ein-passwort-im-terminal-setzen).
