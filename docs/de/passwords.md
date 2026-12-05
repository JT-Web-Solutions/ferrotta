# Passwörter

Auf dieser Seite erfährst du, wie du dein Passwort änderst, wie du wieder hineinkommst, wenn du es vergessen hast, und wie du im Terminal ein Passwort für jemand anderen setzt.

Ein Passwort braucht mindestens 8 Zeichen.

## Dein Passwort ändern

So gehst du vor, wenn du dein aktuelles Passwort kennst und ein anderes möchtest.

1. Wähle unten in der Seitenleiste deinen Namen.
2. Wähle **Passwort ändern**.
3. Gib dein **Aktuelles Passwort** ein, dann das neue in **Neues Passwort** und **Neues Passwort bestätigen**.
4. Wähle **Passwort speichern**.

Auf dem Gerät, das du gerade benutzt, bleibst du angemeldet. Jedes andere Gerät, auf dem du angemeldet warst, wird abgemeldet und fragt nach dem neuen Passwort, auch die mit **Angemeldet bleiben**.

| Meldung | Was sie bedeutet |
| --- | --- |
| „Das aktuelle Passwort ist nicht korrekt.“ | **Aktuelles Passwort** stimmt nicht mit deinem Passwort überein. ferrotta fragt danach, damit niemand dein Passwort von einem Gerät aus ändern kann, das du ungesperrt zurückgelassen hast. |
| „Mindestens 8 Zeichen verwenden.“ | Das neue Passwort ist zu kurz. |
| „Die beiden Passwörter stimmen nicht überein.“ | **Neues Passwort** und **Neues Passwort bestätigen** unterscheiden sich. Gib beide noch einmal ein. |

## Ein vergessenes Passwort zurücksetzen

So gehst du vor, wenn du dich nicht anmelden kannst. ferrotta schickt dir per E-Mail einen Link, über den du ein neues Passwort wählst.

1. Wähle auf der Anmeldeseite **Passwort vergessen?**
2. Gib deine E-Mail-Adresse ein und wähle **Link senden**.
3. Öffne die E-Mail mit dem Betreff „Passwort zurücksetzen“ und wähle **Passwort zurücksetzen**.
4. Gib das neue Passwort zweimal ein und wähle **Passwort speichern**.
5. Melde dich mit dem neuen Passwort an.

Die E-Mail ist in der Sprache verfasst, die die Anmeldeseite zeigte, als du den Link angefordert hast.

Ein paar Dinge solltest du wissen:

- **Der Link funktioniert einmal und 60 Minuten lang.** Danach zeigt ferrotta „Dieser Link ist ungültig oder abgelaufen.“ Wähle **Neuen Link anfordern**, um von vorn zu beginnen.
- **Ein neuerer Link ersetzt einen älteren.** Wenn du zweimal einen anforderst, funktioniert nur der Link in der neuesten E-Mail.
- **Du kannst einmal pro Minute einen Link anfordern.** Forderst du früher erneut einen an, wird nichts versendet.
- **Die Antwort ist immer dieselbe.** ferrotta zeigt „Falls zu dieser E-Mail-Adresse ein Konto existiert, wurde ein Link zum Zurücksetzen gesendet.“, ob die Adresse zu einem Benutzer gehört oder nicht. So lässt sich über das Formular nicht herausfinden, wer ein Konto hat. Kommt keine E-Mail an, prüfe die Adresse auf Tippfehler und sieh in deinem Spam-Ordner nach.
- **Das Zurücksetzen meldet dich überall ab.** Jedes Gerät, auf dem du angemeldet warst, fragt nach dem neuen Passwort.

### Es kommt gar keine E-Mail an

E-Mails zum Zurücksetzen erreichen einen Posteingang erst, wenn die Person, die deine Website betreibt, [den E-Mail-Versand eingerichtet](email.md) hat. Ist das noch nicht geschehen oder hast du keinen Zugriff mehr auf das Postfach, bitte sie, [ein Passwort im Terminal zu setzen](#ein-passwort-im-terminal-setzen).

## Ein Passwort im Terminal setzen

Wer Terminalzugriff auf den Server hat, kann für jeden Benutzer ein neues Passwort setzen, ohne das alte zu kennen und ohne E-Mail. Führe im Ordner von ferrotta aus:

```sh
cargo run -- user:password
```

| Frage | Was du eingibst |
| --- | --- |
| What is the user's email address? | Die Adresse, mit der sich der Benutzer anmeldet |
| Choose a new password | Das neue Passwort. Beim Tippen erscheint nichts auf dem Bildschirm |

Sobald der Befehl ``Password for `ada@example.com` changed.`` ausgibt, kann sich der Benutzer mit dem neuen Passwort anmelden und ist auf allen Geräten abgemeldet. Gibt es keinen Benutzer mit dieser Adresse, meldet der Befehl das und ändert nichts.

Gib das neue Passwort über einen Kanal weiter, dem du vertraust, und bitte den Benutzer, [es nach dem Anmelden zu ändern](#dein-passwort-ändern).
