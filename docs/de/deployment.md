# CRUST auf einem Server betreiben

Diese Seite führt dich von einer laufenden Installation auf deinem Rechner zu einer Website, die live ist: CRUST für den Betrieb bauen, auf einem Server starten, am Laufen halten, aktualisieren und sichern. Sie geht von einem Linux-Server aus, den du per SSH erreichst und auf dem du dich auskennst.

## CRUST für den Betrieb bauen

Bauen musst du CRUST nur, wenn du seine Dateien geändert hast. Andernfalls nimm das [Docker-Image oder einen fertigen Download](packages.md), der alles enthält, was unter [Was der Server braucht](#was-der-server-braucht) aufgeführt ist, und mach dort weiter.

Baue auf dem Server oder auf einem Rechner mit demselben Betriebssystem und Prozessortyp:

```sh
npm ci
npm run build
cargo build --release
```

Der Release-Build dauert länger als der Build von `cargo run` und läuft deutlich schneller. Er schreibt ein einziges Programm, `target/release/crust-cms`, das ganz CRUST enthält und alles, was die Datenbank braucht.

## Was der Server braucht

Lege diese Dinge in einen Ordner auf dem Server, zum Beispiel `/var/www/crust`:

| Was | Wozu |
| --- | --- |
| `crust-cms` aus `target/release/` | Das Programm selbst |
| `public/` | Die Oberfläche des Admins, die `npm run build` nach `public/build/` geschrieben hat |
| `resources/` | Die [Templates](site.md#das-aussehen-einer-seite-ändern) deiner Website und die Texte des Admins |
| `content/` | Deine Sammlungen, Formulare, Rollen und weitere [Struktur](collections.md) |
| `docs/` | Diese Dokumentation, die der Admin unter **Dokumentation** zeigt |
| `storage/` | Die Datenbank und hochgeladene Dateien. CRUST schreibt hierhin, der Benutzer, unter dem es läuft, braucht also Schreibrechte |
| `.env` | Die Einstellungen dieser Installation |

Rust und Node.js brauchst du nur dort, wo du baust, nicht auf dem Server, auf dem CRUST läuft.

## Einstellungen für eine Live-Website

Lege `.env` auf dem Server aus `.env.example` an und setze mindestens:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://example.com
```

- `APP_URL` ist die Adresse deiner Website. Links in E-Mails, die Sitemap und Feeds verwenden sie.
- `APP_DEBUG=false` ist wichtig: Mit `true` zeigt ein Fehler Besuchern technische Details deiner Installation.
- Lass `APP_KEY` leer. Der nächste Schritt trägt ihn ein. Kopiere den Schlüssel niemals von deinem eigenen Rechner.

Richte dann die Installation ein, in dem Ordner, der das Programm enthält:

```sh
./crust-cms crust:install
```

Der Befehl erzeugt den Schlüssel, legt die Datenbank an und fragt nach dem ersten Administrator, wie unter [Installation](installation.md#den-ersten-benutzer-anlegen) beschrieben. Richte als Nächstes ein, wie CRUST [E-Mails versendet](email.md).

### Eine MySQL-Datenbank verwenden

CRUST hält seine Daten in der SQLite-Datei, es sei denn, du nennst in `.env` eine MySQL-Datenbank, bevor du die Installation einrichtest:

```ini
DB_CONNECTION=mysql
DATABASE_URL=mysql://user:password@127.0.0.1/crust
```

Lege die leere Datenbank zuerst auf deinem MySQL-Server an; `crust:install` legt ihre Tabellen an. Mit MySQL sind [Backups](#deine-website-sichern) deine Sache: Die von CRUST sichern nur die SQLite-Datei. SQLite genügt für die meisten Websites und braucht keine Pflege. MySQL ist für Hoster ohne dauerhafte Platte gedacht, etwa [Laravel Cloud](cloud.md), und für mehrere Server, die sich eine Datenbank teilen.

## CRUST am Laufen halten

CRUST besteht aus drei Dingen, die laufen müssen:

| Was | Befehl | Wozu |
| --- | --- | --- |
| Der Server | `./crust-cms` | Antwortet deinen Besuchern und dem Admin |
| Der Queue-Worker | `./crust-cms queue:work` | Versendet E-Mails und Webhooks und veröffentlicht geplante Einträge |
| Der Scheduler | `./crust-cms schedule:run`, einmal pro Minute | Räumt auf, löscht etwa Uploads abgebrochener Formulare |

Starte alle aus dem Ordner, der `public/`, `resources/` und `storage/` enthält.

### Der Server und der Queue-Worker

Lass das System beide starten und neu starten, wenn sie stehen bleiben. Mit systemd legst du `/etc/systemd/system/crust.service` an:

```ini
[Unit]
Description=CRUST
After=network.target

[Service]
User=www-data
WorkingDirectory=/var/www/crust
ExecStart=/var/www/crust/crust-cms
Restart=always

[Install]
WantedBy=multi-user.target
```

Lege `/etc/systemd/system/crust-queue.service` genauso an, mit `ExecStart=/var/www/crust/crust-cms queue:work`. Starte dann beide:

```sh
sudo systemctl enable --now crust crust-queue
```

### Der Scheduler

Füge der Crontab des Benutzers, unter dem CRUST läuft, mit `sudo crontab -u www-data -e` eine Zeile hinzu:

```
* * * * * cd /var/www/crust && ./crust-cms schedule:run >> /dev/null 2>&1
```

### HTTPS und deine Domain

Der Server lauscht auf `127.0.0.1:8000`, was nur der Rechner selbst erreicht. Stelle einen Webserver wie nginx oder Caddy davor, dem deine Domain gehört, der HTTPS übernimmt und jede Anfrage an diese Adresse weitergibt. Betreibe ihn auf demselben Rechner; CRUST erkennt die sichere Verbindung dann von selbst.

Wenn der Webserver auf einem anderen Rechner oder in einem anderen Container läuft, nenne ihn in `.env`, damit CRUST seinen Angaben über die Adresse des Besuchers und die sichere Verbindung glaubt:

```ini
TRUSTED_PROXIES=10.0.0.5
```

Mehrere Adressen oder Netze, etwa `10.0.0.0/8`, werden durch Kommas getrennt. `*` vertraut dem Webserver, der CRUST gerade aufruft; verwende es nur, wenn sonst nichts den Port von CRUST erreicht.

Mit Caddy ist das die ganze Konfiguration:

```
example.com {
    reverse_proxy 127.0.0.1:8000
}
```

Um auf einer anderen Adresse oder einem anderen Port zu lauschen, setze `SERVER_HOST` und `SERVER_PORT` in `.env`.

CRUST antwortet nur unter der Adresse aus `APP_URL` und ihren Subdomains. Unter jeder anderen Adresse sehen Besucher **400 Bad Request**.

## CRUST aktualisieren

1. [Sichere](#deine-website-sichern) die Installation.
2. Hole die neue Version der CRUST-Dateien und baue sie wie unter [CRUST für den Betrieb bauen](#crust-für-den-betrieb-bauen) beschrieben.
3. Ersetze `crust-cms`, `public/`, `resources/` und `docs/` auf dem Server. Lass `content/`, `storage/` und `.env`, wie sie sind, es sei denn, du hast selbst Templates oder Inhaltsdateien geändert und willst diese Änderungen mitnehmen.
4. Bringe die Datenbank auf den neuesten Stand:

    ```sh
    ./crust-cms crust:install
    ```

5. Starte den Server und den Queue-Worker neu:

    ```sh
    sudo systemctl restart crust crust-queue
    ```

## Deine Website sichern

Ein Backup ist eine Datei, die alles enthält, was du aus den Dateien von CRUST selbst nicht zurückbekommst:

- die Datenbank mit deinen Einträgen, Benutzern, Begriffen, Weiterleitungen und Formular-Einsendungen,
- den Ordner `content/` mit deinen Sammlungen, Formularen, Rollen und Einstellungen,
- die Dateien, die auf den Server hochgeladen wurden.

Lege eines im Admin an: Öffne **Einstellungen**, wechsle zu **Backups**, entscheide, ob du **Hochgeladene Dateien einschließen** willst, und wähle **Backup anlegen**. Oder lege eines im Terminal an:

```sh
./crust-cms backup:create
```

Das Backup wird nach `storage/backups/` geschrieben und heißt nach dem Moment, in dem es entstand, zum Beispiel `crust-2026-12-04-031500.tar.gz`. Du kannst ein Backup gefahrlos anlegen, während die Website benutzt wird.

| Option | Was sie bewirkt |
| --- | --- |
| `--without-files` | Lässt die hochgeladenen Dateien weg, was das Backup deutlich kleiner macht |
| `--keep 14` | Löscht danach alle bis auf die 14 neuesten Backups |

`./crust-cms backup:list` zeigt die vorhandenen Backups, das neueste zuerst. Um sie woanders abzulegen, setze `BACKUP_PATH` in `.env` auf einen anderen Ordner.

Ein Backup auf demselben Server hilft nicht, wenn der Server verloren geht. Lade deine Backups regelmäßig herunter oder [sende sie in einen S3-Bucket](#backups-in-einen-s3-bucket-senden).

### Backups im Admin

**Einstellungen** › **Backups** listet die Backups auf dem Server auf, das neueste zuerst, mit ihrer Größe.

- **Herunterladen** speichert die Datei eines Backups auf deinem Computer.
- **Wiederherstellen** bringt alles auf den Stand dieses Backups zurück, nachdem du bestätigt hast. Siehe [Ein Backup wiederherstellen](#ein-backup-wiederherstellen).
- Der Papierkorb löscht ein Backup endgültig, samt seiner Kopie im Bucket.

Ein Backup mit den hochgeladenen Dateien anzulegen, kann bei einer Website mit vielen Dateien eine Weile dauern; die Seite wartet, bis es fertig ist. Nur wessen Rolle die Einstellungen umfasst, sieht diesen Bereich.

### Backups in einen S3-Bucket senden

Sobald [S3 eingerichtet ist](assets.md#dateien-in-einem-s3-bucket-ablegen), trage das in `.env` ein und starte CRUST neu:

```ini
BACKUP_DISK=s3
```

Jedes neue Backup, aus dem Admin oder von `backup:create`, wird dann zusätzlich in den Ordner `backups` im Bucket kopiert. Setze `BACKUP_DISK_PATH`, um einen anderen Ordner zu verwenden. Wenn `--keep` oder der Admin ein Backup löscht, verschwindet auch seine Kopie im Bucket.

Scheitert die Kopie, bleibt das Backup auf dem Server, und du erfährst es: Der Admin zeigt eine Meldung, und der Befehl endet mit einem Fehler.

### Jede Nacht sichern

Füge der Crontab eine zweite Zeile hinzu:

```
15 3 * * * cd /var/www/crust && ./crust-cms backup:create --keep 14 >> /dev/null 2>&1
```

Das schreibt jede Nacht um 3:15 Uhr ein Backup und behält die von zwei Wochen.

### Ein Backup wiederherstellen

Öffne im Admin **Einstellungen** › **Backups**, wähle **Wiederherstellen** neben einem Backup und bestätige. Die Website läuft dabei weiter: Einträge, Benutzer, Assets, der Ordner `content/` und die hochgeladenen Dateien werden wieder so, wie sie im Backup waren, und du bleibst angemeldet. Was seitdem geändert wurde, ist weg; lege also vorher ein Backup an, wenn du den jetzigen Stand vielleicht noch brauchst. Ein Backup ohne die hochgeladenen Dateien lässt sie, wie sie sind.

Der Admin stellt Backups wieder her, die mit der Version entstanden sind, die bei dir läuft, oder mit einer nicht viel älteren. Wenn er **Das Backup konnte nicht wiederhergestellt werden, alles ist wie zuvor** meldet, stelle es stattdessen im Terminal wieder her; das geht auch, wenn der Admin nicht erreichbar ist:

1. Halte den Server und den Queue-Worker an:

    ```sh
    sudo systemctl stop crust crust-queue
    ```

2. Stelle das neueste Backup wieder her oder nenne eine Datei:

    ```sh
    ./crust-cms backup:restore
    ./crust-cms backup:restore storage/backups/crust-2026-12-04-031500.tar.gz
    ```

    Der Befehl fragt nach, bevor er etwas ersetzt. Was jetzt da ist, ist danach weg: Die Datenbank, der Ordner `content/` und die hochgeladenen Dateien werden durch die des Backups ersetzt. Ein Backup, das mit `--without-files` entstand, lässt die hochgeladenen Dateien, wie sie sind.

3. Starte beide wieder:

    ```sh
    sudo systemctl start crust crust-queue
    ```

Um eine Website auf einen anderen Server umzuziehen, richte CRUST dort ein, kopiere ein Backup hinüber und stelle es wieder her.

### Was ein Backup nicht enthält

- Dateien in einem [S3-Bucket](assets.md). Nutze dafür die Versionierung oder die Backups deines Speicheranbieters.
- `.env`. Die Datei enthält Geheimnisse wie den Anwendungsschlüssel. Bewahre eine Kopie an einem sicheren Ort auf; ohne den Schlüssel enden angemeldete Sitzungen, und verkleinerte Bilder bekommen neue Adressen.
- Deine Templates und andere Änderungen an den Dateien von CRUST. Halte sie in einer Versionsverwaltung.
- Den Suchindex eines [Suchdienstes](search.md#einen-suchdienst-verwenden). Führe nach dem Wiederherstellen `./crust-cms search:rebuild` aus.

## Was noch nicht möglich ist

- Eine MySQL-Datenbank mit CRUST sichern, eine Installation von SQLite nach MySQL umziehen und eine PostgreSQL-Datenbank.
- Die Datei eines Backups im Admin hochladen oder eines direkt aus dem Bucket wiederherstellen. Kopiere die Datei zuerst nach `storage/backups/` auf dem Server.
- Backups im Admin nach einem Zeitplan anlegen. Nutze die [Crontab](#jede-nacht-sichern).
- Backups woandershin senden als auf eine Disk, die CRUST kennt, etwa per SSH auf einen anderen Server.
- Eine andere Datenbank als die eingebaute SQLite-Datei.
- Fertige Pakete, etwa ein Docker-Image oder Downloads, die keinen Build brauchen.
- Eine Installation auf mehreren Servern gleichzeitig betreiben.
