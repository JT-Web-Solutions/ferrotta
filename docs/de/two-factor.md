# Zwei-Faktor-Anmeldung

Mit der Zwei-Faktor-Anmeldung verlangt ferrotta beim Anmelden zwei Dinge: dein Passwort und einen sechsstelligen Code, den eine App auf deinem Handy alle 30 Sekunden neu erzeugt. Wer dein Passwort erfährt, kann sich ohne dein Handy trotzdem nicht anmelden.

Du brauchst eine Authenticator-App, zum Beispiel Google Authenticator, Microsoft Authenticator, 1Password oder eine andere App, die zeitbasierte Codes (TOTP) unterstützt. Jeder Benutzer richtet die Zwei-Faktor-Anmeldung für sein eigenes Konto ein.

## Einschalten

1. Öffne unten in der Seitenleiste das Menü mit deinem Namen und wähle **Zwei-Faktor-Anmeldung**.
2. Wähle **Einrichten**. ferrotta zeigt einen QR-Code.
3. Scanne den QR-Code mit deiner Authenticator-App. Klappt das Scannen nicht, gib den Schlüssel unter dem QR-Code von Hand in der App ein.
4. Gib unter **Code** den sechsstelligen Code ein, den die App jetzt zeigt, und wähle **Einschalten**.

Die Zwei-Faktor-Anmeldung ist erst aktiv, wenn der Code angenommen wurde. Verlässt du die Seite vorher, bleibt das Anmelden, wie es war, und beim nächsten Besuch zeigt die Seite einen QR-Code, mit dem du weitermachst.

Danach zeigt ferrotta deine [Wiederherstellungscodes](#wiederherstellungscodes). Sichere sie, bevor du weitermachst.

## Mit einem Code anmelden

1. [Melde dich](signing-in.md) wie bisher mit E-Mail-Adresse und Passwort an.
2. ferrotta fragt nach deinem Code. Öffne deine Authenticator-App und gib die sechs Ziffern ein, die sie für deine Website zeigt.

Jeder Code gilt einmal. Meldest du dich innerhalb einer halben Minute zweimal an, warte, bis die App den nächsten Code zeigt.

Nach fünf falschen Codes innerhalb einer Minute lässt ferrotta dich eine Minute bis zum nächsten Versuch warten.

## Wiederherstellungscodes

Wiederherstellungscodes sind für den Tag, an dem dein Handy verloren, kaputt oder nicht dabei ist. ferrotta gibt dir acht davon, wenn du die Zwei-Faktor-Anmeldung einschaltest. Jeder meldet dich einmal an, anstelle des Codes aus deiner App: Gib ihn in dasselbe Feld ein.

Bewahre sie dort auf, wo du sie ohne dein Handy findest, zum Beispiel in einem Passwort-Manager oder als Ausdruck an einem sicheren Ort. Die Codes, die du noch hast, siehst du unter **Zwei-Faktor-Anmeldung**, solange du angemeldet bist.

Sind nur noch wenige übrig oder könnte sie jemand gesehen haben, wähle **Neue Codes erzeugen**. Die alten Codes gelten sofort nicht mehr.

## Ausschalten

1. Öffne das Menü mit deinem Namen und wähle **Zwei-Faktor-Anmeldung**.
2. Gib unter **Zwei-Faktor-Anmeldung ausschalten** dein aktuelles Passwort ein und wähle **Zwei-Faktor-Anmeldung ausschalten**.

Danach genügt wieder dein Passwort. Um auf ein neues Handy umzuziehen, schalte die Zwei-Faktor-Anmeldung aus und richte sie mit dem neuen Handy wieder ein.

## Wenn jemand ausgesperrt ist

Ein Benutzer, der weder sein Handy noch einen Wiederherstellungscode hat, kann sich nicht anmelden. Jemand mit dem Recht **Benutzer und Rollen** hilft ihm: Öffne **Benutzer**, wähle den Benutzer und wähle auf seiner Seite **Zwei-Faktor-Anmeldung ausschalten**. Der Benutzer meldet sich dann nur mit seinem Passwort an und richtet die Zwei-Faktor-Anmeldung neu ein.

Kann sich auch sonst niemand anmelden, schalte sie in einem Terminal auf dem Server aus. Führe im Ordner von ferrotta aus:

```sh
cargo run -- user:two-factor-off
```

Gib die E-Mail-Adresse des Benutzers ein, wenn du gefragt wirst.

Ein vergessenes Passwort zurückzusetzen schaltet die Zwei-Faktor-Anmeldung nicht aus. Wer sein Passwort vergessen und sein Handy verloren hat, braucht ein [neues Passwort](passwords.md#ein-vergessenes-passwort-zurücksetzen) und diese Hilfe.

## Was noch nicht geht

- Die Zwei-Faktor-Anmeldung für alle oder für eine Rolle vorschreiben. Jeder Benutzer entscheidet selbst. Unter **Benutzer** zeigt die Seite eines Benutzers, ob er sie eingeschaltet hat.
- Codes per E-Mail oder SMS erhalten oder sich mit einem Passkey oder Sicherheitsschlüssel anmelden.
- Einem Gerät vertrauen, damit es nicht wieder nach einem Code gefragt wird. **Angemeldet bleiben** hält dich auf einem Gerät angemeldet, was bis zum Abmelden auf dasselbe hinausläuft.
