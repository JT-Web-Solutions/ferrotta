# ferrotta auf Laravel Cloud betreiben

[Laravel Cloud](https://laravel.com/cloud) baut ferrotta aus seinem Git-Repository und betreibt es ohne eigenen Server. Seine Platte ist allerdings nicht von Dauer: Jedes Deployment beginnt mit den Dateien des Repositorys und sonst nichts. Diese Seite zeigt, wo ferrotta seine Daten dort stattdessen ablegt.

## Was wo liegt

| Was | Auf einem eigenen Server | Auf Laravel Cloud |
| --- | --- | --- |
| Einträge, Benutzer und alles andere in der Datenbank | Die Datei `storage/app/database.sqlite` | Eine MySQL-Datenbank |
| Sammlungen, Menüs, Rollen, Formulare und die übrige [Struktur](collections.md) | Der Ordner `content/` | Dieselbe MySQL-Datenbank |
| Hochgeladene Dateien | Der Ordner `storage/` | Zwei Buckets |
| Templates und das Stylesheet | Der Ordner `resources/` | Das Repository |

## Die Umgebung einrichten

1. Lege in Laravel Cloud eine Anwendung aus dem Repository an, das ferrotta enthält.

2. Hänge eine **MySQL**-Datenbank an die Umgebung. Laravel Cloud teilt ferrotta mit, wie es sie erreicht; einzustellen gibt es nichts.

3. Hänge zwei **Object-Storage**-Buckets an und nenne ihre Disks genau so:

    | Name der Disk | Sichtbarkeit | Was ferrotta dort ablegt |
    | --- | --- | --- |
    | `public` | Öffentlich | Assets und das Logo |
    | `local` | Privat | Verkleinerte Bilder, Dateien [privater Container](assets.md#private-dateien) und Dateien, die Besucher mit Formularen senden |

4. Trage die **Build Commands** ein:

    ```sh
    npm ci
    npm run build
    cargo build --release
    ```

5. Trage die **Deploy Commands** ein. Sie laufen, bevor ein neues Deployment live geht:

    ```sh
    /var/www/bin/ferrotta migrate --force
    /var/www/bin/ferrotta content:import
    /var/www/bin/ferrotta pages:clear
    ```

    Der erste bringt die Datenbank auf den neuesten Stand. Der zweite bringt die Dateien aus dem Ordner `content/` des Repositorys in die Datenbank, wie unter [Die Struktur deiner Website](#die-struktur-deiner-website) beschrieben. Der dritte leert den [Seiten-Cache](settings.md#seiten-cache), damit Seiten, die vor dem Deployment gespeichert wurden, dessen Änderungen an Templates nicht verdecken.

6. Starte den Queue-Worker, der E-Mails und Webhooks versendet und geplante Einträge veröffentlicht. Von selbst läuft er nicht; siehe [Der Queue-Worker](#der-queue-worker).

7. Schalte den **Scheduler** der Umgebung ein. Er räumt einmal am Tag auf, löscht etwa Uploads abgebrochener Formulare.

8. Deploye und öffne dann `/admin` unter der Adresse, die Laravel Cloud deiner Anwendung gegeben hat.

## Der Queue-Worker

Es gibt zwei Wege, ihn zu betreiben. Ohne einen von beiden verlässt keine E-Mail ferrotta, und geplante Einträge bleiben unveröffentlicht.

**Ein Background Process** ist der einfachere:

1. Wähle auf dem Canvas der Umgebung den **App**-Cluster.
2. Wähle unter **Background processes** **New background process**.
3. Lass **Queue worker** ausgewählt und stelle einen Prozess ein.
4. Speichere und deploye die Umgebung erneut.

Laravel Cloud lässt dann den Worker von ferrotta laufen und startet ihn nach jedem Deployment neu. Wenn der App-Cluster schlafen geht, sobald niemand die Website besucht, schläft der Worker mit, und ein für die Nacht geplanter Eintrag geht live, wenn die Anwendung aufwacht. Um den Worker wach zu halten, schalte den Ruhezustand des Clusters aus oder füge einen eigenen Worker-Cluster hinzu.

**Managed Queues** starten und skalieren die Worker für dich: Schalte sie für die Umgebung ein und trage `QUEUE_CONNECTION=cloud` bei ihren Variablen ein. Einen Background Process brauchst du dann nicht.

## Den ersten Benutzer anlegen

Eine Installation ohne Benutzer zeigt statt der Anmeldeseite **Ersten Benutzer anlegen**. Gib einen Namen, eine E-Mail-Adresse und zweimal ein Passwort ein und wähle **Benutzer anlegen und anmelden**. Von da an bist du der Administrator, und die Seite ist verschwunden.

Mach das gleich nach dem ersten Deployment: Bis dahin kann diesen Benutzer anlegen, wer `/admin` als Erster öffnet.

## Die Struktur deiner Website

Auf Laravel Cloud hält ferrotta Sammlungen, Menüs, Rollen, Formulare, globale Werte und Einstellungen in der Datenbank, weil der Ordner `content/` mit jedem Deployment zurückgesetzt wird. Alles, was du im Admin änderst, bleibt erhalten.

`content:import` verbindet beides: Der Befehl bringt jede Datei aus dem Ordner `content/` des Repositorys in die Datenbank, die die Datenbank noch nicht kennt. Eine Sammlung, die du auf deinem eigenen Rechner gebaut und committet hast, kommt also mit dem nächsten Deployment an. Was schon in der Datenbank steht, wird nie überschrieben, und was du im Admin gelöscht hast, bleibt gelöscht, auch wenn das Repository die Datei noch enthält.

Soll stattdessen das Repository gelten, führe den Befehl einmal mit `--overwrite` aus. Er ersetzt, was in der Datenbank steht, durch die Dateien aus dem Ordner `content/` und holt auch Dateien zurück, die im Admin gelöscht wurden. Änderungen, die im Admin an diesen Dateien gemacht wurden, gehen verloren. Nutze ihn deshalb gezielt und nicht als Deploy-Befehl: etwa, um eine Struktur in eine Demo zu laden, die du auf deinem eigenen Rechner umgebaut hast.

Auf einem anderen Hoster, dessen Platte nicht von Dauer ist, trage `CONTENT_STORE=database` in dessen Einstellungen ein, um dasselbe zu bekommen.

## Die Demo-Website laden

Das Repository enthält den Inhalt der Website von ferrotta selbst: Seiten, Funktionen, Vergleiche, Artikel, Menüs und Bilder, auf Englisch und Deutsch. Um ihn in eine Installation auf Laravel Cloud zu laden, führe nach einem Deployment diese beiden Befehle unter **Commands** der Umgebung aus:

```sh
/var/www/bin/ferrotta content:import --overwrite
/var/www/bin/ferrotta db:seed website --force
```

Der erste bringt die Sammlungen, Websites und globalen Werte des Repositorys in die Datenbank. Der zweite legt die Einträge an und lädt die Bilder in den Bucket. Ein weiterer Lauf aktualisiert die Einträge, die er angelegt hat, und erzeugt keine Duplikate. Einträge, die du selbst angelegt hast, bleiben erhalten; einer mit der Adresse einer Demo-Seite wird aber mit dem Inhalt der Demo gefüllt.

## Was anders ist

- **Backups.** **Einstellungen** › **Backups** und die `backup:`-Befehle funktionieren nur mit der SQLite-Datei. Sichere die MySQL-Datenbank mit den Backups von Laravel Cloud.
- **Der Cache.** ferrotta hält seinen Cache in der Datenbank, die Webserver und Queue-Worker teilen. Lass `CACHE_STORE` leer oder setze es auf `database` oder `redis`, nie auf `memory`: Der Worker würde sonst einen eigenen Cache vorwärmen, den die Website nie sieht.
- **Einstellungen.** Wo immer diese Seiten dich eine Einstellung in `.env` eintragen lassen, trage sie stattdessen bei den Variablen der Umgebung in Laravel Cloud ein.
- **Templates.** Ändere sie im Repository und deploye.
- **Befehle.** Führe sie in Laravel Cloud unter **Commands** aus, als `/var/www/bin/ferrotta …`. Befehle, die Fragen stellen, etwa `ferrotta:install` und `user:create`, funktionieren dort nicht.

## Was noch nicht möglich ist

- Eine PostgreSQL-Datenbank. ferrotta ist nur mit SQLite und MySQL 8 getestet.
- Eine Installation von SQLite nach MySQL umziehen oder zurück. Beginne mit der Datenbank, die du behältst.
- Eine Änderung aus dem Admin zurück in den Ordner `content/` des Repositorys bringen.
- Das, was in der Datenbank steht, mit einer neueren Datei des Repositorys überschreiben. Ändere es stattdessen im Admin.
- Backups aus dem Admin.
