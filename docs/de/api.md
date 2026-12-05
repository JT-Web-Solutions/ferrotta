# API

Über die API lesen andere Anwendungen deine veröffentlichten Inhalte: eine App, eine mit einem anderen Werkzeug gebaute Website oder ein Skript. Sie fragen ferrotta über das Web und bekommen die Inhalte als JSON zurück, ein Format, das jede Programmiersprache liest. ferrotta so zu nutzen, mit einer Website, die woanders gebaut wird, nennt man oft headless.

Die API gibt heraus, was ein Besucher deiner Website sehen könnte: veröffentlichte Einträge, Menüs, Globals und Begriffe. Sie liest nur; ändern lässt sich über sie nichts. ferrotta kann außerdem [deiner Anwendung sagen, wenn sich Inhalte ändern](#von-änderungen-erfahren), und [Entwürfe in ihrer Vorschau zeigen](#entwürfe-in-der-vorschau-zeigen).

> [!NOTE]
> Die Einstellungen der API stehen Administratoren offen und Rollen mit dem Recht **Einstellungen**; siehe [Rollen](users.md#rollen).

## Eine Anwendung hereinlassen

Öffne **Einstellungen** in der Seitenleiste und wechsle zu **API**. Die Seite zeigt die Adresse, unter der die API antwortet, etwa `https://example.com/api/v1`.

Eine Anwendung braucht ein Token, ein langes geheimes Wort, das sie mit jeder Anfrage sendet:

1. Gib dem Token unter **Tokens** einen **Namen**, der sagt, wer es benutzt, etwa „Mobile App“.
2. Wähle **Token erzeugen**.
3. Kopiere das Token, das erscheint. Es wird nur dieses eine Mal angezeigt; ferrotta bewahrt nur einen Fingerabdruck davon auf und kann es nicht noch einmal zeigen.

Erzeuge ein Token pro Anwendung. Die Liste zeigt auf die Minute genau, wann jedes zuletzt benutzt wurde. **Löschen** nimmt einem Token sofort den Zugriff, ohne die anderen zu berühren. Ein verlorenes Token lässt sich nicht wiederherstellen: Lösche es und erzeuge ein neues.

### Die API für alle öffnen

**Für alle offen** lässt jeden ohne Token lesen. Das passt zu einer Website, deren Seiten im Browser der Besucher entstehen, wo sich ein Token nicht geheim halten ließe. Alles, was die API herausgibt, ist auf deiner Website ohnehin öffentlich, aber lass den Schalter aus, wenn nur deine eigenen Anwendungen lesen sollen.

## Eine Anfrage senden

Sende das Token im Header `Authorization`, hinter dem Wort `Bearer`:

```bash
curl -H "Authorization: Bearer ferrotta_your-token" https://example.com/api/v1/collections/articles/entries
```

Eine Anfrage ohne gültiges Token wird mit dem Status `401` beantwortet, etwas, das es nicht gibt, mit `404`, und mehr als 1000 Anfragen pro Minute von einer Adresse mit `429`. Um mehr oder weniger zu erlauben, setzt du `API_RATE_LIMIT` in `.env` auf die gewünschte Zahl und startest ferrotta neu; `0` hebt die Grenze auf. Browser dürfen die API von jeder Website aus aufrufen.

Jede Antwort enthält unter `data`, wonach du gefragt hast.

### Eine Website wählen

Bei mehreren [Websites](websites.md) hängst du `?site=` mit dem Handle einer Website an, um deren Inhalte zu lesen, etwa `?site=de`. Ohne das antwortet die Standard-Website.

## Was du lesen kannst

Jede Adresse unten folgt auf die Adresse der API, etwa `https://example.com/api/v1`.

| Adresse | Was sie liefert |
| --- | --- |
| `/websites` | Die Websites, die Standard-Website zuerst, mit Handle, Titel, Sprache und Adresse |
| `/collections` | Die Sammlungen mit Handle, Titel und der Adresse ihrer Übersichtsseite |
| `/collections/{collection}/entries` | Die veröffentlichten Einträge einer Sammlung |
| `/collections/{collection}/entries/{id}` | Einen veröffentlichten Eintrag |
| `/addresses?url=/about-us` | Was deine Website unter einer Adresse hat |
| `/globals` | Die Werte aller Global-Sets, nach dem Handle des Sets |
| `/globals/{set}` | Die Werte eines Global-Sets |
| `/navigation` | Alle Menüs mit ihren Menüpunkten, nach dem Handle des Menüs |
| `/navigation/{menu}` | Die Menüpunkte eines Menüs |
| `/taxonomies/{taxonomy}/terms` | Die Begriffe einer Taxonomie |

### Einträge

Ein Eintrag kommt mit `id`, `title`, `slug`, `url` (seiner Seite auf deiner Website, oder nichts, wenn seine Sammlung keine Seiten hat), `published_at` und dem Wert jedes seiner Felder unter dem Handle des Feldes. In einer Sammlung mit [Seitenbaum](tree.md) hat er außerdem `parent_id` und `depth`. Die Werte sind die, die auch [Templates](site.md) bekommen: Markdown kommt als HTML an, ein Bild mit seiner Adresse und Beschreibung, verknüpfte Einträge und Begriffe mit ihren Titeln und Adressen.

Die Liste kommt in Seiten zu 25 Einträgen, der zuletzt veröffentlichte zuerst. Das änderst du mit:

| Zusatz | Was er bewirkt |
| --- | --- |
| `page=2` | Liefert die zweite Seite |
| `per_page=50` | Legt fest, wie viele Einträge eine Seite fasst, höchstens 100 |
| `sort=title` | Sortiert nach `title`, `published_at` oder `updated_at`; ein `-` davor, wie in `-updated_at`, dreht die Reihenfolge um |
| `slug=about-us` | Liefert nur den Eintrag mit diesem Slug |
| `fields=title,url` | Liefert von jedem Eintrag nur diese Felder und seine `id` |
| `filter[topics]=rust` | Liefert nur die Einträge, die eine Bedingung erfüllen; siehe [Einträge filtern](#einträge-filtern) |

`fields` funktioniert auch, wenn du nach einem einzelnen Eintrag fragst.

Neben `data` enthält die Antwort `meta` mit `page`, `per_page`, `pages` (wie viele Seiten es gibt) und `total` (wie viele Einträge es gibt).

Entwürfe, für später geplante Einträge und nicht veröffentlichte Einträge werden nie herausgegeben, außer an eine [Vorschau](#entwürfe-in-der-vorschau-zeigen).

### Einträge filtern

Hänge `filter[…]` mit dem Handle eines Feldes an, um nur die Einträge zu bekommen, deren Feld einen Wert enthält. Mehrere Filter grenzen die Liste gemeinsam ein.

| Zusatz | Was er findet |
| --- | --- |
| `filter[featured]=true` | Einträge, deren Feld genau diesen Wert enthält |
| `filter[featured:not]=true` | Einträge, deren Feld ihn nicht enthält |
| `filter[body:contains]=flour` | Einträge, deren Feld diesen Text irgendwo enthält, groß- oder kleingeschrieben |
| `filter[rating:gt]=3` | Einträge, deren Feld mehr enthält; `gte` heißt mindestens, `lt` weniger und `lte` höchstens |

Zahlen werden als Zahlen verglichen und alles andere als Text, was auch Daten in Reihenfolge bringt: `filter[published_at:gte]=2026-01-01` findet, was in diesem Jahr veröffentlicht wurde. Neben den Feldern lassen sich `title`, `slug` und `published_at` filtern.

Ein Feld mit Begriffen wird über den Slug eines Begriffs gefiltert, wie in `filter[topics]=rust`, ein Feld mit Optionen über den Wert der Option und ein Feld, das Einträge verknüpft, über die id eines Eintrags. Stehen mehrere davon im Feld, genügt ein Treffer.

Ein Schalter, der nie eingeschaltet wurde, enthält nichts; `filter[featured]=false` findet ihn deshalb nicht. Frag stattdessen nach `filter[featured:not]=true`. Ein Filter nach einem Feld, das die Sammlung nicht hat, findet nichts.

### Was unter einer Adresse liegt

Eine woanders gebaute Website kennt die Adresse, nach der ein Besucher gefragt hat, nicht die id eines Eintrags. `/addresses` mit `?url=` sagt, was deine Website dort hat. Die Adresse ist die, die Besucher benutzen, etwa `/articles/bread` oder `/de/artikel/brot`, und wählt die Website von selbst; eine ganze Adresse mit `https://` am Anfang funktioniert auch.

Die Antwort nennt die `site` und einen `type`:

| Typ | Was dazukommt |
| --- | --- |
| `entry` | Das Handle seiner `collection` und der `entry`, wie in der Liste der Einträge |
| `collection` | Die `collection`, deren Übersichtsseite unter der Adresse liegt |
| `term` | Das Handle seiner `taxonomy` und der `term` |
| `taxonomy` | Das Handle der `taxonomy`, deren Liste der Begriffe unter der Adresse liegt |
| `redirect` | Wohin die Adresse führt (`to`) und der `status`, 301 oder 302; siehe [Weiterleitungen](redirects.md) |

Eine Adresse, hinter der nichts liegt, wird mit `404` beantwortet.

## Von Änderungen erfahren

Eine woanders gebaute Website bewahrt oft fertige Seiten auf und muss erfahren, wann sie sie neu bauen soll. Ein Webhook ist eine Adresse, an die ferrotta eine Nachricht sendet, wann immer sich veröffentlichte Inhalte ändern.

1. Öffne **Einstellungen**, wechsle zu **API** und trage unter **Webhooks** die **Adresse** ein. Sie muss mit `https://` oder `http://` beginnen.
2. Wähle **Webhook hinzufügen**.
3. Kopiere das Geheimnis, das erscheint. Es wird nur dieses eine Mal angezeigt.

Die Liste zeigt, was jede Adresse zuletzt geantwortet hat, und wann. **Löschen** beendet die Nachrichten.

Jede Nachricht wird als JSON mit `event`, `sent_at` und `data` gesendet:

| Ereignis | Wann es gesendet wird | Was `data` enthält |
| --- | --- | --- |
| `entry.published` | Ein Eintrag ging live, von Hand oder nach Plan | `id`, `collection`, `site`, `slug`, `title`, `url` |
| `entry.updated` | Ein Eintrag, der live ist, hat sich geändert | Dasselbe |
| `entry.unpublished` | Ein Eintrag, der live war, wurde zurückgezogen | Dasselbe |
| `entry.deleted` | Ein Eintrag, der live war, wurde gelöscht | Dasselbe |
| `term.created`, `term.updated`, `term.deleted` | Ein Begriff hat sich geändert | `id`, `taxonomy`, `slug`, `title` |
| `global.updated`, `global.deleted` | Ein Global-Set wurde im Admin gespeichert oder gelöscht | `handle` |
| `menu.updated`, `menu.deleted` | Ein Menü wurde im Admin gespeichert oder gelöscht | `handle` |

Änderungen an Entwürfen senden nichts, weil Besucher sie nie gesehen haben.

Der Name des Ereignisses steht auch im Header `X-Ferrotta-Event`. Der Header `X-Ferrotta-Signature` enthält `sha256=`, gefolgt vom HMAC-SHA256 des Inhalts der Nachricht, gebildet mit dem Geheimnis des Webhooks. Berechne auf deiner Seite dasselbe und vergleiche, damit dir niemand sonst Nachrichten in ferrottas Namen senden kann.

Eine Nachricht, die nicht innerhalb von 10 Sekunden mit Erfolg beantwortet wird, wird nach 10 Sekunden erneut gesendet und eine Minute später noch einmal. Die Nachrichten sendet der Queue-Worker, er muss also laufen; siehe [ferrotta auf einem Server betreiben](deployment.md#der-server-und-der-queue-worker).

## Entwürfe in der Vorschau zeigen

Von Haus aus zeichnet **Vorschau** in einem Eintrag die Seite mit den Templates dieser Installation. Wenn deine Website woanders gebaut wird, lass die Vorschau dort öffnen:

1. Öffne **Einstellungen**, wechsle zu **API** und trage unter **Vorschau** die **Adresse der Vorschau** deiner Website ein, etwa `https://example.com/api/preview?collection={collection}&id={id}&token={token}`.
2. Wähle **Speichern**.

Von da an hat jeder gespeicherte Eintrag oben rechts **Vorschau**, auch in Sammlungen ohne Adresse auf der Website. Die Schaltfläche öffnet deine Adresse, in der `{collection}`, `{id}`, `{slug}` und `{site}` durch die Werte des Eintrags ersetzt sind und `{token}` durch ein Token, das für diesen Eintrag erzeugt wurde.

Deine Website liest den Eintrag mit diesem Token:

```bash
curl -H "Authorization: Bearer ferrotta_your-token" "https://example.com/api/v1/collections/articles/entries/12?preview=the-token"
```

Mit einem gültigen `preview` wird der Eintrag so herausgegeben, wie er zuletzt gespeichert wurde, ob veröffentlicht oder nicht, samt Änderungen, die noch nicht live sind. Das Token gilt für diesen einen Eintrag und für eine Stunde. Ein Link aus [**Vorschau teilen**](entries.md#eine-vorschau-teilen) öffnet deine Vorschau-Adresse auf dieselbe Weise, mit einem Token, das 7 Tage gilt.

Leere das Feld und speichere, um die Vorschau wieder mit den eigenen Seiten dieser Installation zu zeigen.

## Was noch nicht möglich ist

- Über die API lässt sich nichts anlegen, ändern oder löschen.
- Entwürfe und unveröffentlichte Einträge lassen sich nur einzeln über eine Vorschau lesen; auflisten lassen sie sich nicht.
- Die Suche der Website lässt sich nicht befragen.
- Filter können nicht in die Zeilen einer Gruppe oder in Blöcke hineinsehen und lassen sich nicht mit „oder“ verbinden.
- Ein Webhook bekommt jede Nachricht; er lässt sich nicht auf einzelne Ereignisse beschränken, und eine Nachricht lässt sich nicht von Hand erneut senden.
- Mit einer Adresse der Vorschau ist die Live-Vorschau neben dem Formular abgeschaltet, weil sie die Templates dieser Installation zeichnet.
- Assets und Formulare haben keine eigenen Adressen; Bilder und Dateien kommen als Teil der Einträge an, die sie verwenden.
- Ein Token liest alles, was die API anbietet; es lässt sich nicht auf einzelne Sammlungen oder Websites beschränken und läuft nicht ab.
- Die API wird nicht als GraphQL angeboten.
