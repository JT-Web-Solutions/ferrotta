# Installation

Diese Seite führt dich von einer Kopie der ferrotta-Dateien zu einem laufenden Admin, in dem du dich anmelden kannst. Dazu führst du eine Handvoll Befehle in einem Terminal aus, und zwar in dem Ordner, der ferrotta enthält.

## Was du brauchst

- **Rust** 1.99 oder neuer
- **Node.js** 22.18 oder neuer

Einen Datenbankserver brauchst du nicht. ferrotta hält alle Daten in einer einzigen Datei, `storage/app/database.sqlite`, die es für dich anlegt.

Um ferrotta ohne Rust und Node.js zu betreiben, nimm statt dieser Seite sein [Docker-Image oder einen fertigen Download](packages.md).

## ferrotta einrichten

1. Installiere die Pakete, aus denen die Oberfläche des Admins gebaut wird:

    ```sh
    npm install
    ```

2. Lege deine Einstellungsdatei an. ferrotta liest seine Einstellungen aus einer Datei namens `.env`, und `.env.example` ist eine fertige Vorlage dafür:

    ```sh
    cp .env.example .env
    ```

3. Richte die Installation ein:

    ```sh
    cargo run -- ferrotta:install
    ```

    Der erste Aufruf von `cargo run` kompiliert ferrotta, was ein paar Minuten dauert. Spätere Aufrufe starten schnell.

    Der Befehl erzeugt den Anwendungsschlüssel, der Anmeldesitzungen und Cookies schützt und in deiner `.env`-Datei gespeichert wird. Er legt die Datenbank an und fragt dann nach deinem ersten Benutzer.

## Den ersten Benutzer anlegen

ferrotta hat keine Registrierungsseite, niemand kann sich also selbst registrieren. `ferrotta:install` legt den ersten Benutzer an, einen Administrator, und stellt vier Fragen:

