# Websites

Eine Website ist eine Fassung deiner Website mit eigenen Inhalten, etwa eine pro Sprache. Alle Websites teilen sich deine Sammlungen, deren Felder und deine Templates. Diese Seite erklärt, wie du eine Website hinzufügst, wie du Einträge auf sie bringst und wie ihre Seiten zu ihren Adressen kommen.

Jede Installation hat eine Website, die **Standard**-Website. Solange sie die einzige ist, ist im Admin von Websites nichts zu sehen.

> [!NOTE]
> Websites werden unter **Einstellungen** verwaltet. Der Bereich steht Administratoren offen und Rollen mit dem Recht **Einstellungen**; siehe [Rollen](users.md#rollen).

## Wie Websites funktionieren

- Ein Eintrag gehört zu einer Website. Auf einer anderen Website erscheint er erst, nachdem du ihn für diese Website angelegt hast; von selbst taucht dort nichts auf.
- Ein Eintrag, der aus einem Eintrag der Standard-Website angelegt wurde, übernimmt dessen Werte. Du änderst nur die Felder, die abweichen sollen, etwa die übersetzten Texte. Alles andere folgt der Standard-Website, auch wenn sie sich später ändert.
- Titel, Slug, Veröffentlichung und Template gehören immer dem Eintrag selbst. Ein neuer Eintrag für eine Website beginnt als Entwurf, damit nichts Unübersetztes versehentlich live geht.
- [Global-Werte](globals.md#unterschiedliche-werte-pro-website) funktionieren genauso: Eine Website übernimmt die Werte der Standard-Website und ändert einzelne. Ein [Menü](navigation.md#ein-eigenes-menü-für-eine-website) wird geteilt, bis eine Website ihr eigenes bekommt.
- Bilder und Dateien werden geteilt. Ein Asset hat eine Beschreibung für alle Websites.

## Eine Website hinzufügen

1. Wähle **Einstellungen** in der Seitenleiste, dann **Websites**, dann **Website hinzufügen**.
2. Gib einen **Namen** ein, etwa `English`. Der Admin verwendet ihn überall, wo du zwischen Websites wählst.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem Namen vor. Es darf Kleinbuchstaben, Ziffern und Unterstriche enthalten und lässt sich später nicht ändern.
4. Gib die **Sprache** als Sprachkürzel ein, etwa `en`, `de` oder `en-GB`. Es sagt Browsern und Suchmaschinen, in welcher Sprache die Seiten sind.
5. Gib die **Adresse** ein; siehe [Adressen](#adressen).
6. Wähle **Website hinzufügen**.

Die neue Website hat noch keine Einträge. Ihre Adressen antworten mit „Seite nicht gefunden“, bis du Einträge für sie veröffentlichst.

### Adressen

Die Adresse einer Website ist das, womit die Adressen all ihrer Seiten beginnen:

| Adresse | Was sie bedeutet | Die Seite eines Eintrags |
| --- | --- | --- |
| `/en` | Ein Ordner deiner Website | `https://example.com/en/blog/hello` |
| `https://example.fr` | Eine eigene Domain | `https://example.fr/blog/hello` |
| `https://example.com/fr` | Ein Ordner nur einer Domain | `https://example.com/fr/blog/hello` |

- Ein Pfad darf Kleinbuchstaben, Ziffern, Bindestriche und Unterstriche enthalten. `/admin`, `/img`, `/storage`, `/build` und `/locale` sind von ferrotta selbst belegt.
- Für eine eigene Domain muss die Domain auf deinen Server zeigen, so wie deine Hauptdomain. Das richtet ferrotta nicht ein.
- Die Standard-Website hat keine Adresse zum Eintragen: Sie beantwortet jede Adresse, die keine andere Website beantwortet.

### Die Standard-Website ändern

Wähle **Einstellungen**, dann **Websites**, dann die mit **Standard** markierte Website. Du kannst ihren Namen und ihre Sprache ändern. Bis dahin ist ihre Sprache die [bei der Installation gewählte](installation.md#die-sprache-wählen), oder `SITE_LOCALE` in `.env`, wenn dort keine gewählt wurde, und ihr Name kommt aus `APP_NAME`.

## Zwischen Websites wechseln

Sobald es zwei Websites gibt, erscheint oben im Admin neben dem Sprachmenü ein Menü mit dem Namen der aktuellen Website. Wähle dort eine andere Website, und die Listen der Einträge zeigen die Einträge dieser Website. Neue Einträge werden für die Website angelegt, auf der du gerade bist.

Ab zehn Websites hat das Menü ein Suchfeld. Tippe einen Teil von Name, Handle, Sprache oder Adresse einer Website; <kbd>Enter</kbd> wählt die Website, wenn nur noch eine übrig ist.

Du siehst die Websites, an denen deine Rolle arbeitet; siehe [Eine Rolle auf Websites beschränken](users.md#eine-rolle-auf-websites-beschränken). Bleibt nur eine Website, ist das Menü ausgeblendet.

Die Sprache des Admins selbst ist davon unabhängig: Du kannst an der französischen Website arbeiten und den Admin auf Deutsch nutzen.

## Einen Eintrag auf eine andere Website bringen

Es gibt zwei Wege, und beide führen zum selben Ergebnis:

- **Aus der Liste:** Wechsle zur Website und öffne eine Sammlung. Unter ihren Einträgen listet **Noch nicht auf „…“** die Einträge der Standard-Website auf, die die Website nicht hat. Wähle **Anlegen** neben einem davon.
- **Aus dem Eintrag:** Öffne einen Eintrag der Standard-Website. Der Kasten **Websites** rechts zeigt jede Website; wähle **Anlegen** neben der gewünschten.

ferrotta legt einen Entwurf mit Titel und Slug des Originals an und öffnet ihn. Über den Kasten **Websites** springst du mit **Öffnen** zwischen den Fassungen eines Eintrags.

### Ändern, was abweichen soll

In einem so angelegten Eintrag sagt jedes Feld, woher sein Wert kommt:

| Unter dem Feld | Was es bedeutet |
| --- | --- |
| **Von der Standard-Website übernommen.** | Das Feld zeigt den Wert der Standard-Website und lässt sich nicht bearbeiten. Wähle **Anpassen**, um ihm einen eigenen Wert zu geben, ausgehend von dem angezeigten |
| **Hat auf dieser Website einen eigenen Wert.** | Das Feld behält, was du hier einträgst, was auch immer auf der Standard-Website geschieht. Wähle **Wieder übernehmen**, um den Wert zu verwerfen und wieder der Standard-Website zu folgen |

1. Ändere den **Titel** und, wenn du magst, rechts den **Slug**.
2. Wähle **Anpassen** unter jedem Feld, das du übersetzen möchtest, und gib den Text ein.
3. Schalte **Veröffentlicht** ein und wähle **Speichern**.

Ein Pflichtfeld darf übernommen bleiben, solange die Standard-Website einen Wert dafür hat.

### Einträge nur für eine Website

Wähle **Neuer Eintrag**, während du auf einer anderen Website als der Standard-Website bist, und der Eintrag existiert nur auf dieser Website. Er übernimmt nichts und lässt sich nicht auf andere Websites bringen.

## Einträge und Websites löschen

- Das Löschen eines Eintrags einer anderen Website entfernt nur diese Fassung.
- Das Löschen eines Eintrags der Standard-Website lässt die Fassungen auf anderen Websites bestehen. Sie behalten die Werte, die sie übernommen hatten, und stehen von da an für sich.
- Um eine Website zu löschen, wähle **Einstellungen**, dann **Websites**, die Website und **Website löschen**. Ihre Einträge werden endgültig mitgelöscht. Die Standard-Website lässt sich nicht löschen.

## Websites in Templates

Templates werden geteilt, ein Template zeichnet also eine Seite für jede Website. Diese Werte sagen ihm, für welche Website es gerade zeichnet:

| Name | Was er enthält |
| --- | --- |
| `site.locale` | Die Sprache der Website, etwa `en-GB`. `layout.html` setzt sie in `<html lang>` ein |
| `site.handle` | Das Handle der Website, etwa `default` oder `en` |
| `site.title` | Der Name der Website, etwa `English` |
| `site.url` | Die Adresse der Startseite der Website, etwa `/en` |

Alles andere folgt der Website von selbst:

- `entry.url`, `collection.url` und die Adressen in [Menüs](navigation.md) und von verknüpften Einträgen beginnen mit der Adresse der Website.
- [`entries()`](site.md#listen-von-einträgen-in-templates) und Übersichtsseiten listen die Einträge der gezeigten Website auf.
- Bezeichnungen von Auswahloptionen und der Name der Sammlung erscheinen in der Sprache der Website, sofern sie einen Text dafür haben. Eintragen lassen sich englische und deutsche Texte.
- Ein Link auf einen Eintrag, in einem Menü oder in einem Feld, führt zur Fassung dieses Eintrags auf der gezeigten Website. Hat die Website keine veröffentlichte Fassung, entfällt der Link.

Um etwas nur auf einer Website zu zeigen, vergleiche das Handle:

```html
{% if site.handle == "en" %}<p>Prices include VAT.</p>{% endif %}
```

### Die Fassungen einer Seite verlinken

`translations` listet dieselbe Seite auf jeder Website auf, die sie veröffentlicht hat, einschließlich der gezeigten Seite, in der Reihenfolge der Websites. Auf einer Übersichtsseite listet es die Übersichtsseite jeder Website auf.

| Name | Was er enthält |
| --- | --- |
| `translation.title` | Der Name der Website, etwa `English` |
| `translation.locale` | Die Sprache der Website, etwa `en-GB` |
| `translation.handle` | Das Handle der Website |
| `translation.url` | Die Adresse der Seite auf dieser Website |
| `translation.absolute_url` | Dieselbe Adresse mit Domain |
| `translation.current` | `true` bei der gezeigten Seite |

Das mitgelieferte `layout.html` verwendet die Liste zweimal, jeweils nur, wenn sie mehr als einen Eintrag hat:

- In der Kopfzeile zeigt es einen Link pro Website, das ist der Sprachumschalter deiner Website. Benenne deine Websites so, wie die Links lauten sollen, etwa `Deutsch` und `English`.
- Im `<head>` der Seite schreibt es für jede Fassung ein `<link rel="alternate" hreflang="…">`, das Suchmaschinen sagt, dass die Seiten zusammengehören.

Ein eigener Umschalter ist eine Schleife:

```html
{% for translation in translations %}
    <a href="{{ translation.url }}" hreflang="{{ translation.locale }}"{% if translation.current %} aria-current="true"{% endif %}>{{ translation.title }}</a>
{% endfor %}
```

Eine Seite, die es nur auf einer Website gibt, hat einen einzigen Eintrag; das mitgelieferte Layout zeigt dort also keinen Umschalter.

Die [Sitemap](site.md#sitemap-und-robotstxt) listet die Seiten jeder Website auf, die unter der Domain erreichbar ist, unter der sie abgerufen wurde.

## Was noch nicht möglich ist

- Ein Link zur Startseite einer anderen Website von einer Seite aus, die die andere Website nicht hat. `translations` lässt diese Website aus.
- Unterschiedliche Felder, Sammlungen oder Templates pro Website.
- Ein `x-default`-Eintrag unter den `hreflang`-Links.
- Einen Eintrag automatisch auf eine Website bringen oder mehrere Einträge auf einmal.
- Werte von einer anderen Website als der Standard-Website übernehmen oder einen Eintrag auf eine andere Website verschieben.
- Beschreibungen von Bildern pro Sprache.
- Das Übersetzen der Texte in deinen Templates. Wähle mit `site.handle` oder `site.locale` zwischen ihnen.
