# Einträge importieren

Um Inhalte aus einem anderen System oder einer Tabelle nach ferrotta zu bringen, importiere eine CSV-Datei in eine [Sammlung](collections.md). Aus jeder Zeile der Datei wird ein [Eintrag](entries.md).

Du brauchst das Recht, die Einträge der Sammlung zu bearbeiten; siehe [Benutzer](users.md#was-eine-rolle-erlauben-kann).

## Die Datei vorbereiten

Lege zuerst die Sammlung und ihre Felder an, denn eine Datei kann nur Felder füllen, die es gibt.

Die erste Zeile der Datei nennt die Spalten. Jede weitere Zeile ist ein Eintrag:

```csv
title,slug,published,summary,featured
Brot backen,,ja,"Mehl, Wasser und Zeit",1
Sauerteig,starter,,Langsam und sauer,
```

| Spalte | Was sie enthält |
| --- | --- |
| `title` | Den Titel des Eintrags. Das ist die einzige Spalte, die eine Datei haben muss. |
| `slug` | Den Slug des Eintrags. Bleibt er leer oder fehlt die Spalte, bildet ferrotta ihn aus dem Titel. |
| `published` | `yes`, `true`, `1`, `x` oder `ja` veröffentlicht den Eintrag. Alles andere, oder keine solche Spalte, macht ihn zum Entwurf. |
| Das Handle eines Feldes | Den Wert des Feldes. Die Handles findest du auf der Blueprint-Seite der Sammlung, und die Import-Seite listet sie auf. |

Die Spalten können in beliebiger Reihenfolge stehen, und du kannst weglassen, was du nicht brauchst. Ein Feld ohne Spalte bleibt leer.

Speichere die Datei als CSV in UTF-8. Wähle in Excel beim Speichern **CSV UTF-8**. Werte sind durch Kommas getrennt oder, wie bei Tabellenprogrammen auf Deutsch üblich, durch Semikolons; ferrotta erkennt, was zutrifft. Setze einen Wert, der das Trennzeichen, einen Zeilenumbruch oder Anführungszeichen enthält, in doppelte Anführungszeichen.

### Was ein Feld annimmt

| Feldtyp | Was in der Zelle steht |
| --- | --- |
| Text, Textbereich, Markdown | Der Text. |
| Formatierter Text | HTML, zum Beispiel `<p>Hallo</p>`. |
| Zahl | Eine Zahl, mit Dezimalpunkt oder -komma. |
| Schalter | `1` oder `true` für an; leer, `0` oder `false` für aus. |
| Datum | Ein Datum als `2026-10-05`. |
| Auswahl | Der Wert der Option, nicht ihre Beschriftung. |
| Einträge, Begriffe, Benutzer, Bilder, Dateien | Die IDs dessen, was das Feld verknüpft, getrennt durch `|`, zum Beispiel `12|15`. |
| Liste, Checkboxen | Die Texte oder die Werte der Optionen, getrennt durch `|`. |
| Link | Eine Adresse, oder `entry::12` und `asset::7` für einen Eintrag und eine Datei. |
| Farbe, Uhrzeit | Der Wert, wie ferrotta ihn speichert, etwa `#1a73e8` und `18:30`. |
| Wiederholbare Gruppe, Inhaltsblöcke, Tabelle | Die Zeilen als JSON, so wie ferrotta sie speichert. |

## Die Datei importieren

1. Öffne die Einträge der Sammlung und wähle **Importieren**.
2. Wähle unter **CSV-Datei** deine Datei.
3. Wähle **Einträge importieren**.

ferrotta prüft jede Zeile nach denselben Regeln wie das Eintragsformular: Pflichtfelder, die Art des Werts, die jedes Feld annimmt, und dass jeder Slug frei ist. Nur wenn jede Zeile besteht, werden die Einträge angelegt, auf der [Website](websites.md), an der du gerade arbeitest. Danach siehst du sie in der Liste.

Ein veröffentlichter Eintrag ist sofort live. In einer Sammlung mit einem [Freigabe-Workflow](versions.md) wartet ein Eintrag, dessen `published` Ja sagt, auf die Freigabe, so wie nach **Zur Freigabe einreichen**.

## Wenn die Datei Probleme hat

Ist irgendetwas falsch, wird nichts importiert, und ferrotta listet jedes Problem mit seiner Zeile in der Datei und seiner Spalte auf. Korrigiere die Datei und lade sie noch einmal hoch. Weil nichts angelegt wurde, bleibt nie eine halbe Datei zurück.

Häufige Probleme:

- **Die Sammlung hat kein Feld mit diesem Namen**: Der Name einer Spalte ist weder `title`, `slug` oder `published` noch das Handle eines Feldes. Benenne die Spalte um oder lösche sie.
- **Ein Slug, der vergeben ist**: Ein Eintrag der Sammlung oder eine frühere Zeile der Datei hat diesen Slug schon. Gib der Zeile einen eigenen Slug.
- **Die Datei ist nicht als UTF-8 gespeichert**: Exportiere sie noch einmal als **CSV UTF-8**.

## Grenzen

Eine Datei kann bis zu 5 MB groß sein und bis zu 2.000 Zeilen haben. Teile eine größere in mehrere Dateien auf.

## Was noch nicht geht

- Einträge aktualisieren, die es schon gibt. Ein Import legt nur Einträge an; dieselbe Datei zweimal zu importieren scheitert, weil die Slugs vergeben sind.
- Dateien anderer Systeme direkt importieren, etwa die Markdown-Dateien von Statamic oder einen WordPress-Export. Wandle sie vorher in CSV um.
- Andere Formate importieren, etwa JSON- oder Excel-Dateien.
- Bilder und Dateien mit einem Import hochladen. Lade sie zuerst unter [Assets](assets.md) hoch und trage ihre IDs in die Datei ein.
- Das Veröffentlichungsdatum oder das Template eines Eintrags setzen oder in mehrere Websites zugleich importieren.
- Begriffe, Benutzer, Weiterleitungen oder Formular-Einsendungen importieren.
- Einträge exportieren.