| Frage | Was du eingibst |
| --- | --- |
| Name | Den Namen, der im Admin angezeigt wird, zum Beispiel `Ada Lovelace` |
| Email address | Die Adresse, mit der sich der Benutzer anmeldet |
| Password | Das Passwort des Benutzers. Beim Tippen erscheint nichts auf dem Bildschirm |
| Language of the admin and the website | `English` oder `Deutsch`; siehe [Die Sprache wählen](#die-sprache-wählen) |

Sobald er `ferrotta is installed.` ausgibt, kann sich der Benutzer anmelden. Wie du später weitere Personen hinzufügst, steht unter [Benutzer](users.md).

Eine Installation, die noch keinen Benutzer hat, fragt auch im Browser danach: Statt der Anmeldeseite zeigt `/admin` **Ersten Benutzer anlegen**, mit Feldern für den Namen, die E-Mail-Adresse, das Passwort und die Sprache. Wer sie als Erster ausfüllt, wird Administrator; lass eine neue Installation also nicht ohne Benutzer erreichbar.

Du kannst `ferrotta:install` jederzeit erneut ausführen. Der Befehl bringt die Datenbank auf den neuesten Stand und lässt alles andere, wie es ist: Eine Installation, die Benutzer hat, bekommt keinen neuen, und einer, die Einträge hat, wird die Beispiel-Website nicht angeboten. Einen weiteren Administrator legst du im Terminal mit `cargo run -- user:create` an.

## Die Sprache wählen

Zusammen mit dem ersten Benutzer wählst du die Sprache der Installation: Englisch oder Deutsch. Im Browser ist das das Feld **Sprache** unter **Ersten Benutzer anlegen**; `ferrotta:install` fragt nach dem Passwort danach. Ohne Wahl ist es Englisch.

Die Sprache entscheidet zweierlei:

- **Den Admin.** Alle sehen den Admin in dieser Sprache, bis sie [ihre eigene wählen](admin.md#die-sprache-ändern). Die Sprache des Browsers spielt keine Rolle.
- **Die Website.** Sie wird die Sprache deiner [Website](websites.md), und die Beispiel-Website unten ist in ihr geschrieben.

Die Sprache des Admins selbst lässt sich später nicht im Admin ändern; stattdessen wählt jede Person ihre eigene. Um sie für alle zu ändern, setze `language` in `content/settings.yaml` auf `en` oder `de`. Die Sprache der Website änderst du unter **Einstellungen** › **Websites**.

## Mit einer Beispiel-Website starten

Eine frische Installation kann mit einer kleinen Beispiel-Website starten statt mit einer leeren. Sie hat fünf Seiten in der Sammlung **Seiten**, **Startseite**, **Über uns**, **Kontakt**, **Impressum** und **Datenschutz**, und zwei [Menüs](navigation.md): das **Hauptmenü** oben auf jeder Seite und die **Fußzeile** an ihrem Ende. Die Seiten bestehen aus [Inhaltsblöcken](collections.md#blocktypen) und zeigen so, wie eine Seite aufgebaut ist. **Kontakt** zeigt das [Formular](forms.md) **Kontakt**, das jede Installation mitbringt. Alles lässt sich im Admin ändern oder löschen.

- Lass im Browser unter **Ersten Benutzer anlegen** die Option **Mit einer kleinen Beispiel-Website starten** eingeschaltet.
- `ferrotta:install` fragt `Start with a small example website?`, nachdem der Benutzer angelegt ist. Antworte mit `yes`.

Die Seiten sind in der [Sprache geschrieben, die du gewählt hast](#die-sprache-wählen).

Die Beispiel-Website wird nur angelegt, solange die Installation noch gar keine Einträge hat und noch die Sammlung **Seiten**, mit der sie ausgeliefert wurde. Ein Menü namens `main` oder `footer`, das von einer früheren Datenbank übrig ist und deshalb nur zu Einträgen führt, die es nicht mehr gibt, wird ersetzt; eines, das zu einer Adresse oder zur Liste einer Sammlung führt, bleibt, wie es ist. Später lässt sie sich nicht mehr in eine Installation laden.

## ferrotta starten

1. Baue die Oberfläche des Admins:

    ```sh
    npm run build
    ```

2. Starte den Server:

    ```sh
    cargo run
    ```

3. Öffne <http://localhost:8000/admin> in deinem Browser und [melde dich](signing-in.md) mit dem Benutzer an, den du angelegt hast.

Der Server läuft, bis du ihn mit <kbd>Strg</kbd> + <kbd>C</kbd> beendest.

## Nächste Schritte

- **E-Mail.** Eine frische Installation versendet keine E-Mails, die Links für „Passwort vergessen“ erreichen also noch niemanden. Siehe [E-Mail](email.md).
- **Live gehen.** `cargo run` ist für deinen eigenen Rechner gedacht. Wie du ferrotta auf einem Server betreibst, steht unter [ferrotta auf einem Server betreiben](deployment.md).
- **HTTPS.** Wenn du ferrotta hinter einen Webserver stellst, der HTTPS übernimmt, zum Beispiel nginx, dann betreibe diesen Webserver auf demselben Rechner. ferrotta erkennt die sichere Verbindung dann von selbst.

## Etwas ist schiefgegangen?

**Die Anmeldeseite lädt nicht.** Prüfe, ob das Terminal, in dem `cargo run` läuft, noch offen ist und keinen Fehler zeigt, und ob die Adresse auf `/admin` endet.

**Die Seite lädt ohne jede Gestaltung oder zeigt einen „Vite manifest“-Fehler.** Die Oberfläche wurde noch nicht gebaut. Führe `npm run build` aus und lade die Seite neu.

**`user:create` meldet „A user with the email address … already exists.“** Jede E-Mail-Adresse kann nur zu einem Benutzer gehören. Führe den Befehl noch einmal mit einer anderen Adresse aus.

**Du siehst einen Fehler wegen einer fehlenden Tabelle.** Die Datenbank wurde noch nicht angelegt oder ist veraltet. Führe `cargo run -- ferrotta:install` aus.
