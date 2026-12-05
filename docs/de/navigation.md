# Navigation

Ein Menü ist eine Liste von Links, die deine Website auf ihren Seiten zeigt, zum Beispiel das Hauptmenü oben oder die Links im Fußbereich. Unter **Navigation** in der Seitenleiste legst du Menüs an, füllst sie mit Menüpunkten und bringst die Menüpunkte in die richtige Reihenfolge.

> [!NOTE]
> Was du hier tun kannst, hängt von deiner Rolle ab. Die Punkte eines Menüs anordnen braucht das Recht **Menüs bearbeiten**, Menüs anlegen und löschen das Recht **Menüs anlegen und löschen**. Die mitgelieferte Rolle Redakteur hat das erste; siehe [Rollen](users.md#rollen).

## Deine Menüs ansehen

Wähle in der Seitenleiste **Navigation**. Die Liste zeigt zu jedem Menü **Name**, **Handle** und die Zahl der **Menüpunkte**. Wähle den Namen eines Menüs oder **Bearbeiten**, um es zu öffnen.

## Ein Menü anlegen

1. Wähle in der Seitenleiste **Navigation** und dann **Neues Menü**.
2. Trage unter **Name** einen Namen auf Englisch ein, und auf Deutsch, wenn du den Admin auf Deutsch verwendest.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem englischen Namen vor.
4. Wähle **Menü anlegen**. Die Meldung **Das Menü wurde angelegt. Füge jetzt die Menüpunkte hinzu.** bestätigt es, und das Menü öffnet sich.

Das Handle ist der Name des Menüs in [Templates](#ein-menü-auf-deiner-website-anzeigen). Es darf Kleinbuchstaben, Ziffern und Unterstriche enthalten, beginnt mit einem Buchstaben und lässt sich später nicht mehr ändern.

> [!TIP]
> Gib deinem ersten Menü das Handle `main`. Das mitgelieferte Layout von ferrotta zeigt das Menü namens `main` oben auf jeder Seite, sodass es ganz ohne Arbeit an den Templates auf deiner Website erscheint. Ein Menü namens `footer` erscheint genauso, klein am Ende jeder Seite, neben dem Jahr und dem Namen deiner Website.

## Menüpunkte hinzufügen

Ein Menüpunkt ist eine Zeile des Menüs. Öffne das Menü und suche unter der Liste nach **Menüpunkt hinzufügen**.

### Ein Link zu einem Eintrag

1. Wähle die Sammlung, zu der der Eintrag gehört.
2. Wähle das Suchfeld daneben. Es listet die Einträge der Sammlung auf; tippe, um sie nach Titel einzugrenzen.
3. Wähle den Eintrag. Er wird am Ende des Menüs hinzugefügt.

Der Menüpunkt zeigt den Titel des Eintrags und führt zur Seite des Eintrags. Beides bleibt aktuell: Benennst du den Eintrag um oder änderst seinen Slug, zieht das Menü mit.

Um einen anderen Text zu zeigen, wähle den Menüpunkt, um ihn zu öffnen, und fülle **Text im Menü** aus. Lass das Feld leer, um zum Titel des Eintrags zurückzukehren.

### Ein Link zur Übersichtsseite einer Sammlung

Eine Sammlung mit einer [Übersichtsseite](site.md#die-einträge-einer-sammlung-auflisten), zum Beispiel ein Blog unter `/blog`, lässt sich als Ganzes verlinken.

1. Wähle die Sammlung.
2. Wähle das Suchfeld daneben. Die erste Zeile der Liste lautet **Übersichtsseite von** der Sammlung, zusammen mit der Adresse der Seite.
3. Wähle diese Zeile. Der Menüpunkt wird am Ende des Menüs hinzugefügt.

Der Menüpunkt zeigt den Namen der Sammlung und führt zu ihrer Übersichtsseite. Beides zieht mit, wenn du die Sammlung umbenennst oder ihre Adresse änderst. Um einen anderen Text zu zeigen, öffne den Menüpunkt und fülle **Text im Menü** aus.

Die Zeile wird nur für Sammlungen angeboten, deren Übersichtsseite eingeschaltet ist.

### Ein Link zu einer beliebigen Adresse

1. Wähle **Link**. Am Ende des Menüs öffnet sich ein neuer Menüpunkt.
2. Gib den **Text** ein, den Besucher sehen.
3. Gib die **Adresse** ein: eine Seite deiner Website wie `/contact` oder eine vollständige Adresse, die mit `https://`, `mailto:` oder `tel:` beginnt.

### Einen Menüpunkt in einem neuen Tab öffnen

Wähle den Menüpunkt, um ihn zu öffnen, und schalte **In neuem Tab öffnen** ein. Bei Besuchern bleibt deine Website dann geöffnet, während sie dem Link folgen. Das passt gut zu Links auf andere Websites. Jeder Menüpunkt hat diesen Schalter, ob er nun zu einem Eintrag oder zu einer Adresse führt.

## Menüpunkte anordnen

Ziehe einen Menüpunkt am Griff an seiner linken Seite, um ihn nach oben oder unten zu verschieben.

Um einen Menüpunkt **unter** einen anderen zu setzen, als zweite Ebene, ziehe ihn nach rechts, während er unter diesem Menüpunkt liegt. Ziehe ihn zurück nach links, um ihn wieder auf die oberste Ebene zu holen. Die beiden Schaltflächen rechts an jedem Menüpunkt bewirken dasselbe ohne Ziehen: **Unter den Punkt darüber setzen** und **Zurück auf die oberste Ebene**.

- Ein Menü hat zwei Ebenen. Ein Menüpunkt, unter dem selbst Menüpunkte liegen, kann nicht unter einen anderen gesetzt werden.
- Verschiebst du einen Menüpunkt, wandern die Menüpunkte darunter mit.
- Entfernst du einen Menüpunkt, rücken die Menüpunkte darunter auf die oberste Ebene.

Mit der Tastatur setzt du den Fokus auf den Griff eines Menüpunkts, drückst <kbd>Space</kbd>, verschiebst den Menüpunkt mit den Pfeiltasten und drückst erneut <kbd>Space</kbd>, um ihn abzulegen.

Wähle **Speichern** oder drücke <kbd>Strg</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> auf dem Mac), wenn du fertig bist. Auf deiner Website ändert sich nichts, bevor du speicherst.

## Menüpunkte, die Besucher nicht sehen

Ein Link zu einem Eintrag erscheint nur auf deiner Website, solange der Eintrag dort eine Seite hat, und ein Link zu einer Übersichtsseite nur, solange die Sammlung eine hat. Der Editor kennzeichnet die Menüpunkte, die gerade verborgen sind:

| Kennzeichnung | Was sie bedeutet | Was zu tun ist |
| --- | --- | --- |
| **Nicht veröffentlicht** | Der Eintrag ist ein Entwurf oder geplant. Der Menüpunkt erscheint von selbst, sobald der Eintrag veröffentlicht ist | Veröffentliche den Eintrag oder warte auf sein Datum |
| **Keine Seite** | Die Sammlung des Eintrags hat keine Adresse auf der Website | [Gib der Sammlung eine Adresse](site.md#einer-sammlung-eine-adresse-geben) |
| **Eintrag gelöscht** | Den Eintrag gibt es nicht mehr | Entferne den Menüpunkt. ferrotta verlangt das beim Speichern |
| **Keine Übersichtsseite** | Die Übersichtsseite der Sammlung ist ausgeschaltet, oder ihre Adresse hat keinen Ordner mehr | [Schalte die Übersichtsseite ein](site.md#die-einträge-einer-sammlung-auflisten) |
| **Sammlung gelöscht** | Die Sammlung gibt es nicht mehr | Entferne den Menüpunkt. ferrotta verlangt das beim Speichern |

Menüpunkte unter einem verborgenen Menüpunkt sind zusammen mit ihm verborgen.

## Einen Menüpunkt entfernen

Wähle das Papierkorb-Symbol rechts am Menüpunkt und dann **Speichern**.

## Ein Menü umbenennen oder löschen

Um ein Menü umzubenennen, öffne es, ändere den Namen unter **Name** und wähle **Speichern**. Das Handle bleibt gleich.

Um es zu löschen, öffne es, wähle unten rechts **Menü löschen** und bestätige. Die Einträge, zu denen seine Menüpunkte führen, bleiben unverändert.

> [!WARNING]
> Ein gelöschtes Menü ist endgültig weg. Ein Template, das es noch abruft, zeigt an seiner Stelle nichts.

## Ein eigenes Menü für eine Website

Mit mehr als einer [Website](websites.md) zeigt jede Website die Menüs der Standard-Website. Ein Link zu einem Eintrag führt zur Fassung dieses Eintrags auf der Website und entfällt, wo die Website keine hat; der Name einer Sammlung erscheint in der Sprache der Website.

Um einer Website andere Menüpunkte oder Texte in ihrer Sprache zu geben:

1. Wähle oben im Admin die Website und öffne das Menü. Ein Hinweis über den Menüpunkten sagt, ob die Website das Menü der Standard-Website zeigt oder ein eigenes hat.
2. Ändere die Menüpunkte und wähle **Speichern**. Von nun an hat die Website ein eigenes Menü, und Änderungen am Menü der Standard-Website kommen dort nicht mehr an.

Wenn du hier einen Link zu einem Eintrag hinzufügst, bietet die Suche die Einträge der Website an, auf der du gerade bist.

Um zurückzugehen, wähle **Wieder das Menü der Standard-Website verwenden**. Die eigenen Menüpunkte der Website werden verworfen. Name und Handle eines Menüs sind auf jeder Website dieselben.

## Ein Menü auf deiner Website anzeigen

Jedes Seiten-Template erhält alle Menüs unter `nav`, nach Handle geordnet. Das Menü mit dem Handle `social` ist `nav.social`:

```html
{% if nav.social is defined %}
    <ul>
        {% for item in nav.social %}
            <li>
                <a href="{{ item.url }}"{% if item.active %} aria-current="page"{% endif %}>{{ item.title }}</a>
            </li>
        {% endfor %}
    </ul>
{% endif %}
```

Behalte das `{% if nav.social is defined %}` darum herum bei. Ohne es bricht die Seite mit einem Fehler ab, wenn es das Menü nicht gibt, zum Beispiel nachdem es gelöscht wurde.

Jeder Menüpunkt hat:

| Name | Was er enthält |
| --- | --- |
| `item.title` | Den Text des Menüpunkts |
| `item.url` | Wohin er führt |
| `item.active` | `true`, wenn er zur gerade angezeigten Seite führt |
| `item.open` | `true`, wenn einer der Menüpunkte darunter zur gerade angezeigten Seite führt |
| `item.external` | `true`, wenn die Adresse mit `http://` oder `https://` beginnt |
| `item.new_tab` | `true`, wenn **In neuem Tab öffnen** für den Menüpunkt eingeschaltet ist |
| `item.children` | Die Menüpunkte darunter, jeweils mit denselben Werten. Leer bei einem Menüpunkt der zweiten Ebene |

`resources/views/site/layout.html` zeigt `nav.main` auf diese Weise, einschließlich der zweiten Ebene, die sich öffnet, wenn der Zeiger oder der Tastaturfokus auf dem übergeordneten Menüpunkt liegt. Gestaltet ist es mit Tailwind-CSS-Klassen direkt im Template. `nav.footer` zeigt das Layout in der Fußzeile als eine Reihe von Links, in der die Menüpunkte der zweiten Ebene auf ihren übergeordneten folgen. Wie Templates funktionieren, erklärt [Deine Website](site.md#das-aussehen-einer-seite-ändern).

## Menüs als Dateien

Jedes Menü wird als YAML-Datei im Ordner `content/navigation` deiner ferrotta-Installation gespeichert, benannt nach seinem Handle. Der Admin schreibt diese Dateien, du kannst sie aber auch von Hand bearbeiten oder in einer Versionsverwaltung führen.

```yaml
title:
  en: Main menu
  de: Hauptmenü
items:
  - entry: 3
  - entry: 7
    title: About
    children:
      - entry: 12
  - collection: articles
  - title: GitHub
    url: https://github.com
    new_tab: true
```

- Ein Menüpunkt hat genau eines von dreien: `entry`, die Nummer des Eintrags; `collection`, das Handle einer Sammlung, zu deren Übersichtsseite er führt; oder `url` zusammen mit `title`.
- Die Nummer eines Eintrags findest du in der Adresse seiner Seite im Admin: `/admin/collections/pages/entries/7/edit`.
- `new_tab: true` öffnet den Menüpunkt in einem neuen Tab. Lass es sonst weg.
- `children` enthält die zweite Ebene. Menüpunkte dort können keine eigenen `children` haben.

Enthält eine Datei einen Fehler, zeigen der Admin und die Seiten deiner Website eine Fehlerseite, statt zu laden, und im Log von ferrotta steht, welche Datei betroffen ist und was nicht stimmt.

## Was noch nicht möglich ist

- Mehr als zwei Ebenen.
- Menüs, die sich selbst füllen, zum Beispiel mit allen Einträgen einer Sammlung.
- Ein Text pro Sprache für einen einzelnen Menüpunkt. Gib stattdessen der [Website ein eigenes Menü](#ein-eigenes-menü-für-eine-website).
- Einem Menüpunkt im Admin eine eigene CSS-Klasse geben. Ein Template kann eine ergänzen, zum Beispiel für Menüpunkte, bei denen `item.external` den Wert `true` hat.
- Ein Menü auf der „Nicht gefunden“-Seite und auf der Willkommensseite, die die Templates deiner Website nicht verwenden.
