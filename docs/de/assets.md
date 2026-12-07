# Assets

Assets sind die Bilder, Videos und Dateien deiner Website. Unter **Assets** in der Seitenleiste lädst du sie hoch, sortierst sie in Ordner, versiehst sie mit Schlagworten, beschreibst deine Bilder und löschst, was du nicht mehr brauchst. Jedes Bild, das du in einem Eintrag hochlädst, erscheint ebenfalls hier.

> [!NOTE]
> Was du hier tun kannst, hängt von deiner Rolle ab. Dateien sortieren und bearbeiten braucht das Recht **Assets verwalten**, Container anlegen, ändern und löschen das Recht **Asset-Container verwalten**. Die mitgelieferte Rolle Redakteur hat das erste; siehe [Rollen](users.md#rollen).

## Deine Assets ansehen

Wähle **Assets** in der Seitenleiste. Du siehst die Ordner und Dateien eines Containers, die neuesten Dateien zuerst, jeweils mit Vorschau, Name und Größe. Mehr als 24 Dateien werden auf Seiten verteilt; nutze dann **Zurück** und **Weiter** unter der Liste.

Ein *Container* ist ein Ort, an dem Dateien liegen, etwa ein Ordner auf deinem Server oder ein S3-Bucket. ferrotta bringt einen Container mit: **Assets**. Gibt es mehrere Container, wechselst du in der Zeile unter der Überschrift zwischen ihnen. Siehe [Container](#container).

Um eine Datei zu finden, gib einen Teil ihres Namens in **Suchen** ein. Die Suche durchsucht den ganzen Container, nicht nur den Ordner, in dem du gerade bist, und zeigt neben der Größe jeder Datei ihren Ordner.

## Dateien hochladen

1. Öffne den Container und den Ordner, in den die Dateien sollen.
2. Wähle **Dateien hochladen**.
3. Wähle eine oder mehrere Dateien aus.

Du kannst Dateien auch von deinem Computer auf die Liste ziehen. Sobald der Upload fertig ist, erscheinen die neuen Dateien ganz oben.

ferrotta nimmt diese Dateitypen an:

| Art | Typen |
| --- | --- |
| Bilder | JPEG, PNG, GIF, BMP, WebP, SVG |
| Videos | MP4, WebM, MOV |
| Dokumente | PDF |

Eine Datei darf bis zu 20 MB groß sein, sofern bei der Installation von ferrotta nicht [die Grenze geändert](#die-maximale-upload-größe-ändern) wurde.

### SVG-Bilder

Eine SVG-Datei kann Skripte enthalten, die in den Browsern deiner Besucher laufen würden. ferrotta bereinigt deshalb jede SVG-Datei beim Hochladen: Skripte, Event-Handler wie `onclick`, eingebettete Fremdinhalte und Links zu anderen Websites werden entfernt, die Zeichnung selbst bleibt erhalten. Eine SVG-Datei, die auf solche Teile angewiesen ist, kann danach anders aussehen. Sieh dir also ihre Vorschau an.

### Wenn ein Upload scheitert

Der Name der Datei erscheint über der Liste, zusammen mit dem Grund:

| Meldung | Was zu tun ist |
| --- | --- |
| **Lade ein Bild (JPEG, PNG, GIF, BMP, WebP, SVG), ein Video (MP4, WebM, MOV) oder ein PDF hoch.** | Verwende einen dieser Dateitypen. ferrotta prüft den Inhalt der Datei, Umbenennen hilft also nicht |
| **Die Datei darf höchstens 20 MB groß sein.** | Verkleinere die Datei oder lass die [Grenze](#die-maximale-upload-größe-ändern) anheben |
| **Die Datei konnte nicht hochgeladen werden.** | Prüfe deine Verbindung und versuche es erneut |

Die anderen Dateien desselben Uploads sind davon nicht betroffen.

## Dateien in Ordner sortieren

Ordner halten einen Container übersichtlich. Es gibt sie nur im Admin: Die Adresse einer Datei auf deiner Website enthält ihren Ordner nicht, deshalb macht das Verschieben einer Datei nie einen Link kaputt.

- **Ordner anlegen:** Wähle **Neuer Ordner**, gib seinen Namen ein und wähle **Speichern**. Der Ordner entsteht in dem Ordner, in dem du gerade bist; Ordner lassen sich also verschachteln.
- **Ordner öffnen:** Wähle ihn über den Dateien aus. Der Pfad über der Liste zeigt, wo du bist; wähle einen Teil davon, um wieder nach oben zu gelangen.
- **Ordner umbenennen:** Öffne ihn, wähle den Stift neben dem Pfad und speichere den neuen Namen. Alles, was darin liegt, kommt mit.
- **Ordner löschen:** Öffne ihn und wähle den Papierkorb neben dem Pfad. Nur ein leerer Ordner lässt sich löschen; andernfalls siehst du **Der Ordner enthält noch Dateien oder Ordner. Verschiebe oder lösche sie zuerst.**
- **Datei verschieben:** Öffne die Datei, wähle einen anderen **Ordner** und wähle **Speichern**.

Der Name eines Ordners darf bis zu 100 Zeichen lang sein und keine Schrägstriche enthalten. Zwei Ordner an derselben Stelle können nicht gleich heißen.

In einen anderen Container lässt sich eine Datei nicht verschieben.

### Mehrere Dateien auf einmal verschieben oder löschen

Bewege den Zeiger über eine Datei und setze den Haken oben links; sobald eine Datei ausgewählt ist, zeigt jede Datei ihren Haken. Eine Leiste über den Dateien nennt, wie viele ausgewählt sind:

- **Verschieben:** Wähle den Ordner und dann **Hierhin verschieben**. Die Dateien bleiben in ihrem Container.
- **Löschen:** entfernt die ausgewählten Dateien endgültig, nachdem du bestätigt hast. Einträgen, die sie zeigen, fehlt danach dieses Bild.
- **Auswahl aufheben** entfernt alle Haken.

Die Auswahl gilt für die Dateien, die du siehst; sie wird aufgehoben, wenn du einen anderen Ordner oder eine andere Seite öffnest.

## Dateien mit Schlagworten versehen

Schlagworte sind Wörter, die du einer Datei gibst, um sie über alle Ordner hinweg wiederzufinden.

1. Öffne eine Datei.
2. Gib unter **Schlagworte** ein Wort ein und drücke <kbd>Enter</kbd> oder ein Komma. Schlagworte, die im Container schon verwendet werden, werden dir beim Tippen vorgeschlagen.
3. Wähle **Speichern**.

Um ein Schlagwort zu entfernen, wähle das **×** daneben und speichere dann. Eine Datei kann bis zu 20 Schlagworte mit je bis zu 40 Zeichen haben.

Sobald ein Container Schlagworte hat, erscheinen sie neben **Suchen**. Wähle eines, um alle Dateien mit diesem Schlagwort zu sehen, egal in welchem Ordner; wähle es noch einmal, um wieder alle Dateien zu sehen.

## Eine Datei umbenennen und ein Bild beschreiben

Wähle eine Datei, um sie zu öffnen.

- **Name** ist das, was du unter **Assets** siehst und wonach du dort suchst. Anfangs ist es der Name, den die Datei auf deinem Computer hatte. Ihn zu ändern, ändert die Adresse der Datei nicht.
- **Beschreibung des Bildes** sagt, was ein Bild zeigt. Deine Website verwendet sie als Alternativtext des Bildes, überall wo es erscheint. Das hilft Besuchern, die es nicht sehen können, und Suchmaschinen. Videos und PDFs haben dieses Feld nicht.

Wähle **Speichern** oder drücke <kbd>Strg</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> auf einem Mac).

Ein Video lässt sich direkt auf dieser Seite abspielen.

Um jedes Bild zu sehen, das noch keine Beschreibung hat, wähle **Bilder ohne Alternativtext** über der Liste der Assets; siehe [Bilder ohne Beschreibung finden](seo.md#bilder-ohne-beschreibung-finden).

### Die Beschreibung von einem KI-Dienst vorschlagen lassen

Ist ein KI-Dienst eingerichtet, erscheint bei JPEG-, PNG-, WebP- und BMP-Bildern unter der Beschreibung **Beschreibung vorschlagen**.

1. Öffne das Bild und wähle **Beschreibung vorschlagen**. Das dauert einige Sekunden.
2. Lies den Vorschlag in **Beschreibung des Bildes** und korrigiere ihn, wo er falsch oder ungenau ist. Der Dienst sieht das Bild, weiß aber nicht, wer oder was darin wichtig ist.
3. Wähle **Speichern**. Bis dahin wird nichts übernommen.

Der Vorschlag ist in der Sprache deiner Website (`SITE_LOCALE`) geschrieben und ersetzt, was im Feld stand. Kommt kein Vorschlag zustande, nennt eine Meldung unter dem Feld den Grund: Der Dienst hat den Schlüssel nicht akzeptiert, ist ausgelastet, hat die Anfrage abgelehnt oder nicht rechtzeitig geantwortet. Die eigentliche Antwort des Dienstes steht im Log von ferrotta; mit `LOG_CHANNEL=stderr` ist das das Fenster, in dem ferrotta läuft.

Die Schaltfläche fehlt, solange kein Dienst eingerichtet ist; siehe [Den KI-Dienst einrichten](#den-ki-dienst-einrichten).

## Ein Bild zuschneiden

Mit dem Zuschnitt legst du fest, welchen Teil eines Bildes deine Website zeigt. Die hochgeladene Datei bleibt unverändert, du kannst den Zuschnitt also jederzeit ändern oder zum ganzen Bild zurückkehren.

1. Öffne das Bild.
2. Wähle **Zuschnitt** über der großen Vorschau. Ein Rahmen markiert den Teil, der erhalten bleibt; der Rest ist abgedunkelt.
3. Ziehe an einer Ecke, um die Größe des Rahmens zu ändern, ziehe innerhalb des Rahmens, um ihn zu verschieben, oder ziehe außerhalb davon einen neuen auf.
4. Wähle **Speichern**.

- **Format** hält den Rahmen in einem festen Seitenverhältnis, etwa **16:9** oder **1:1**, während du seine Größe änderst. Mit **Frei** wählst du ein beliebiges Format.
- **Links**, **Oben**, **Breite** und **Höhe** zeigen den Rahmen in Pixeln des hochgeladenen Bildes. Gib dort Werte ein, um exakt zuzuschneiden oder um ohne Maus zuzuschneiden.
- **Ganzes Bild** entfernt den Zuschnitt.

Die kleinen Vorschauen darunter zeigen, wie ein breiter, ein quadratischer und ein hoher Ausschnitt deines Zuschnitts aussähen.

Nach dem Speichern zeigen die Listen unter **Assets**, das Bild in **Bild**-Feldern und deine Website das zugeschnittene Bild. Ein Zuschnitt gilt überall, wo das Bild verwendet wird; um an verschiedenen Stellen verschiedene Teile eines Bildes zu zeigen, lade es zweimal hoch.

SVG-Dateien und GIFs lassen sich nicht zuschneiden.

> [!NOTE]
> Die eigene Adresse der Datei, die unter **Datei** steht und die **Datei öffnen** aufruft, liefert weiterhin den unbeschnittenen Upload. Deine Website zeigt den Zuschnitt überall dort, wo ein Template die Funktion `image` verwendet, wie es die mitgelieferten Templates tun. Siehe [Kleinere und zugeschnittene Bilder](site.md#kleinere-und-zugeschnittene-bilder).

## Den Fokuspunkt eines Bildes setzen

Der Fokuspunkt ist die wichtigste Stelle eines Bildes, etwa ein Gesicht. Wo immer deine Website das Bild auf ein anderes Format beschneidet, bleibt diese Stelle sichtbar.

1. Öffne das Bild und wähle **Fokuspunkt**, falls **Zuschnitt** ausgewählt ist.
2. Klicke in der großen Vorschau auf die Stelle. Ein Punkt markiert sie, und die drei kleinen Vorschauen darunter zeigen, wie ein breiter, ein quadratischer und ein hoher Ausschnitt aussähen.
3. Wähle **Speichern**.

Liegt der Fokus auf der Vorschau, verschieben die Pfeiltasten den Punkt um 1 %, mit <kbd>Shift</kbd> um 10 %. **Zurück zur Mitte** setzt ihn zurück; bei einem neuen Bild liegt der Fokuspunkt zunächst in der Mitte. Bei einem zugeschnittenen Bild bleibt der Fokuspunkt innerhalb des Zuschnitts.

Ob deine Website ein Bild beschneidet, hängt von ihren Templates ab: Der Fokuspunkt kommt zum Tragen, wenn ein Template ein Bild in einem festen Format anfordert. Siehe [Kleinere und zugeschnittene Bilder](site.md#kleinere-und-zugeschnittene-bilder). Die mitgelieferten Templates zeigen Bilder in ihrem eigenen Format, dort ändert der Fokuspunkt also nichts.

Unter **Datei** findest du außerdem die **Maße** des Bildes in Pixeln und die Größe seines **Zuschnitts**, falls es einen hat.

## Ein Bild in einem Eintrag verwenden

Das **Bild**-Feld eines Eintrags bietet zwei Wege, es zu füllen:

- **Bild hochladen** nimmt ein neues Bild von deinem Computer. Es wird zugleich in den Container **Assets** aufgenommen.
- **Aus Assets wählen** öffnet ein Fenster mit den Bildern aller Container. Gib etwas in **Suchen** ein, um sie nach Namen einzugrenzen, und wähle ein Bild aus, um es zu verwenden.

So kann ein Bild in beliebig vielen Einträgen erscheinen, ohne erneut hochgeladen zu werden. Der Eintrag merkt sich das Bild selbst, nicht seine Adresse; das Bild umzubenennen oder zu verschieben, ändert für den Eintrag also nichts. Siehe [Bilder](entries.md#bilder).

## Auf eine Datei verlinken

Jede Datei hat eine Adresse auf deiner Website. Öffne die Datei und sieh unter **Datei** nach:

- **Datei öffnen** oben rechts zeigt sie in einem neuen Tab.
- **Adresse kopieren** legt ihre Adresse in die Zwischenablage, zum Beispiel um ein PDF oder ein Video aus einem Text oder einem [Menü](navigation.md#ein-link-zu-einer-beliebigen-adresse) zu verlinken.

Um Dateien auf einer Seite zum Download anzubieten, gib der Sammlung ein [Feld vom Typ **Dateien**](entries.md#galerien-und-downloads).

## Eine Datei ersetzen

Wenn es von einem Bild oder einem Dokument eine neuere Fassung gibt, setze sie an die Stelle der alten, statt sie als neue Datei hochzuladen:

1. Öffne die Datei.
2. Wähle unter **Datei** **Datei ersetzen** und wähle die neue aus.

Die Datei behält ihre Adresse, ihren Namen, ihre Beschreibung, ihre Schlagworte und ihren Platz in jedem Eintrag, der sie zeigt. Die neue Datei muss vom selben Typ sein wie die alte, etwa ein PNG für ein PNG; andernfalls siehst du **Wähle eine Datei desselben Typs wie die, die sie ersetzt.**

Zuschnitt und Fokuspunkt eines Bildes werden zurückgesetzt, weil sie das alte Bild beschrieben haben. Die kleineren Kopien, die deine Website zeigt, entstehen neu und bekommen neue Adressen, Besucher sehen das neue Bild also sofort. Die Datei selbst behält ihre Adresse; ein Browser, der sie schon geladen hatte, zeigt deshalb vielleicht noch eine Weile die alte.

## Sehen, wo eine Datei verwendet wird

Öffne eine Datei. **Verwendet in** listet die Einträge auf, die sie in einem Feld vom Typ **Bild**, **Bilder** oder **Dateien** oder als Bild in einem Feld vom Typ **Formatierter Text** zeigen; wähle einen aus, um ihn zu öffnen. Global-Sets, die sie zeigen, werden nicht aufgeführt, ebenso wenig Links auf die Adresse der Datei, die in einem Text oder einem Menü stehen.

## Eine Datei löschen

1. Öffne die Datei.
2. Wähle **Datei löschen** und bestätige.

Die Datei wird endgültig aus ihrem Speicher entfernt. Zeigen Einträge sie noch, nennt die Rückfrage ihre Zahl: Ihren Seiten fehlt dieses Bild, bis du dort ein anderes wählst. Ein Bild aus einem Eintrag zu entfernen oder den Eintrag zu löschen, löscht die Datei nicht.

## Container

Jeder Container legt seine Dateien in einem Ordner auf einer *Disk* ab, einem Speicherort, den ferrotta kennt:

| Disk | Wo die Dateien liegen |
| --- | --- |
| `public` | Auf deinem Server, in `storage/app/public`, ausgeliefert unter `/storage/` |
| `s3` | In einem S3-Bucket oder in jedem Speicher, der das S3-Protokoll spricht. Sie erscheint, sobald [S3 eingerichtet ist](#dateien-in-einem-s3-bucket-ablegen) |

Den Container **Assets** (Handle `main`) gibt es immer. Er nutzt die Disk `public` und den Ordner `uploads`, bis du das änderst.

### Einen Container anlegen

1. Wähle unter **Assets** **Neuer Container**.
2. Gib ihm einen **Namen** auf Englisch und, wenn du magst, auf Deutsch.
3. Prüfe das **Handle**, das den Container kennzeichnet. Es wird aus dem Namen vorgeschlagen, besteht aus Kleinbuchstaben, Ziffern und Unterstrichen und lässt sich später nicht mehr ändern.
4. Wähle die **Disk**.
5. Gib bei **Ordner auf der Disk** den Ordner ein, in den die Dateien sollen, etwa `downloads` oder `media/press`.
6. Wähle **Container anlegen**.

Zwei Container auf derselben Disk können nicht denselben Ordner nutzen und auch keinen Ordner innerhalb des anderen.

### Private Dateien

Ein Container kann seine Dateien von Besuchern fernhalten. Schalte **Private Dateien** ein, während du ihn anlegst; später lässt sich das nicht mehr ändern. Ein solcher Container liegt auf der eigenen Disk des Servers, in `storage/app/private` unter dem Ordner, den du nennst; eine **Disk** wählst du deshalb nicht.

- Eine private Datei hat keine Adresse auf deiner Website. Öffnen kann sie nur, wer im Admin angemeldet ist.
- Ein Feld, das eine private Datei enthält, zeigt auf der Website nichts, und die [API](api.md) lässt sie weg.
- Um eine Datei jemandem ohne Konto zu geben, öffne sie und wähle **Link zum Weitergeben kopieren**. Der Link funktioniert 7 Tage lang für jeden, der ihn hat, und lässt sich nicht früher zurückziehen. Öffne die Datei erneut, um einen neuen Link zu bekommen.

Private Dateien sind Teil deiner [Backups](deployment.md#deine-website-sichern). Eine private Datei ist neben ihrem Namen mit **Privat** gekennzeichnet.

### Einen Container ändern oder löschen

Öffne den Container und wähle **Container-Einstellungen**.

- Der Name lässt sich jederzeit ändern.
- **Disk** und **Ordner auf der Disk** lassen sich nur ändern, solange der Container keine Dateien enthält, weil ferrotta keine Dateien zwischen Speicherorten verschiebt.
- **Container löschen** steht für einen Container ohne Dateien zur Verfügung. Der Container **Assets** lässt sich nicht löschen.

Einen Container zu löschen, löscht nichts von der Disk.

### Dateien in einem S3-Bucket ablegen

Trage deinen Bucket in die Datei `.env` deiner Installation ein und starte ferrotta neu:

```ini
AWS_ACCESS_KEY_ID=your-key
AWS_SECRET_ACCESS_KEY=your-secret
AWS_DEFAULT_REGION=eu-central-1
AWS_BUCKET=your-bucket
```

Für einen anderen Anbieter als Amazon, etwa Cloudflare R2, DigitalOcean Spaces oder MinIO, gibst du zusätzlich dessen Endpunkt an:

```ini
AWS_ENDPOINT=https://objects.example.com
AWS_USE_PATH_STYLE_ENDPOINT=false
```

Setze `AWS_USE_PATH_STYLE_ENDPOINT=true`, wenn dein Anbieter Adressen im Pfadstil verlangt, wie es MinIO tut. Werden die Dateien von einer anderen Adresse ausgeliefert, etwa von einem CDN, gib sie an:

```ini
AWS_URL=https://cdn.example.com
```

Nach dem Neustart lässt sich `s3` als **Disk** eines Containers wählen.

- Der Bucket muss öffentliches Lesen erlauben. Deine Website verlinkt direkt auf die Dateien, und ferrotta ändert die Zugriffsregeln des Buckets nicht.
- Um den Container **Assets** selbst nach S3 zu verlegen, ändere seine Disk in den **Container-Einstellungen**, solange er noch leer ist.

### Wo Container gespeichert werden

Jeder Container, den du anlegst oder änderst, ist eine YAML-Datei in `content/assets`, benannt nach seinem Handle. So lässt er sich zusammen mit deinen Sammlungen versionieren:

```yaml
title:
  en: Press
  de: Presse
disk: s3
path: media/press
```

Ordner, Schlagworte, Namen, Beschreibungen, Zuschnitte und Fokuspunkte liegen in der Datenbank. Nimm die Datenbank, den Ordner `content` und `storage/app/public` in deine Backups auf; Dateien in einem Bucket sicherst du bei deinem Speicheranbieter. Die kleineren Kopien in `storage/app/private/asset-variants` brauchen kein Backup.

Wird die Datei eines Containers entfernt, während er noch Assets hat, zeigen diese Assets **Den Container „…“ gibt es nicht mehr**, und ihre Bilder fehlen auf deiner Website. Legst du einen Container mit demselben Handle, derselben Disk und demselben Ordner an, sind sie wieder da.

## Die maximale Upload-Größe ändern

Die Grenze wird in der Datei `.env` in Megabyte festgelegt und gilt nach einem Neustart:

```ini
ASSETS_MAX_UPLOAD_MB=50
```

Sie gilt für die Seite **Assets** und für die Felder vom Typ **Bild**, **Bilder** und **Dateien** in Einträgen. Ein Webserver vor ferrotta, etwa nginx, hat eine eigene Grenze, die mindestens ebenso hoch sein muss.

## Den KI-Dienst einrichten

ferrotta kann einen KI-Dienst fragen, was ein Bild zeigt, und ihn [Texte für die Felder von Einträgen schreiben lassen](entries.md#einen-text-von-einem-ki-dienst-schreiben-lassen). Das ist optional, und nichts wird irgendwohin gesendet, bevor du es einrichtest. Jeder Dienst, der die Chat-API von OpenAI anbietet, funktioniert. Für Beschreibungen von Bildern muss sein Modell Bilder ansehen können; für Texte genügt jedes Modell.

Trage den Dienst in die Datei `.env` deiner Installation ein und starte ferrotta neu:

```ini
AI_API_URL=https://api.openai.com/v1
AI_API_KEY=your-key
AI_MODEL=gpt-4o-mini
```

| Einstellung | Was sie enthält |
| --- | --- |
| `AI_API_URL` | Die Adresse der API des Dienstes bis zu ihrer Version, ohne `/chat/completions` |
| `AI_API_KEY` | Der Schlüssel, den du vom Dienst bekommen hast. Lass ihn leer bei einem Dienst, der keinen braucht, etwa einem Modell auf deinem eigenen Computer |
| `AI_MODEL` | Der Name des Modells, das für Beschreibungen und für Texte verwendet wird. Wähle eines, das Bilder versteht, wenn du Beschreibungen möchtest |
| `AI_TIMEOUT` | Wie viele Sekunden der Dienst für die Antwort hat; 120, wenn du nichts angibst |

Einige Adressen für den Anfang; die Dokumentation deines Anbieters nennt die aktuelle Adresse und die Modelle, die Bilder verstehen:

| Dienst | `AI_API_URL` |
| --- | --- |
| OpenAI | `https://api.openai.com/v1` |
| Mistral | `https://api.mistral.ai/v1` |
| mittwald AI hosting | `https://llm.aihosting.mittwald.de/v1` |
| Ollama auf deinem eigenen Computer | `http://localhost:11434/v1` |

Gut zu wissen:

- Jeder Vorschlag sendet eine Kopie des Bildes, höchstens 1024 Pixel breit, und eine kurze Anweisung an den Dienst. Sonst wird nichts über deine Website gesendet. Prüfe, ob das zu deinen Datenschutzregeln passt, bevor du einen Dienst außerhalb deiner eigenen Computer einrichtest.
- Jeder Text, der geschrieben wird, sendet das, was die Person dazu eingegeben hat, den Titel des Eintrags, die Beschriftung des Feldes und eine kurze Anweisung an den Dienst. Was in den Feldern des Eintrags steht, wird nicht gesendet.
- Der Dienst kann für jeden Vorschlag und jeden Text Kosten berechnen.
- Ein Vorschlag entsteht nur, wenn jemand **Beschreibung vorschlagen** wählt, und ein Text nur, wenn jemand ihn an einem Feld anfordert; ferrotta tut beides nie von sich aus.
- Ist `AI_API_URL` oder `AI_MODEL` leer, sind beide Funktionen aus und ihre Schaltflächen verborgen.

## Dateien hinzufügen, die schon auf der Disk liegen

Dateien, die ohne ferrotta in den Ordner eines Containers gelegt oder mit einer Version hochgeladen wurden, in der es die Asset-Bibliothek noch nicht gab, sind unter **Assets** nicht aufgeführt. Füge sie im Terminal hinzu:

```sh
cargo run -- assets:import
```

Der Befehl durchsucht jeden Container, fügt jede zulässige Datei hinzu, die noch nicht aufgeführt ist, und nennt die Zahl der hinzugefügten Dateien. Unterordner auf der Disk werden zu Ordnern unter **Assets**. Einträge aus einer früheren Version, die sich ein Bild noch über seine Adresse merken, verweisen danach auf das Bild in der Bibliothek, und Bilder, deren Maße noch nicht bekannt sind, werden vermessen. Ein solches Bild wird auch vermessen, wenn du es unter **Assets** öffnest. Den Befehl noch einmal auszuführen, schadet nicht.

## Was noch nicht möglich ist

- Verschiedene Zuschnitte eines Bildes für verschiedene Stellen sowie das Drehen oder Spiegeln eines Bildes.
- Die hochgeladene Datei selbst ändern. Ein Zuschnitt wird auf die Kopien angewendet, die deine Website zeigt.
- Kleinere Kopien von SVG-Dateien und GIFs. AVIF-Bilder lassen sich auch nicht hochladen; die Templates deiner Website können aber [Kopien im AVIF-Format verlangen](site.md#kleinere-und-zugeschnittene-bilder).
- Bilder ungefragt beschreiben, etwa beim Hochladen oder für viele Bilder auf einmal. Eine Beschreibung wird immer nur für ein Bild vorgeschlagen.
- Andere Dateitypen, etwa Word-Dokumente oder Audio.
- Wählen, in welchen Container ein Feld hochlädt. Uploads aus einem Eintrag landen im Container **Assets**.
- Eine Datei in einen anderen Container verschieben.
- Eine Datei durch eine eines anderen Typs ersetzen, etwa ein JPEG durch ein PNG.
- Private Dateien in einem S3-Bucket sowie einen bestehenden Container privat oder öffentlich machen.
- Eine private Datei auf der Website Besuchern zeigen, die dort angemeldet sind. Die Website hat keine Konten für Besucher.
