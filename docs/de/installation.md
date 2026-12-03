# Installation

Diese Seite führt dich von einer Kopie der CRUST-Dateien zu einem laufenden Admin, in dem du dich anmelden kannst. Dazu führst du eine Handvoll Befehle in einem Terminal aus, und zwar in dem Ordner, der CRUST enthält.

## Was du brauchst

- **Rust** 1.99 oder neuer
- **Node.js** 22.18 oder neuer

Einen Datenbankserver brauchst du nicht. CRUST hält alle Daten in einer einzigen Datei, `storage/app/database.sqlite`, die es für dich anlegt.

## CRUST einrichten

1. Installiere die Pakete, aus denen die Oberfläche des Admins gebaut wird:

    ```sh
    npm install
    ```

2. Lege deine Einstellungsdatei an. CRUST liest seine Einstellungen aus einer Datei namens `.env`, und `.env.example` ist eine fertige Vorlage dafür:

    ```sh
    cp .env.example .env
    ```

3. Erzeuge den Anwendungsschlüssel. Mit diesem Schlüssel schützt CRUST Anmeldesitzungen und Cookies; er wird in deiner `.env`-Datei gespeichert:

    ```sh
    cargo run -- key:generate
    ```

    Das erste `cargo run` kompiliert CRUST, was ein paar Minuten dauert. Spätere Aufrufe starten schnell.

4. Lege die Datenbank an:

    ```sh
    cargo run -- migrate
    ```

## Den ersten Benutzer anlegen

CRUST hat keine Registrierungsseite, niemand kann sich also selbst registrieren. Den ersten Benutzer legst du im Terminal an:

```sh
cargo run -- user:create
```

Der Befehl stellt drei Fragen:

| Frage | Was du eingibst |
| --- | --- |
| What is the user's name? | Den Namen, der im Admin angezeigt wird, zum Beispiel `Ada Lovelace` |
| What is their email address? | Die Adresse, mit der sich der Benutzer anmeldet |
| Choose a password | Das Passwort des Benutzers. Beim Tippen erscheint nichts auf dem Bildschirm |

Sobald er ``User `Ada Lovelace` created.`` ausgibt, kann sich der Benutzer anmelden. Wie du später weitere Personen hinzufügst, steht unter [Benutzer](users.md).

## CRUST starten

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
- **HTTPS.** Wenn du CRUST hinter einen Webserver stellst, der HTTPS übernimmt, zum Beispiel nginx, dann betreibe diesen Webserver auf demselben Rechner. CRUST erkennt die sichere Verbindung dann von selbst.

## Etwas ist schiefgegangen?

**Die Anmeldeseite lädt nicht.** Prüfe, ob das Terminal, in dem `cargo run` läuft, noch offen ist und keinen Fehler zeigt, und ob die Adresse auf `/admin` endet.

**Die Seite lädt ohne jede Gestaltung oder zeigt einen „Vite manifest“-Fehler.** Die Oberfläche wurde noch nicht gebaut. Führe `npm run build` aus und lade die Seite neu.

**`user:create` meldet „A user with the email address … already exists.“** Jede E-Mail-Adresse kann nur zu einem Benutzer gehören. Führe den Befehl noch einmal mit einer anderen Adresse aus.

**Du siehst einen Fehler wegen einer fehlenden Tabelle.** Die Datenbank wurde noch nicht angelegt. Führe `cargo run -- migrate` aus.
