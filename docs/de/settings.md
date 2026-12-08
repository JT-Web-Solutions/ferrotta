# Einstellungen

Unter **Einstellungen** in der Seitenleiste kümmerst du dich um die Installation selbst: den Seiten-Cache, der deine Website schnell macht, das Logo, die Websites, die Suche, das Tracking, den Versand von E-Mails, die API, die Backups, das System, auf dem der Server läuft, und die Lizenz. Es gibt zehn Bereiche, zwischen denen du oben auf der Seite wechselst.

> [!NOTE]
> **Einstellungen** steht Administratoren offen und Rollen mit dem Recht **Einstellungen**; siehe [Rollen](users.md#rollen).

## Seiten-Cache

Ohne Cache baut ferrotta eine Seite jedes Mal neu auf, wenn jemand sie aufruft. Mit eingeschaltetem Cache baut es jede Seite einmal auf und beantwortet jeden späteren Besuch mit der gespeicherten Kopie. Das ist deutlich schneller und schont den Server.

### Den Cache einschalten

1. Wähle **Einstellungen**. Der Bereich **Seiten-Cache** öffnet sich.
2. Schalte **Seiten im Cache behalten** ein.
3. Gib unter **Eine Seite behalten für (Minuten)** ein, wie lange eine Seite behalten wird. Nach dieser Zeit wird sie beim nächsten Aufruf neu aufgebaut. Jede Zahl von 1 bis 10080 (eine Woche) funktioniert; 60 ist ein guter Anfang.
4. Wähle **Speichern**.

Der Cache ist zunächst leer und füllt sich, während Besucher Seiten öffnen.

### Wann der Cache geleert wird

Über veraltete Seiten musst du dir selten Gedanken machen:

- Jede Änderung, die du irgendwo im Admin speicherst, leert den Cache: ein Eintrag, eine Sammlung, ein Menü, ein Global-Set, ein Asset oder diese Einstellungen.
- Wird ein [geplanter Eintrag](entries.md#geplante-einträge) veröffentlicht, wird der Cache ebenfalls geleert.
- Eine Seite, die das eingestellte Alter erreicht, wird neu aufgebaut.

Änderungen außerhalb des Admins leeren ihn nicht. Wenn du ein Template, das Stylesheet oder eine Datei in `content` von Hand bearbeitet hast, leere den Cache selbst.

### Den Cache leeren

Wähle **Cache leeren**. Jede Seite wird beim nächsten Aufruf neu aufgebaut.

Aus dem Terminal, was nach einem Deployment praktisch ist:

```sh
cargo run -- pages:clear
```

### Den Cache vorwärmen

Direkt nach dem Leeren wartet der erste Besucher jeder Seite, bis sie aufgebaut ist. Vorwärmen erledigt diese Arbeit im Voraus: Wähle **Cache vorwärmen**, und ferrotta baut jede Seite der Website auf und speichert sie. Dazu gehören die Seite jedes veröffentlichten Eintrags und jeder Teil jeder Übersichtsseite.

Das geschieht im Hintergrund, du kannst also sofort im Admin weiterarbeiten; bei einer Website mit vielen Seiten dauert es einige Minuten. Solange eine Seite noch nicht gespeichert ist, wird sie für ihren Besucher wie bisher aufgebaut. Die Schaltfläche steht zur Verfügung, sobald der Cache eingeschaltet und gespeichert ist.

Die Arbeit im Hintergrund erledigt der [Queue-Worker](deployment.md#der-server-und-der-queue-worker), der auch E-Mails verschickt und geplante Einträge veröffentlicht. Solange er nicht läuft, wird der Cache nicht vorgewärmt.

Aus dem Terminal:

```sh
cargo run -- pages:warm
```

### Die kleineren Bilder im Voraus erzeugen

Eine Seite bietet jedes Bild in mehreren Breiten an, und ein Browser lädt die, die zu seinem Bildschirm passt. Jede dieser kleineren Kopien entsteht, wenn ein Browser sie zum ersten Mal anfragt, der erste Besucher wartet also bei jedem neuen Bild ein wenig. Das Vorwärmen kann sie im Voraus erzeugen:

1. Schalte über **Speichern** **Beim Vorwärmen auch kleinere Kopien von Bildern erzeugen** ein.
2. Wähle **Speichern** und dann **Cache vorwärmen**.

Sobald die Seiten gespeichert sind, erzeugt der Queue-Worker die Kopien, die sie anbieten, bis 1280 Pixel Breite, ein Bild nach dem anderen. Breitere Kopien fragen nur große Bildschirme an, und sie entstehen weiterhin, wenn einer das zum ersten Mal tut. Kopien, die schon gespeichert sind, werden nicht neu erzeugt, das nächste Vorwärmen erzeugt also nur die von neuen oder ersetzten Bildern.

Bei einer Website mit vielen Bildern dauert das eine Weile und beschäftigt den Server, deshalb ist es aus, bis du es einschaltest. Auch das Vorwärmen aus dem Terminal erzeugt die Kopien, wenn die Einstellung eingeschaltet ist.

### Sehen, was der Cache enthält

Unter den Schaltflächen zeigt **Was der Cache enthält**:

- **Seiten**: wie viele Seiten der Website gerade gespeichert sind, von allen, die sie hat. Auf einer großen Website dauert das Zählen einen Moment, deshalb erscheint die Zahl kurz nach der Seite.
- **Vorwärmen**: solange ein Vorwärmen auf den Queue-Worker wartet oder läuft, wie weit es ist, alle paar Sekunden aktualisiert; danach, wann das letzte fertig wurde, wie viele Seiten es gespeichert hat und wie lange es gedauert hat. **Cache vorwärmen** lässt sich erst wieder auswählen, wenn ein Vorwärmen und die Bilder, die es weitergibt, fertig sind.
- **Bilder**: wie viele verkleinerte Kopien von Bildern gespeichert sind, und von wie vielen Bildern. Sie gehören nicht zum Seiten-Cache: Eine Kopie entsteht, wenn ein Browser sie zum ersten Mal anfragt, oder [im Voraus](#die-kleineren-bilder-im-voraus-erzeugen), und bleibt danach erhalten. Das Leeren des Seiten-Caches lässt sie also stehen. Während Kopien im Voraus entstehen, steht hier, wie viele Bilder fertig sind; danach, wann das zuletzt fertig wurde, für wie viele Bilder, und wie viele sich nicht lesen ließen. Warten beim erneuten Vorwärmen noch Kopien eines früheren, entfallen sie, damit das neue nicht in der Warteschlange hinter ihnen wartet; es erzeugt die noch fehlenden Kopien selbst. Wo sie liegen, steht unter [Kleinere und zugeschnittene Bilder](site.md#kleinere-und-zugeschnittene-bilder).

Ein Vorwärmen, das länger als eine Stunde wartet, weil kein Queue-Worker läuft, wird nicht mehr angezeigt. Ebenso eines, das zehn Minuten lang nichts mehr gemeldet hat, etwa weil ein Deployment es mittendrin beendet hat: **Cache vorwärmen** lässt sich dann wieder auswählen, und das Vorwärmen beginnt von vorn.

### Was behalten wird

- Die Seiten veröffentlichter Einträge und die Übersichtsseiten von Sammlungen.
- Nicht der Admin, nicht Bilder und andere Dateien und nicht die Seite „Nicht gefunden“.

### Prüfen, ob der Cache arbeitet

Jede Seite der Website sagt in einem Antwort-Header, ob sie aus dem Cache kam. Öffne die Entwicklerwerkzeuge deines Browsers, lade eine Seite und suche unter den Antwort-Headern nach `x-page-cache`, oder frage im Terminal:

```sh
curl -sI https://example.com/ | grep -i x-page-cache
```

- `miss` heißt, die Seite wurde für diesen Aufruf aufgebaut und bleibt ab jetzt im Cache.
- `hit` heißt, die Seite kam aus dem Cache.
- Fehlt der Header, ist der Cache aus, oder die Adresse wird nie im Cache behalten.

ferrotta weist weder Browser noch ein CDN an, Seiten zu behalten. Eine Änderung ist deshalb für alle Besucher sofort sichtbar.

Der Cache liegt im Cache-Speicher deiner Installation. Das ist die Datenbank, solange `CACHE_STORE` in `.env` nichts anderes sagt, auch wenn `.env` keinen nennt. Die Einstellungen selbst stehen in `content/settings.yaml`.

> [!NOTE]
> Mit `CACHE_STORE=memory` hat jeder Prozess seinen eigenen Cache. Leeren aus dem Terminal oder das Veröffentlichen eines geplanten Eintrags erreicht dann die Seiten nicht, die der Webserver behält. Bleib beim Standard `database` oder verwende `redis`.

> [!NOTE]
> Solange der Entwicklungsserver (`npm run dev`) läuft, bleiben Seiten nur im Cache, bis die Anwendung neu startet, und das Vorwärmen im Terminal erreicht den Webserver nicht. Beende den Entwicklungsserver, um mit dem Cache so zu arbeiten, wie Besucher ihn bekommen.

## Logo

Im Bereich **Logo** gibst du dem Admin dein eigenes Logo. Es erscheint an zwei Stellen:

- über dem Formular auf der Anmeldeseite und auf den Seiten für ein vergessenes Passwort,
- ganz klein oben links im Admin, neben dem Namen.

Ohne Logo steht an beiden Stellen wie bisher der Name der Installation, aus `APP_NAME` in `.env`.

### Ein Logo hochladen

1. Wähle **Einstellungen** und dann **Logo**.
2. Wähle unter **Bild** eine Datei.
3. Wähle **Logo hochladen**.

Das Logo ist sofort zu sehen, auch für alle anderen, die den Admin verwenden. Ein paar Details, die du kennen solltest:

- ferrotta nimmt PNG-, JPEG-, GIF-, BMP-, WebP- und SVG-Bilder bis höchstens 2 MB an. Alles andere wird abgelehnt mit **Lade ein JPEG-, PNG-, GIF-, BMP-, WebP- oder SVG-Bild hoch.** oder **Das Logo darf höchstens 2 MB groß sein.**
- Am besten eignet sich ein Bild mit transparentem Hintergrund, das breiter als hoch oder quadratisch ist. Auf der Anmeldeseite wird es höchstens 64 Pixel hoch und 224 Pixel breit gezeigt, in der Seitenleiste höchstens 32 Pixel hoch und 96 Pixel breit.
- Ein SVG wird vor dem Speichern bereinigt, sodass Skripte darin nie ausgeführt werden.
- Die Datei ist öffentlich, weil die Anmeldeseite sie Personen zeigt, die nicht angemeldet sind. Sie gehört nicht zur [Asset-Bibliothek](assets.md).

### Das Logo ersetzen oder entfernen

Um das Logo zu ersetzen, wähle eine andere Datei und dann **Logo ersetzen**. Die alte Datei wird gelöscht.

Um zum Namen zurückzukehren, wähle **Logo entfernen**.

## Websites

Der Bereich **Websites** listet die Websites auf, die deine Installation ausliefert, etwa eine pro Sprache. Hier fügst du sie hinzu, änderst und löschst sie. [Websites](websites.md) erklärt, wie sie funktionieren.

## Suche

Der Bereich **Suche** zeigt, was deine Website durchsucht, die Datenbank oder ein Suchdienst, und wie viele Seiten die Suche kennt. **Suche neu aufbauen** schreibt alles neu, was nur nötig ist, nachdem Dateien oder die Datenbank von Hand geändert wurden. Siehe [Suche und Feeds](search.md).

## Tracking

Im Bereich **Tracking** richtest du die Dienste ein, die deine Besucher zählen: Matomo, Fathom Analytics und Google Analytics. Deine Seiten fragen die Besucher dann nach ihrer Einwilligung. Siehe [Tracking und Einwilligung](tracking.md).

## E-Mail

Der Bereich **E-Mail** zeigt, wie ferrotta E-Mails versendet, genau so, wie es in der Datei `.env` auf dem Server steht: den Mailer, den Absender und die eigenen Werte des Mailers, etwa den SMTP-Server. Passwörter und Schlüssel werden nie angezeigt; die Seite sagt nur **Gesetzt (verborgen)** oder **Nicht gesetzt**.

Diese Werte kannst du im Admin nicht ändern. Bearbeite `.env` auf dem Server und starte ferrotta neu; siehe [E-Mail](email.md).

### Eine Test-E-Mail senden

1. Gib unter **Senden an** eine Adresse ein. Deine eigene ist schon eingetragen.
2. Wähle **Test-E-Mail senden**.

Die E-Mail wird sofort versendet, ohne den Queue-Worker. Nimmt dein Anbieter sie an, sagt das eine Meldung. Wenn nicht, steht die Antwort des Anbieters unter dem Feld; sie nennt meist die Ursache, etwa ein falsches Passwort. Damit niemand mit dem Formular ein Postfach fluten kann, versendet es höchstens fünf E-Mails pro Minute.

Solange der Mailer `log` ist, sagt die Seite das, und der Test wird ins Log geschrieben statt versendet.

## API

Der Bereich **API** legt fest, wer deine veröffentlichten Inhalte aus anderen Anwendungen lesen darf: jeder, oder nur, wer ein hier erzeugtes Token hat. Hier richtest du auch Webhooks ein und legst fest, wo sich Vorschauen öffnen. [API](api.md) erklärt, wie sie funktioniert.

## Backups

Im Bereich **Backups** legst du Backups deiner Website an, lädst sie herunter, stellst sie wieder her und löschst sie. [Deine Website sichern](deployment.md#deine-website-sichern) erklärt, was ein Backup enthält und wie das jeweils funktioniert. Mit einer [MySQL-Datenbank](deployment.md#eine-mysql-datenbank-verwenden) sagt der Bereich nur, dass ferrotta sie nicht sichern kann.

## System

Der Bereich **System** listet auf, worauf die Installation läuft: die Versionen von ferrotta, Laravel for Rust und dem Rust-Compiler, die Umgebung, das Betriebssystem des Servers, welche Datenbank, welcher Cache, welche Queue und welcher Mailer verwendet werden und wie viele Inhalte es gibt. Nichts in der Liste ist geheim.

Kopiere diese Liste als Erstes, wenn du um Hilfe bittest oder ein Problem meldest.

## Lizenz

Der Bereich **Lizenz** zeigt die Version, die bei dir läuft, und den Text der Lizenz, unter der ferrotta veröffentlicht ist. ferrotta ist Open-Source-Software unter der MIT-Lizenz, es gibt also keinen Lizenzschlüssel einzutragen. Darunter listet **Pakete, auf denen ferrotta aufbaut** die Open-Source-Pakete auf, die ferrotta enthält, jedes mit seiner eigenen Lizenz.

## Was noch nicht möglich ist

- E-Mail-Einstellungen oder andere Werte aus `.env` im Admin ändern.
- Einzelne Seiten vom Cache ausnehmen oder nur einen Teil davon leeren.
- Den Cache nach dem Leeren automatisch vorwärmen.
- Die Log-Dateien im Admin ansehen.
