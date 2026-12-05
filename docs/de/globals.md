# Globals

Globals enthalten Werte, die zu deiner ganzen Website gehören statt zu einem einzelnen Eintrag: was Suchmaschinen über sie erfahren, die Adresse einer Firma, der Text im Footer. Du füllst sie einmal im Admin aus, und jede Seite der Website kann sie anzeigen.

Die Werte sind in **Global-Sets** zusammengefasst. ferrotta bringt ein Set mit, **Suchmaschinen**, und du kannst beliebig viele weitere anlegen.

> [!NOTE]
> Was du hier tun kannst, hängt von deiner Rolle ab. Die Sets ausfüllen braucht das Recht **Globals ausfüllen**; ein Set anlegen, löschen oder seine Felder ändern braucht **Global-Sets verwalten**. Die mitgelieferte Rolle Redakteur hat das erste; siehe [Rollen](users.md#rollen).

## Festlegen, was Suchmaschinen sehen

1. Wähle **Globals** in der Seitenleiste und dann **Suchmaschinen**.
2. Fülle aus, was du brauchst:

    | Feld | Was es bewirkt |
    | --- | --- |
    | **Name der Website** | Steht im Browser-Tab und in Suchergebnissen hinter dem Titel jeder Seite, wie in „Über uns \| Name der Website“. Bleibt das Feld leer, verwendet die Website `APP_NAME` aus `.env` |
    | **Beschreibung** | Ein bis zwei Sätze, die Suchmaschinen unter dem Titel zeigen. Sie gilt für jede Seite, die keine eigene Beschreibung hat |
    | **Bild für geteilte Links** | Das Bild, das erscheint, wenn jemand eine Seite in einem sozialen Netzwerk oder Messenger teilt |
    | **Website vor Suchmaschinen verbergen** | Bittet Suchmaschinen, keine Seite der Website aufzuführen. Nützlich, solange eine Website noch entsteht |
    | **Betreiber der Website** | Der Name des Unternehmens, der Organisation oder der Person hinter der Website. Suchmaschinen lesen ihn als Herausgeber der Website und ihrer Artikel |
    | **Logo** | Gehört zu **Betreiber der Website**. Suchmaschinen zeigen es gelegentlich neben deinen Ergebnissen. Am besten quadratisch und mindestens 112 × 112 Pixel |
    | **Profile auf anderen Seiten** | Die vollständigen Adressen deiner Profile, etwa `https://www.linkedin.com/company/example`, jede als eigener Punkt. Sie sagen Suchmaschinen, dass diese Profile dir gehören. Was keine Adresse ist, wird weggelassen |
    | **Konto auf X** | Etwa `@example`. X nennt es neben geteilten Links |
    | **Icon der Website** | Das kleine Bild im Browser-Tab, in Lesezeichen und neben Suchergebnissen. Am besten ein quadratisches PNG mit mindestens 180 × 180 Pixeln |
    | **Bestätigungscode für Google** | Beweist der Google Search Console, dass die Website dir gehört. Wähle dort die Methode **HTML-Tag** und trage nur ein, was in `content="…"` steht |
    | **Bestätigungscode für Bing** | Dasselbe für die Bing Webmaster Tools, Methode **HTML-Meta-Tag** |

3. Wähle **Speichern** oder drücke <kbd>Strg</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> auf einem Mac).

Die Felder ab **Betreiber der Website** sind in ferrotta eingebaut: Sie erscheinen nicht unter **Felder bearbeiten** und lassen sich dort weder entfernen noch umbenennen. Ein Feld mit demselben Handle, das du selbst anlegst, tritt an die Stelle des eingebauten.

Ohne **Betreiber der Website** und **Logo** nennen Seiten keinen Herausgeber. Ohne **Icon der Website** zeigen Browser ihr eigenes.

