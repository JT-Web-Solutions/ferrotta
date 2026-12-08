# Suchmaschinen

ferrotta sagt Suchmaschinen und sozialen Netzwerken, worum es auf jeder Seite deiner Website geht. Das meiste geschieht, ohne dass du etwas tun musst. Diese Seite zeigt, was deine Seiten über sich sagen und wie du es für einen einzelnen Eintrag änderst.

## Was jede Seite über sich sagt

Das Layout, das ferrotta mitbringt, schreibt Folgendes in den Kopf jeder Seite:

| Was | Wofür es da ist |
| --- | --- |
| Titel und Beschreibung | Was ein Suchergebnis zeigt. Siehe [Festlegen, was Suchmaschinen sehen](globals.md#festlegen-was-suchmaschinen-sehen) |
| Die eine Adresse der Seite (`rel="canonical"`) | Suchmaschinen zählen eine Seite einmal, auch wenn ein Link etwas wie `?utm_source=…` an ihre Adresse gehängt hat. Jeder Teil einer Liste, etwa `/blog?page=2`, hat seine eigene Adresse |
| Angaben für Open Graph und X-Karten | Titel, Beschreibung, Bild, Adresse und Sprache, die soziale Netzwerke und Messenger zu einem geteilten Link zeigen. Zum Bild gehören seine Größe und seine Beschreibung aus **Assets** |
| Strukturierte Daten (JSON-LD) | Beschreiben die Website mit ihrer Suche, die Seite selbst und den Weg von der Startseite zu ihr. So kann eine Suchmaschine mehr zeigen als einen Titel und einen Text. Einträge einer Sammlung mit Liste oder Feed werden als Artikel beschrieben, mit dem Datum der Veröffentlichung und der letzten Änderung, alles andere als Webseite |
| Betreiber der Website | Sind unter **Globals** ein Name oder ein Logo gesetzt, nennen die strukturierten Daten die Organisation hinter der Website, ihre Profile anderswo und den Herausgeber jedes Artikels |
| Icon und Bestätigungscodes | Das Icon für Browser-Tabs und Suchergebnisse und die Codes, die Google und Bing beweisen, dass die Website dir gehört, sobald du sie unter **Globals** setzt |
| Andere Sprachen (`hreflang`) | Wo derselbe Eintrag auf deinen anderen [Websites](websites.md) steht |

Adressen werden mit `APP_URL` aus `.env` geschrieben. Trage dort die Adresse ein, die deine Besucher verwenden, etwa `https://example.com`.

Eine Seite, die vor Suchmaschinen verborgen ist, sagt das und lässt die strukturierten Daten weg.

Wenn du `resources/views/site/layout.html` durch ein eigenes Layout ersetzt hast, findest du unter [Suchmaschinen-Einstellungen in Templates](globals.md#suchmaschinen-einstellungen-in-templates) die Werte, die du ausgeben kannst.

## Festlegen, was Suchmaschinen von einem Eintrag sehen

Jeder Eintrag einer Sammlung mit Adresse hat neben seinen Feldern den Tab **SEO**:

1. Öffne den Eintrag und wähle **SEO**.
2. Fülle aus, was diese Seite anders sagen soll als der Rest der Website:

    | Feld | Was es bewirkt |
    | --- | --- |
    | **Titel für Suchmaschinen** | Ersetzt den Titel des Eintrags in Suchergebnissen und im Browser-Tab. Der Name der Website folgt darauf |
    | **Beschreibung** | Ein bis zwei Sätze, die in Suchergebnissen unter dem Titel stehen. Bleibt das Feld leer, gilt die Beschreibung der Website |
    | **Bild für geteilte Links** | Das Bild, das soziale Netzwerke und Messenger zu dieser Seite zeigen. Am besten eignen sich 1200 × 630 Pixel. Bleibt das Feld leer, gilt das Bild der Website |
    | **Vor Suchmaschinen verbergen** | Bittet Suchmaschinen, diese Seite nicht aufzuführen, und lässt sie in der Sitemap, der Suche der Website und in Feeds weg |

3. Wähle **Speichern**.

Die Werte für die ganze Website legst du unter **Globals**, **Suchmaschinen** fest; siehe [Globals](globals.md#festlegen-was-suchmaschinen-sehen).

Sammlungen ohne Adresse haben keinen Tab **SEO**, denn ihre Einträge haben keine Seiten.

Die [API](api.md) liefert diese Werte mit den übrigen Feldern eines Eintrags, unter `meta_title`, `meta_description`, `og_image` und `noindex`. Ein [CSV-Import](import.md) kann sie über Spalten mit diesen Namen füllen.

### Die Vorschau des Suchergebnisses

Über den Feldern zeigt **Vorschau des Suchergebnisses** ungefähr, wie eine Suchmaschine die Seite aufführt: ihre Adresse, ihren Titel mit dem Namen der Website und ihre Beschreibung. Sie ändert sich, während du tippst.

Darunter zählt ferrotta die Zeichen. Suchmaschinen zeigen etwa 60 Zeichen eines Titels und etwa 160 einer Beschreibung und schneiden ab, was länger ist. Die Zahl wird bernsteinfarben, wenn ein Text länger ist. Speichern kannst du ihn trotzdem.

Suchmaschinen entscheiden selbst, was sie zeigen. Sie kürzen einen Text gelegentlich oder wählen eine andere Stelle der Seite aus.

### Sammlungen, die diese Felder schon hatten

Bevor es den Tab **SEO** gab, brauchte eine Sammlung in ihrem Blueprint Felder mit den Handles `meta_title`, `meta_description`, `og_image` oder `noindex`. Eine Sammlung, die noch eines hat, behält es dort, wo du es hingelegt hast, mit deiner Beschriftung, und der Tab **SEO** zeigt nur die übrigen. Um ein Feld in den Tab **SEO** zu verlegen, entferne es aus dem Blueprint.

> [!WARNING]
> Entfernst du ein Feld aus dem Blueprint, bleiben seine Werte in den Einträgen, und der Tab **SEO** übernimmt sie, sofern der Typ passt: ein Text für Titel und Beschreibung, ein Bild und ein Schalter.

## Bilder ohne Beschreibung finden

Die Beschreibung eines Bildes ist sein Alternativtext auf der Website. Besucher, die das Bild nicht sehen können, bekommen sie vorgelesen, und Suchmaschinen verstehen das Bild mit ihrer Hilfe.

1. Wähle **Assets**.
2. Wähle **Bilder ohne Alternativtext** über der Liste. Die Zahl sagt, wie viele es in diesem Container sind.
3. Öffne ein Bild, fülle **Beschreibung des Bildes** aus und wähle **Speichern**. Siehe [Eine Datei umbenennen und ein Bild beschreiben](assets.md#eine-datei-umbenennen-und-ein-bild-beschreiben).

Die Liste zeigt die Bilder aller Ordner. Wähle den Filter erneut, um zu den Ordnern zurückzukehren. Er erscheint nicht, wenn jedes Bild eine Beschreibung hat.

## Adressen finden, die ins Leere führen

Ein Link auf eine Seite, die es nicht mehr gibt, kostet dich Besucher, und Suchmaschinen folgen ihm irgendwann nicht mehr. ferrotta merkt sich jede Adresse, die Besucher aufgerufen haben und für die es weder eine Seite noch eine Weiterleitung gibt. Unter [Adressen, die ins Leere führen](redirects.md#adressen-die-ins-leere-führen) steht, wie du sie an eine passende Stelle schickst.

## Bilder, die schnell laden

Schnelle Seiten stehen in Suchergebnissen weiter oben, und Bilder sind meist der schwerste Teil einer Seite. Die Funktion `picture()` der Templates schreibt ein Bild so, dass der Browser jedes Besuchers eine Kopie lädt, die zu seinem Bildschirm passt: in WebP, mit ihrer Größe, damit die Seite nicht springt, und erst, wenn der Besucher in ihre Nähe scrollt. Siehe [Die richtige Größe für jeden Bildschirm](site.md#die-richtige-größe-für-jeden-bildschirm).

Setze für das große Bild oben auf einer Seite `loading="eager"`. Der Browser holt es dann vor allem anderen.

## Was noch nicht möglich ist

- Andere Arten strukturierter Daten, etwa Produkte, Veranstaltungen, Rezepte oder Fragen und Antworten. Ein Template kann sein eigenes `<script type="application/ld+json">` schreiben.
- Bilder in AVIF.
- Scripts für Werbung oder ein Tag-Manager. Füge sie in dein Layout ein. Matomo, Fathom Analytics und Google Analytics richtest du unter [Tracking und Einwilligung](tracking.md) ein.
- Bewertungen oder Ratschläge zu einem Text, etwa die Prüfung auf ein Stichwort.
- Sehen, wie ein geteilter Link in einem sozialen Netzwerk aussieht.
- Ein eigener Titel und eine eigene Beschreibung für soziale Netzwerke.
- Seiten, die nur Suchmaschinen nicht aufführen, die Suche der Website und Feeds aber schon: **Vor Suchmaschinen verbergen** lässt eine Seite überall weg.
- Eine Adresse für Suchmaschinen, die von der eigenen Adresse der Seite abweicht.
