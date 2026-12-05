# Sammlungen

Eine Sammlung ist eine Gruppe von Einträgen mit denselben Feldern, zum Beispiel deine Seiten oder deine Artikel. Diese Seite erklärt, wie du eine Sammlung anlegst und ihre Felder festlegst. ferrotta nennt diese Felder den **Blueprint** der Sammlung. Wie du die Inhalte selbst schreibst, steht unter [Einträge](entries.md).

> [!NOTE]
> Sammlungen und ihre Felder anlegen, ändern und löschen braucht das Recht **Sammlungen verwalten**. Ohne es siehst du die Sammlungen, an deren [Einträgen](entries.md) deine Rolle arbeiten darf; siehe [Rollen](users.md#rollen).

## Deine Sammlungen ansehen

Wähle in der Seitenleiste **Sammlungen**. Die Liste zeigt jede Sammlung mit **Name** und **Handle** und nennt, wie viele **Felder** und **Einträge** sie hat.

- Tippe in **Suchen**, um die Liste nach Name oder Handle einzugrenzen.
- Wähle den Namen einer Sammlung, um ihre [Einträge](entries.md) zu öffnen.
- Wähle **Blueprint bearbeiten**, um Name und Felder zu ändern.

ferrotta bringt eine Sammlung mit, **Seiten**, die du ändern oder löschen kannst.

## Eine Sammlung anlegen

1. Wähle in der Seitenleiste **Sammlungen** und dann **Neue Sammlung**.
2. Gib einen **Name** auf Englisch ein, zum Beispiel `Articles`. Der deutsche Name ist optional; wer den Admin auf Deutsch nutzt, sieht ihn anstelle des englischen.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem englischen Namen vor.
4. Wähle **Sammlung anlegen**.

ferrotta öffnet den Blueprint der neuen Sammlung, damit du ihre Felder hinzufügen kannst.

Das Handle ist der Kurzname der Sammlung in URLs und im Speicher. Es darf Kleinbuchstaben, Ziffern, Bindestriche und Unterstriche enthalten, und zwei Sammlungen können nicht dasselbe Handle haben.

> [!WARNING]
> Wähle das Handle mit Bedacht. Nach dem Anlegen der Sammlung lässt es sich nicht mehr ändern.

## Felder hinzufügen

Jeder Eintrag hat von sich aus einen **Titel**, einen **Slug** und einen Veröffentlichungsstatus; die fügst du nicht hinzu. Alles andere, was ein Eintrag enthält, ist ein Feld, das du dem Blueprint hinzufügst.

1. Öffne den Blueprint der Sammlung mit **Blueprint bearbeiten**.
2. Wähle unter **Feld hinzufügen** die Art des Feldes. Siehe [Feldtypen](#feldtypen).
3. Das neue Feld erscheint am Ende der Liste, seine Einstellungen sind geöffnet. Fülle sie aus; siehe [Einstellungen eines Feldes](#einstellungen-eines-feldes).
4. Wähle **Speichern**.

Für Redakteure ändert sich nichts, bis du speicherst. Um deine Änderungen zu verwerfen, verlasse die Seite, ohne zu speichern.

### Feldtypen

| Typ | Was der Redakteur sieht | Was gespeichert wird |
| --- | --- | --- |
| **Text** | Ein einzeiliges Textfeld | Text ohne Zeilenumbrüche |
| **Textbereich** | Ein Feld für mehrere Zeilen einfachen Text | Text |
| **Formatierter Text** | Ein Editor mit einer Werkzeugleiste für Fett, Kursiv, Durchgestrichen, Überschriften, Listen, Zitate, Links, Bilder und Tabellen | HTML |
| **Markdown** | Ein Textfeld für [Markdown](https://commonmark.org/help/) mit Schaltflächen für gängige Formatierungen und einer **Vorschau** | Der Markdown-Text, wie er eingegeben wurde |
| **Zahl** | Ein Feld für eine ganze Zahl oder Dezimalzahl | Eine Zahl |
| **Schalter** | Ein Ein/Aus-Schalter | Ein oder aus |
| **Datum** | Eine Datumsauswahl | Ein Datum wie `2026-10-05` |
| **Auswahl** | Ein Dropdown mit den Optionen, die du festlegst | Der gespeicherte Wert der gewählten Option |
| **Einträge** | Ein Suchfeld, um Einträge einer Sammlung deiner Wahl zu verknüpfen | Die verknüpften Einträge in der Reihenfolge, in der sie ausgewählt wurden |
| **Begriffe** | Ein Suchfeld, um dem Eintrag Begriffe einer [Taxonomie](taxonomies.md) deiner Wahl zu geben, etwa Themen oder Schlagwörter | Die Begriffe in der Reihenfolge, in der sie ausgewählt wurden |
| **Bild** | Schaltflächen, um ein Bild hochzuladen oder eines aus den Assets zu wählen, mit Vorschau | Welches Bild aus den [Assets](assets.md) es ist |
| **Bilder** | Eine Liste von Bildern, die du hochlädst oder aus den Assets wählst, mit Schaltflächen zum Umsortieren | Welche Bilder aus den [Assets](assets.md) es sind, in deiner Reihenfolge: eine Galerie |
| **Dateien** | Dieselbe Liste für Dateien jeder Art: Bilder, PDFs und Videos | Welche Dateien aus den [Assets](assets.md) es sind, in deiner Reihenfolge, etwa Downloads |
| **Wiederholbare Gruppe** | Zeilen mit jeweils denselben Feldern, zum Beispiel eine Liste von Downloads mit Bezeichnung und Dateigröße | Die Zeilen in ihrer Reihenfolge |
| **Inhaltsblöcke** | Blöcke verschiedener Art, die Redakteure frei hinzufügen und anordnen, etwa Text, eine Galerie oder ein Zitat: ein Seitenbaukasten | Die Blöcke in ihrer Reihenfolge, jeder mit seinem Typ |
| **Formular** | Ein Dropdown mit den [Formularen](forms.md) deiner Website | Welches Formular die Seite zeigt; siehe [Ein Formular auf deine Website setzen](forms.md#ein-formular-auf-deine-website-setzen) |
| **Link** | Eine Wahl zwischen Adresse, Eintrag und Datei, mit dem passenden Feld oder der passenden Auswahl | Wohin ein Button oder Teaser führt |
| **Video** | Ein Feld für die Adresse eines Videos auf YouTube oder Vimeo oder einer Videodatei | Die Adresse |
| **Farbe** | Ein Farbwähler neben einem Feld für den Wert | Eine Farbe wie `#1a73e8` |
| **Uhrzeit** | Eine Zeitauswahl | Eine Uhrzeit wie `18:30` |
| **Benutzer** | Ein Suchfeld, um Benutzer des Admins zu nennen, etwa die Autoren eines Artikels | Die Benutzer in der Reihenfolge, in der sie gewählt wurden |
| **Liste** | Kurze Texte untereinander, mit einer Schaltfläche für den nächsten | Die Texte in ihrer Reihenfolge |
| **Tabelle** | Ein Raster aus Zellen, mit Schaltflächen zum Hinzufügen und Entfernen von Zeilen und Spalten | Die Zeilen mit ihren Zellen |
| **Code** | Ein Feld mit Schreibmaschinenschrift, das Zeilenumbrüche und Einrückungen behält | Der Text, wie er getippt wurde |
| **E-Mail** | Ein Feld für eine E-Mail-Adresse. Eine Adresse, die keine sein kann, wird abgelehnt | Die Adresse |
| **Telefon** | Ein Feld für eine Telefonnummer | Die Nummer, wie sie getippt wurde |
| **Optionsfelder** | Die Optionen, die du festlegst, alle sichtbar, von denen eine gewählt werden kann | Der gespeicherte Wert der gewählten Option |
| **Checkboxen** | Die Optionen, die du festlegst, von denen beliebig viele gewählt werden können | Die gespeicherten Werte der gewählten Optionen |
| **Abschnitt** | Eine Überschrift, auf Wunsch mit Text darunter, die das Formular gliedert | Nichts |

Ein paar Einzelheiten, die du kennen solltest:

- ferrotta entfernt Leerzeichen und Zeilenumbrüche am Anfang und Ende jedes Textwerts.
- **Formatierter Text** behält nur harmlose Formatierungen. Skripte und andere aktive Inhalte werden beim Speichern eines Eintrags entfernt, ebenso Bilder, die keine [Assets](assets.md) sind.
- **Zahl** akzeptiert einen Dezimalpunkt oder ein Dezimalkomma, es funktionieren also sowohl `19.90` als auch `19,90`.
- **Einträge** verknüpft mit den Einträgen genau einer Sammlung; das kann auch die Sammlung sein, zu der das Feld gehört. Redakteure können auch Entwürfe verknüpfen. Wird ein verknüpfter Eintrag später gelöscht, bleibt die Verknüpfung gespeichert und erscheint als Nummer, bis ein Redakteur sie entfernt.
- **Bild** akzeptiert JPEG-, PNG-, GIF-, BMP-, WebP- und SVG-Dateien bis zur [Upload-Grenze](assets.md#die-maximale-upload-größe-ändern), also 20 MB, sofern nicht geändert. SVG-Dateien werden beim Hochladen [bereinigt](assets.md#svg-bilder). Siehe [Wo Uploads liegen](#wo-uploads-liegen).
- Der Typ eines Feldes lässt sich nachträglich nicht ändern. Entferne stattdessen das Feld und füge ein neues hinzu; was das für bestehende Einträge bedeutet, steht unter [Ein Feld entfernen](#ein-feld-entfernen).

### Einstellungen eines Feldes

Wähle ein Feld in der Liste, um seine Einstellungen zu öffnen oder zu schließen.

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Bezeichnung** | Der Name des Feldes im Eintragsformular, auf Englisch und optional auf Deutsch. Ohne Bezeichnung bildet ferrotta eine aus dem Handle, aus `published_on` wird also **Published On** |
| **Handle** | Der Name, unter dem der Wert gespeichert wird: Kleinbuchstaben, Ziffern und Unterstriche, eindeutig innerhalb der Sammlung. ferrotta füllt es aus der englischen Bezeichnung aus, bis du selbst eines eingibst |
| **Hinweis** | Ein Hinweis, der unter dem Feld steht, auf Englisch und optional auf Deutsch |
| **Pflichtfeld** | Schalte es ein, wenn sich Einträge nicht speichern lassen sollen, solange das Feld leer ist. Ein **Schalter** ist immer ein oder aus und hat diese Einstellung deshalb nicht |
| **Breite** | Wie viel von der Breite des Formulars das Feld einnimmt: 25, 33, 50, 66, 75 oder 100 %. Siehe [Felder nebeneinander anordnen](#felder-nebeneinander-anordnen) |
| **Optionen** | Nur bei **Auswahl**, **Optionsfelder** und **Checkboxen**: die Optionen, aus denen der Redakteur wählen kann |
| **Verlinkbare Einträge** | Nur bei **Link**: die Sammlung, zu deren Einträgen der Link führen darf. Ohne eine führt der Link nur zu Adressen und Dateien |
| **Maximale Anzahl an Benutzern** | Nur bei **Benutzer**: wie viele Benutzer genannt werden dürfen. Lass das Feld leer für keine Begrenzung oder gib `1` für einen einzelnen Autor ein |
| **Maximale Anzahl an Einträgen der Liste** | Nur bei **Liste**: wie viele Texte die Liste aufnehmen darf. Lass das Feld leer für keine Begrenzung |
| **Sammlung** | Nur bei **Einträge**: die Sammlung, deren Einträge verknüpft werden können |
| **Höchstzahl an Einträgen** | Nur bei **Einträge**: wie viele Einträge verknüpft werden dürfen. Lass das Feld leer für keine Begrenzung oder gib `1` für eine einzelne Verknüpfung ein |
| **Höchstzahl an Dateien** | Nur bei **Bilder** und **Dateien**: wie viele Dateien das Feld aufnehmen darf. Lass das Feld leer für keine Begrenzung |
| **Höchstzahl an Zeilen** | Nur bei **Wiederholbare Gruppe**: wie viele Zeilen ein Eintrag haben darf. Lass das Feld leer für keine Begrenzung |
| **Felder jeder Zeile** | Nur bei **Wiederholbare Gruppe**: die Felder, die jede Zeile hat |
| **Höchstzahl an Blöcken** | Nur bei **Inhaltsblöcke**: wie viele Blöcke ein Eintrag haben darf. Lass das Feld leer für keine Begrenzung |
| **Blocktypen** | Nur bei **Inhaltsblöcke**: die Blöcke, aus denen Redakteure wählen können, jeder mit eigenen Feldern |
| **Tab** | Nur wenn das Formular mehrere Tabs hat: der Tab, auf dem das Feld liegt |

Ein **Abschnitt** hat stattdessen eine **Überschrift** und einen **Text unter der Überschrift**, auf Englisch und optional auf Deutsch, und keine der anderen Einstellungen.

Die Handles `id`, `title`, `slug`, `published` und `url` sind durch das belegt, was jeder Eintrag ohnehin hat.

> [!WARNING]
> Das Handle eines Feldes lässt sich nur ändern, bis du das Feld zum ersten Mal speicherst. Danach ist es gesperrt, weil die Werte der Einträge darunter gespeichert sind.

Fehlt ein deutscher Text, sehen Redakteure, die den Admin auf Deutsch nutzen, den englischen.

### Optionen eines Auswahlfeldes

Wähle für jede Option **Option hinzufügen** und fülle aus:

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Gespeicherter Wert** | Was ferrotta speichert, wenn der Redakteur diese Option wählt, zum Beispiel `news`. Jeder Wert kann pro Feld nur einmal vorkommen |
| **Text** | Was der Redakteur sieht, auf Englisch und optional auf Deutsch. Ohne Text wird der gespeicherte Wert angezeigt |

Das Formular führt die Optionen in der Reihenfolge dieser Liste auf. Um die Reihenfolge zu ändern, ziehe eine Option am Griff an ihrem linken Rand. Ein Feld vom Typ **Auswahl** braucht mindestens eine Option.

Den Text einer Option kannst du jederzeit ändern. Wenn du ihren gespeicherten Wert änderst oder entfernst, behalten Einträge, die ihn verwendet haben, den alten Wert, bis jemand sie bearbeitet; dann muss eine aktuelle Option gewählt werden.

### Felder einer wiederholbaren Gruppe

Mit einer **Wiederholbaren Gruppe** können Redakteure so viele Zeilen hinzufügen, wie sie brauchen, jede mit denselben Feldern. In den Einstellungen der Gruppe fügst du unter **Felder jeder Zeile** die Felder der Zeile hinzu und ordnest sie an, genau wie bei der Sammlung: Typ wählen, Einstellungen ausfüllen und die Felder in die gewünschte Reihenfolge ziehen.

Eine Zeile kann jeden Typ enthalten, außer einer weiteren **Wiederholbaren Gruppe** und einem **Abschnitt**. Handles müssen nur innerhalb der Gruppe eindeutig sein, zwei Gruppen dürfen also beide ein Feld namens `label` haben.

Schalte **Pflichtfeld** für die Gruppe ein, wenn jeder Eintrag mindestens eine Zeile braucht. **Pflichtfeld** bei einem Feld der Zeile gilt für jede vorhandene Zeile.

### Blocktypen

Mit einem Feld vom Typ **Inhaltsblöcke** bauen Redakteure eine Seite aus Bausteinen: Sie fügen einen Block hinzu, wählen seinen Typ und ziehen die Blöcke in die gewünschte Reihenfolge. Du legst fest, welche Typen es gibt und welche Felder jeder Typ hat.

1. Füge ein Feld vom Typ **Inhaltsblöcke** hinzu und öffne seine Einstellungen.
2. Wähle unter **Blocktypen** die Schaltfläche **Blocktyp hinzufügen**.
3. Gib den **Name** ein, auf Englisch und wahlweise auf Deutsch. Diesen Namen sehen Redakteure, wenn sie einen Block hinzufügen. Das **Handle** folgt dem englischen Namen; daran unterscheiden [Templates](site.md#inhaltsblöcke-in-templates) die Typen.
4. Füge unter **Felder jedes Blocks** die Felder hinzu und ordne sie an, genau wie bei der Sammlung.
5. Wiederhole das für jeden Typ und wähle dann **Speichern**.

Typische Blocktypen sind ein Textblock mit einer Überschrift und einem Feld vom Typ **Formatierter Text**, eine Galerie mit einem Feld vom Typ **Bilder** und ein Zitat mit einem **Textbereich** und einem **Text**-Feld für den Autor.

- Ein Block kann jeden Typ enthalten, außer **Wiederholbare Gruppe**, **Inhaltsblöcke** und **Abschnitt**.
- Ein Blocktyp darf auch gar keine Felder haben. Ein solcher Block markiert nur eine Stelle, zum Beispiel als Trennlinie.
- Handles von Feldern müssen nur innerhalb ihres Blocktyps eindeutig sein. `type` kann kein Handle eines Feldes sein, weil ein Block unter diesem Namen seinen Typ speichert.
- Um die Reihenfolge zu ändern, in der die Typen angeboten werden, ziehe einen Blocktyp am Griff an seinem linken Rand.
- Das Handle eines Blocktyps lässt sich nach dem Speichern nicht mehr ändern.
- Schalte **Pflichtfeld** für das Feld ein, wenn jeder Eintrag mindestens einen Block braucht.

> [!WARNING]
> Wenn du einen Blocktyp entfernst, bleiben die Blöcke dieses Typs in ihren Einträgen, bis jemand den Eintrag erneut speichert. Die Website zeigt sie nicht mehr, das Eintragsformular kennzeichnet sie als **Unbekannter Block**, und beim Speichern des Eintrags werden sie endgültig entfernt.

## Felder nebeneinander anordnen

Standardmäßig nimmt jedes Feld die volle Breite des Formulars ein. Gib benachbarten Feldern eine kleinere **Breite**, und sie teilen sich eine Zeile: Zwei Felder mit 50 % stehen nebeneinander, ebenso drei mit 33 % oder eines mit 66 % neben einem mit 33 %. Ergeben die Breiten in einer Zeile zusammen mehr als 100 %, beginnt das nächste Feld eine neue Zeile.

Auf einem Smartphone oder in einem schmalen Fenster nimmt jedes Feld wieder die volle Breite ein.

Die Liste im Blueprint ist genauso angeordnet. So siehst du, welche Felder sich eine Zeile teilen, und jedes schmalere Feld zeigt seine Breite an. Ein Feld, dessen Einstellungen geöffnet sind, nimmt die ganze Zeile ein, solange du es bearbeitest. Ziehen funktioniert über Zeilen hinweg: Lege ein Feld neben einem anderen ab, um es in dessen Zeile zu setzen.

## Das Formular in Tabs aufteilen

Mit einem langen Formular arbeitet es sich leichter, wenn es in Tabs aufgeteilt ist, zum Beispiel **Inhalt** und **SEO**.

1. Wähle im Blueprint **Tab hinzufügen**. Die Felder, die du schon hast, bleiben auf dem ersten Tab, der jetzt **Inhalt** heißt.
2. Gib dem neuen Tab unter **Name des Tabs** einen Namen auf Englisch und optional auf Deutsch. Bei mehreren Tabs braucht jeder Tab einen englischen Namen.
3. Wähle einen Tab, um seine Felder zu sehen, und füge ihm wie gewohnt Felder hinzu.
4. Wähle **Speichern**.

Um ein Feld auf einen anderen Tab zu verschieben, öffne die Einstellungen des Feldes und wähle den Tab unter **Tab**. Um die Reihenfolge der Tabs zu ändern, wähle einen Tab und nutze die Pfeilschaltflächen neben seinem Namen. **Tab entfernen** entfernt den gewählten Tab und verschiebt seine Felder in den benachbarten Tab, es geht also kein Feld verloren. Ist nur noch ein Tab übrig, zeigt das Formular gar keine Tabs.

Ein roter Punkt an einem Tab bedeutet, dass eines seiner Felder ein Problem hat, das das Speichern des Blueprints verhindert.

## Die Reihenfolge der Felder ändern

Das Eintragsformular zeigt die Felder in der Reihenfolge der Liste.

1. Ziehe ein Feld am Griff an seinem linken Rand an die neue Stelle.
2. Wähle **Speichern**.

Mit der Tastatur gehst du mit <kbd>Tab</kbd> zum Griff, nimmst das Feld mit <kbd>Space</kbd> auf, bewegst es mit den Pfeiltasten und legst es mit <kbd>Space</kbd> wieder ab. <kbd>Esc</kbd> bricht ab.

Felder umzusortieren, zwischen Tabs zu verschieben oder ihre Breite zu ändern, verändert nie, was die Einträge enthalten.

## Ein Feld entfernen

1. Wähle das Papierkorb-Symbol rechts am Feld.
2. Wähle **Speichern**.

Das Feld verschwindet aus dem Eintragsformular. Jeder Eintrag behält den Wert des Feldes, bis er das nächste Mal gespeichert wird; dann wird der Wert endgültig verworfen. Bis dahin holt ein neues Feld mit demselben Handle und Typ die Werte zurück.

## Den Einträgen Seiten auf deiner Website geben

Öffne den Blueprint, trage unter **Adresse auf der Website** ein Muster wie `/blog/{slug}` ein und wähle **Speichern**. Jeder veröffentlichte Eintrag hat dann eine Seite unter dieser Adresse, wobei `{slug}` durch den Slug des Eintrags ersetzt wird. Lass das Feld leer, wenn die Einträge einer Sammlung keine eigenen Seiten brauchen. [Deine Website](site.md) erklärt Adressen und Templates.

Bei einer Adresse mit Ordner, zum Beispiel `/blog/{slug}`, kannst du außerdem **Übersichtsseite** einschalten. Deine Website listet dann die veröffentlichten Einträge der Sammlung unter `/blog` auf, die neuesten zuerst. Siehe [Die Einträge einer Sammlung auflisten](site.md#die-einträge-einer-sammlung-auflisten).

Ist **Feed** eingeschaltet, bietet deine Website die neuesten Einträge der Sammlung als Feed an, etwa `/blog/feed.xml`. Siehe [Feeds](search.md#feeds).

Ist **Einträge als Seitenbaum anordnen** eingeschaltet, kann eine Seite unter einer anderen liegen, wie in `/leistungen/design`, und Seiten behalten die Reihenfolge, die du ihnen gibst. Siehe [Seitenbaum](tree.md).

## Versionen führen und Freigaben verlangen

Im Blueprint speichert **Versionen und Entwürfe führen** Änderungen an Einträgen als Entwurf und behält ihren Verlauf, und **Freigabe-Workflow** lässt Einträge vor dem Veröffentlichen freigeben. Beides ist bei einer neuen Sammlung aus. Siehe [Versionen und Freigaben](versions.md).

## Eine Sammlung umbenennen

Öffne den Blueprint, ändere den **Name** auf Englisch oder Deutsch und wähle **Speichern**. Das Handle bleibt gleich.

## Eine Sammlung löschen

1. Öffne den Blueprint der Sammlung.
2. Wähle unten rechts **Sammlung löschen**.
3. Bestätige mit **Sammlung löschen**. Der Dialog nennt, wie viele Einträge entfernt werden.

> [!WARNING]
> Wenn du eine Sammlung löschst, werden auch alle ihre Einträge gelöscht, und zwar endgültig. Es gibt keinen Papierkorb, aus dem du sie wiederherstellen könntest.

## Sammlungen als Dateien

Jede Sammlung ist als YAML-Datei im Ordner `content/collections` deiner ferrotta-Installation gespeichert, benannt nach ihrem Handle. Der Admin schreibt diese Dateien; du kannst sie aber auch von Hand bearbeiten oder in einer Versionsverwaltung führen. Eine Änderung an einer Datei gilt, sobald das nächste Mal eine Seite im Admin lädt.

```yaml
title:
  en: Articles
  de: Artikel
route: /articles/{slug}
list: true
fields:
  - handle: summary
    type: textarea
    label:
      en: Summary
      de: Zusammenfassung
    instructions: One or two sentences for overview pages.
  - handle: body
    type: richtext
    required: true
  - handle: category
    type: select
    options:
      news:
        en: News
        de: Neuigkeiten
      guide: Guide
```

- Die Typen heißen `text`, `textarea`, `richtext`, `markdown`, `number`, `toggle`, `date` und `select`.
- Dazu kommen die Typen `entries`, `image`, `images`, `files`, `group`, `blocks` und `section`.
- `route` ist die [Adresse auf der Website](site.md#einer-sammlung-eine-adresse-geben) der Sammlung. Lass die Zeile weg, wenn die Sammlung keine Seiten hat.
- `feed: true` bietet die neuesten Einträge der Sammlung als [Feed](search.md#feeds) an. Es braucht eine `route`.
- `tree: true` ordnet die Einträge als [Seitenbaum](tree.md) an. Es braucht eine `route`.
- `list: true` schaltet die [Übersichtsseite](site.md#die-einträge-einer-sammlung-auflisten) im Ordner der Adresse ein, hier `/articles`. Dafür braucht es eine `route` mit Ordner.
- Ein Text wird entweder einmal für alle Sprachen geschrieben oder als je ein Text pro Sprache unter `en` und `de`.
- Die `width` eines Feldes ist eine Zahl: `25`, `33`, `50`, `66`, `75` oder `100`.
- Ein `entries`-Feld nennt seine `collection` und kann `max` setzen. Ein `group`-Feld führt die Felder seiner Zeilen unter `fields` auf und kann `max` setzen.
- Ein `blocks`-Feld führt seine Blocktypen unter `sets` auf und kann `max` setzen. Jeder Blocktyp hat ein `handle`, wahlweise ein `label` und seine `fields`:

  ```yaml
  - handle: content
    type: blocks
    sets:
      - handle: text
        label:
          en: Text
          de: Text
        fields:
          - handle: heading
            type: text
          - handle: body
            type: richtext
      - handle: divider
  ```

- Ein Formular mit mehreren Tabs hat `tabs` statt `fields`; jeder Tab hat einen `title` und eigene `fields`:

  ```yaml
  title: Articles
  tabs:
    - title: Content
      fields:
        - handle: subtitle
          type: text
          width: 50
        - handle: downloads
          type: group
          fields:
            - handle: label
              type: text
              required: true
    - title: SEO
      fields:
        - handle: related
          type: entries
          collection: articles
          max: 3
  ```

- Verwende im Dateinamen nur Buchstaben, Ziffern, Bindestriche und Unterstriche und lass ihn auf `.yaml` enden. Jede andere Datei im Ordner ignoriert ferrotta.
- Wenn du einen Blueprint im Admin speicherst, schreibt ferrotta die Datei neu. Kommentare darin gehen verloren.

Um deinen Inhaltsordner an einem anderen Ort abzulegen, setze `CONTENT_PATH` in deiner `.env`-Datei. Ein relativer Pfad beginnt im Ordner von ferrotta:

```ini
CONTENT_PATH=/var/www/my-site/content
```

Der Server muss in diesen Ordner schreiben dürfen, sonst schlägt das Anlegen und Speichern von Sammlungen im Admin fehl.

### Wo Uploads liegen

Bilder, die über ein Feld vom Typ **Bild** hochgeladen werden, landen im [Container](assets.md#container) **Assets**. Er legt seine Dateien in `storage/app/public/uploads` ab, ausgeliefert unter `/storage/uploads/`, sofern du das nicht geändert hast. Nimm diesen Ordner in deine Backups auf.

Wenn du ein Bild aus einem Eintrag entfernst, es ersetzt oder den Eintrag löschst, wird die Datei nicht gelöscht. Uploads durchsuchst, verwendest und löschst du unter [Assets](assets.md).

### Wenn eine Datei einen Fehler enthält

Ist eine Datei, die du von Hand bearbeitet hast, nicht gültig, zum Beispiel wegen eines unbekannten `type`, eines `select`-Feldes ohne `options` oder eines doppelt verwendeten Handles, zeigt ferrotta statt der Sammlung eine Fehlerseite. Auch die Liste unter **Sammlungen** zeigt den Fehler, bis die Datei korrigiert ist.

Der Fehler nennt die Datei und das Problem, zum Beispiel:

```text
`content/collections/articles.yaml` isn't a valid collection: the select field `category` needs `options`
```

ferrotta schreibt diese Meldung in sein Log. Solange in `.env` `APP_DEBUG=true` gesetzt ist, zeigt sie auch die Fehlerseite im Browser.

## Was noch nicht möglich ist

- Ein Feld vom Typ **Bilder** oder **Dateien**, das nur bestimmte Dateiarten annimmt, etwa nur PDFs, oder in einen Container deiner Wahl hochlädt.
- Gruppen oder Inhaltsblöcke innerhalb von Gruppen oder Blöcken sowie das Ziehen eines Feldes auf einen anderen Tab, statt den Tab in seinen Einstellungen zu wählen.
- Einen Blocktyp in ein anderes Feld oder eine andere Sammlung kopieren sowie Blöcke, die sich mehrere Sammlungen teilen.
- Das Handle einer Sammlung, das Handle eines gespeicherten Feldes oder den Typ eines Feldes zu ändern.
- Ein **Link**, der zu Einträgen mehrerer Sammlungen führt, ein Feld vom Typ **Farbe** mit einer festen Palette zur Auswahl, ein Datum zusammen mit einer Uhrzeit in einem Feld und das Umsortieren der Punkte einer **Liste** oder der Zeilen einer **Tabelle** durch Ziehen.