Das Layout, das ferrotta mitbringt, schreibt diese Werte in den Kopf jeder Seite. Wenn du `resources/views/site/layout.html` durch ein eigenes ersetzt hast, lies [Suchmaschinen-Einstellungen in Templates](#suchmaschinen-einstellungen-in-templates).

### Einer Seite eigene Werte geben

Was du unter **Suchmaschinen** festlegst, gilt für jede Seite. Ein Eintrag ersetzt einen Wert für seine eigene Seite in seinem Tab **SEO**; siehe [Festlegen, was Suchmaschinen von einem Eintrag sehen](seo.md#festlegen-was-suchmaschinen-von-einem-eintrag-sehen).

Ein Eintrag, der ein Feld leer lässt, behält den Wert der Website. Ist **Website vor Suchmaschinen verbergen** eingeschaltet, lässt sich das für eine einzelne Seite nicht aufheben.

## Ein Global-Set anlegen

1. Wähle **Globals** und dann **Neues Global-Set**.
2. Gib einen **Namen** auf Englisch ein, und auf Deutsch, wenn du den Admin auf Deutsch nutzt.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem englischen Namen vor. Templates fragen damit nach dem Set, wie in `globals.company`, deshalb darf es nur Kleinbuchstaben, Ziffern und Unterstriche enthalten und beginnt mit einem Buchstaben. Es lässt sich später nicht ändern.
4. Wähle **Set anlegen**. Das Set öffnet sich mit seinen Feldern, die du als Nächstes anlegst.

## Einem Set Felder geben

Ein neues Set ist leer. Seine Felder funktionieren genau wie die einer Sammlung:

1. Wähle **Globals** und dann **Felder bearbeiten** neben dem Set.
2. Lege Felder an, ordne sie und richte sie ein, wie unter [Sammlungen](collections.md#feldtypen) beschrieben. Tabs, Breiten und alle Feldtypen stehen zur Verfügung.
3. Wähle **Speichern**.

Ein Set hat keinen eigenen Titel oder Slug, deshalb dürfen seine Felder jedes Handle verwenden, auch `title`.

> [!WARNING]
> Wer ein Feld entfernt, entfernt auch den Wert, den es enthielt. Ein später angelegtes Feld mit demselben Handle bringt den Wert nicht zurück.

## Ein Set ausfüllen

1. Wähle **Globals** und dann den Namen des Sets.
2. Fülle die Felder aus und wähle **Speichern**.

Änderungen sind sofort auf der Website sichtbar.

## Unterschiedliche Werte pro Website

Mit mehr als einer [Website](websites.md) hat ein Set die Werte der Standard-Website, und jede andere Website übernimmt sie. Um einen Wert für eine Website zu ändern:

1. Wähle oben im Admin die Website und öffne das Set. Der Name der Website steht neben dem Titel des Sets.
2. Wähle **Anpassen** unter dem Feld und gib den eigenen Wert der Website ein.
3. Wähle **Speichern**.

Felder mit dem Hinweis **Von der Standard-Website übernommen.** folgen weiter der Standard-Website. **Wieder übernehmen** verwirft den eigenen Wert einer Website. Die Felder eines Sets sind auf jeder Website dieselben.

## Globals in Templates verwenden

Jedes Template bekommt `globals`: jedes Set unter seinem Handle und jeden Wert unter dem Handle seines Feldes. Ein Set mit dem Handle `company` und einem Feld `phone` schreibst du so:

```html
<p>Call us: {{ globals.company.phone }}</p>
```

Die Werte haben dieselbe Form wie die Felder eines Eintrags: Markdown und formatierter Text kommen als fertiges HTML an, ein Bildfeld ist ein Bild, das du an `image()` und `picture()` übergeben kannst, und so weiter. Siehe [Was ein Template verwenden kann](site.md#was-ein-template-verwenden-kann).

Ein Set oder Feld, das es nicht gibt, ist einfach leer. Ein Template kann also danach fragen, ohne dass etwas kaputtgeht:

```html
{% if globals.company.phone %}<p>{{ globals.company.phone }}</p>{% endif %}
```

### Suchmaschinen-Einstellungen in Templates

Templates bekommen außerdem `seo`. Darin stehen die Werte des Sets **Suchmaschinen**, zusammen mit dem, was der Eintrag der Seite ersetzt hat:

| Name | Was er enthält |
| --- | --- |
| `seo.title` | Der ganze Titel der Seite, etwa `About us \| Site name` |
| `seo.page_title` | Der eigene Titel der Seite, ohne den Namen der Website |
| `seo.site_name` | **Name der Website**, oder `APP_NAME`, wenn das Feld leer ist |
| `seo.description` | Die Beschreibung, oder nichts |
| `seo.image` | Die vollständige Adresse des Bildes für geteilte Links, oder nichts |
| `seo.image_alt` | Die Beschreibung des Bildes aus **Assets**, oder nichts |
| `seo.image_width`, `seo.image_height` | Die Größe des Bildes in Pixeln, oder nichts |
| `seo.noindex` | `true`, wenn Suchmaschinen die Seite nicht aufführen sollen |
| `seo.canonical` | Die eine vollständige Adresse der Seite, ohne das, was ein Link hinter einem `?` angehängt hat. Ein späterer Teil einer Liste endet auf `?page=2` |
| `seo.type` | `article` für einen Eintrag einer Sammlung mit Liste oder Feed, `website` für alles andere |
| `seo.locale` | Die Sprache der Website, wie Open Graph sie schreibt, etwa `de_DE` |
| `seo.published_at`, `seo.modified_at` | Wann der Eintrag der Seite veröffentlicht und zuletzt geändert wurde, oder nichts auf anderen Seiten |
| `seo.organization` | Der Betreiber der Website, mit `name`, `logo` (eine vollständige Adresse, oder nichts) und `url`. Nichts, wenn weder Name noch Logo gesetzt sind |
| `seo.profiles` | Die Adressen aus **Profile auf anderen Seiten** |
| `seo.x_handle` | **Konto auf X** mit seinem `@`, oder nichts |
| `seo.icon` | Das Bild aus **Icon der Website**, das du an `image()` übergibst, oder nichts |
| `seo.verification.google`, `seo.verification.bing` | Die Bestätigungscodes, oder nichts |
| `seo.json_ld` | Die strukturierten Daten der Seite als fertiges JSON; siehe [Was jede Seite über sich sagt](seo.md#was-jede-seite-über-sich-sagt) |

Ein eigenes Layout zeigt sie so:

```html
<title>{% block title %}{{ seo.title }}{% endblock %}</title>
{% if seo.description %}<meta name="description" content="{{ seo.description }}">{% endif %}
{% if seo.noindex %}<meta name="robots" content="noindex, nofollow">{% endif %}
<link rel="canonical" href="{{ seo.canonical }}">
<meta property="og:url" content="{{ seo.canonical }}">
<meta property="og:type" content="{{ seo.type }}">
<script type="application/ld+json">{{ seo.json_ld|safe }}</script>
```

`seo.json_ld` braucht den Filter `safe`, denn es ist JSON und kein Text. `resources/views/site/layout.html` einer frischen Installation zeigt jedes Tag, das ferrotta schreibt.

Ein Template, das den Block `title` selbst füllt, wie es Templates für frühere Versionen tun, behält seinen eigenen Titel.

## Wo Globals gespeichert werden

Jedes Set ist eine Datei in `content/globals`, benannt nach seinem Handle: `content/globals/seo.yaml`. Die Datei enthält den Namen des Sets, seine Felder und deren Werte. Du kannst sie also zusammen mit dem Rest von `content` versionieren.

## Ein Set löschen

1. Wähle **Globals** und dann **Felder bearbeiten** neben dem Set.
2. Wähle **Set löschen** und bestätige.

Das Set und seine Werte sind endgültig weg. Templates, die noch danach fragen, zeigen an ihrer Stelle nichts. Wenn du **Suchmaschinen** löschst, behalten die Seiten ihre Titel und verlieren Beschreibung, Bild und Schalter; lege ein Set mit dem Handle `seo` an, um sie zurückzubekommen.

## Was noch nicht möglich ist

- Das Handle eines Sets umbenennen.
- Eigene Regeln in der `robots.txt`. Was ferrotta schreibt, steht unter [Sitemap und robots.txt](site.md#sitemap-und-robotstxt).
