# Docker und Downloads

CRUST gibt es fertig in zwei Formen, sodass du weder Rust noch Node.js brauchst, um es zu betreiben: als Docker-Image und als Download für Linux und macOS. Beide enthalten dasselbe CRUST wie eine Kopie, die du selbst baust.

## Was du wählen solltest

| Du willst | Nimm |
| --- | --- |
| CRUST ausprobieren oder auf einem Server mit Docker betreiben | [Docker](#crust-mit-docker-betreiben) |
| CRUST auf einem Linux-Server ohne Docker betreiben | [Den Download](#crust-herunterladen) |
| Das Stylesheet der Website oder CRUST selbst ändern | Die Quelldateien von CRUST, wie unter [Installation](installation.md) beschrieben |

## CRUST mit Docker betreiben

### CRUST starten

1. Lege einen Ordner für deine Installation an und darin eine Datei namens `compose.yaml`:

    ```yaml
    services:
        crust:
            image: ghcr.io/jt-web-solutions/crust:latest
            restart: unless-stopped
            ports:
                - '8000:8000'
            environment:
                APP_URL: http://localhost:8000
            volumes:
                - crust:/data

    volumes:
        crust:
    ```

2. Starte es aus diesem Ordner:

    ```sh
    docker compose up -d
    ```

    Der erste Start erzeugt den Anwendungsschlüssel und legt die Datenbank an.

3. Lege deinen ersten Benutzer an. Der Befehl fragt nach einem Namen, einer E-Mail-Adresse und einem Passwort, wie unter [Den ersten Benutzer anlegen](installation.md#den-ersten-benutzer-anlegen) beschrieben:

    ```sh
    docker compose exec crust crust-cms crust:install
    ```

4. Öffne <http://localhost:8000/admin> und [melde dich an](signing-in.md).

Der Container lässt alles laufen, woraus CRUST besteht: den Server, den Queue-Worker und den Scheduler. Sonst musst du nichts starten.

Wenn der Browser **400 Bad Request** zeigt, ist die geöffnete Adresse nicht die aus `APP_URL`. CRUST antwortet nur unter dieser Adresse; setze `APP_URL` also auf das, was du in den Browser tippst, und führe erneut `docker compose up -d` aus.

### Wo deine Daten liegen

Alles, was dir gehört, liegt im Volume, das der Container als `/data` sieht:

| Pfad | Was er enthält |
| --- | --- |
| `/data/.env` | Die Einstellungen dieser Installation samt ihrem Anwendungsschlüssel |
| `/data/content/` | Deine Sammlungen, Formulare, Rollen und die übrige [Struktur](collections.md) |
| `/data/storage/` | Die Datenbank, die hochgeladenen Dateien und deine Backups |

Das Volume bleibt erhalten, wenn du den Container anhältst, entfernst oder aktualisierst. `docker compose down -v` löscht es und damit deine Website.

### Eine Einstellung ändern

Wo immer diese Seiten dich eine Einstellung in `.env` eintragen lassen, trage sie stattdessen unter `environment` in `compose.yaml` ein und führe dann erneut `docker compose up -d` aus:

```yaml
environment:
    APP_URL: https://example.com
    MAIL_MAILER: smtp
    MAIL_HOST: smtp.example.com
```

Eine Einstellung in `compose.yaml` hat Vorrang vor derselben Einstellung in `/data/.env`. Lass `APP_KEY` weg; der Container behält den Schlüssel, den er erzeugt hat, in `/data/.env`.

### Einen Befehl ausführen

Befehle, die diese Seiten als `./crust-cms …` oder `cargo run -- …` zeigen, laufen im Container:

```sh
docker compose exec crust crust-cms backup:create
```

### Eine eigene Domain und HTTPS verwenden

Setze einen Webserver vor CRUST, dem deine Domain gehört und der HTTPS übernimmt, und teile CRUST beides mit:

```yaml
environment:
    APP_URL: https://example.com
    TRUSTED_PROXIES: '*'
```

`TRUSTED_PROXIES` nennt den Webserver, dessen Angaben über die Adresse des Besuchers und die sichere Verbindung CRUST glaubt. `*` vertraut dem, der CRUST gerade aufruft. Das ist richtig, wenn nur dein Webserver den Container erreicht: Entferne den Eintrag `ports` oder ändere ihn in `127.0.0.1:8000:8000`, damit der Container nicht direkt aus dem Internet erreichbar ist. Statt `*` kannst du Adressen oder Netze auflisten, durch Kommas getrennt, etwa `172.16.0.0/12`.

Mit Caddy als zweitem Dienst in derselben `compose.yaml`, ohne den Eintrag `ports` bei `crust`:

```yaml
caddy:
    image: caddy:2
    restart: unless-stopped
    ports:
        - '80:80'
        - '443:443'
    command: caddy reverse-proxy --from example.com --to crust:8000
    volumes:
        - caddy:/data
```

Trage `caddy:` auch bei den `volumes` am Ende der Datei ein.

### CRUST aktualisieren

1. [Sichere](#einen-container-sichern) die Installation.
2. Hole das neue Image und starte es:

    ```sh
    docker compose pull
    docker compose up -d
    ```

Der Container bringt die Datenbank beim Start auf den neuesten Stand. `latest` ist immer die neueste Version. Um selbst zu entscheiden, wann du aktualisierst, nenne stattdessen eine Version, etwa `ghcr.io/jt-web-solutions/crust:0.2.1`.

### Einen Container sichern

Backups funktionieren wie unter [Deine Website sichern](deployment.md#deine-website-sichern) beschrieben: Lege sie unter **Einstellungen** › **Backups** an oder mit `docker compose exec crust crust-cms backup:create`. Sie liegen im Volume; kopiere sie also heraus:

```sh
docker compose cp crust:/data/storage/backups ./backups
```

Von sich aus legt der Container keine Backups an. Führe `backup:create` aus der Crontab des Rechners aus, auf dem Docker läuft, oder [sende Backups in einen S3-Bucket](deployment.md#backups-in-einen-s3-bucket-senden).

### Eigene Templates verwenden

Die [Templates](site.md#das-aussehen-einer-seite-ändern) deiner Website gehören zum Image. Um sie zu ändern, kopiere sie heraus und setze deine Kopie an ihre Stelle:

```sh
docker compose cp crust:/app/resources ./resources
```

Trage dann `- ./resources:/data/resources` bei den `volumes` von `crust` ein und führe `docker compose up -d` aus. Von da an bringt ein Update keine neuen Templates mehr mit; kopiere sie erneut heraus, wenn eine Version sie ändert. Templates können die Stile verwenden, die auch die Templates von CRUST verwenden. Für andere Stile muss das Stylesheet neu gebaut werden, und dafür braucht es die Quelldateien von CRUST.

### Die Teile in getrennten Containern betreiben

Ein Container, der alles laufen lässt, ist das Einfachste. Um die Teile zu trennen, gib jedem Dienst mit demselben Image und demselben Volume ein `command`: `server`, `queue` oder `scheduler`. Starte von jedem genau einen.

## CRUST herunterladen

### Den Download holen

Öffne die [Releases](https://github.com/JT-Web-Solutions/crust/releases) und lade aus dem neuesten die Datei für dein System herunter:

| Datei | Für |
| --- | --- |
| `crust-…-linux-x86_64.tar.gz` | Linux auf Prozessoren von Intel und AMD, wie sie die meisten Server haben |
| `crust-…-linux-aarch64.tar.gz` | Linux auf ARM-Prozessoren |
| `crust-…-macos-aarch64.tar.gz` | Einen Mac mit Apple-Chip |

Zu jeder Datei gehört eine `.sha256`-Datei. `shasum -a 256 -c crust-…tar.gz.sha256` prüft, ob dein Download unversehrt angekommen ist.

### CRUST einrichten

1. Entpacke die Datei und wechsle in ihren Ordner:

    ```sh
    tar -xzf crust-0.2.1-linux-x86_64.tar.gz
    cd crust-0.2.1
    ```

2. Lege deine Einstellungsdatei an und richte die Installation ein:

    ```sh
    cp .env.example .env
    ./crust-cms crust:install
    ```

    Der Befehl erzeugt den Anwendungsschlüssel, legt die Datenbank an und fragt nach deinem ersten Benutzer, wie unter [Den ersten Benutzer anlegen](installation.md#den-ersten-benutzer-anlegen) beschrieben.

3. Starte CRUST:

    ```sh
    ./crust-cms
    ```

4. Öffne <http://localhost:8000/admin> und [melde dich an](signing-in.md).

Der Ordner enthält alles, was unter [Was der Server braucht](deployment.md#was-der-server-braucht) aufgeführt ist. Um ihn auf einem Server zu betreiben, mach mit [Einstellungen für eine Live-Website](deployment.md#einstellungen-für-eine-live-website) weiter.

Auf einem Mac startet eine Datei, die du mit einem Browser heruntergeladen hast, zunächst nicht, weil der Download nicht von Apple signiert ist. Erlaube sie einmal, aus dem entpackten Ordner heraus:

```sh
xattr -dr com.apple.quarantine .
```

### Einen Download aktualisieren

1. [Sichere](deployment.md#deine-website-sichern) die Installation.
2. Lade die neue Version herunter und entpacke sie neben deiner Installation.
3. Ersetze `crust-cms`, `public/`, `resources/` und `docs/` in deiner Installation durch die neuen. Lass `content/`, `storage/` und `.env`, wie sie sind. Wenn du Templates geändert hast, nimm deine Änderungen mit.
4. Bring die Datenbank auf den neuesten Stand und starte CRUST wieder:

    ```sh
    ./crust-cms crust:install
    ```

## Was noch nicht möglich ist

- Ein Download für Windows oder für einen Mac mit Intel-Prozessor. Nimm dort Docker.
- Den Download auf Linux-Systemen betreiben, die älter sind als Ubuntu 22.04 oder Debian 12. Nimm dort Docker.
- CRUST mit einem Paketmanager installieren, etwa Homebrew oder apt.
- Das Stylesheet der Website ohne die Quelldateien von CRUST ändern.
- Backups nach einem Zeitplan aus dem Container heraus.
