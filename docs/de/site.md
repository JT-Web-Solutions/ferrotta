# Deine Website

ferrotta zeigt veröffentlichte Einträge als Seiten deiner Website. Diese Seite erklärt, wie ein Eintrag eine Adresse bekommt, was Besucher sehen können und wie du mit Templates das Aussehen einer Seite änderst.

> [!NOTE]
> Die Website steht noch am Anfang. Jeder Eintrag bekommt eine eigene Seite, eine Sammlung kann ihre Einträge auf einer [Übersichtsseite](#die-einträge-einer-sammlung-auflisten) auflisten, und die Seiten teilen sich [Menüs](navigation.md) und [Globals](globals.md). Siehe [Was noch nicht möglich ist](#was-noch-nicht-möglich-ist).

## Einer Sammlung eine Adresse geben

Einträge haben nur dann Seiten, wenn ihre Sammlung eine Adresse hat.

1. Wähle in der Seitenleiste **Sammlungen**, suche die Sammlung und wähle **Felder bearbeiten**.
2. Fülle unter **Einstellungen** das Feld **Adresse auf der Website** aus.
3. Wähle **Speichern**.

Die Adresse ist ein Muster, das auf `{slug}` endet. Dieser Platzhalter steht für den [Slug](entries.md#der-slug) des jeweiligen Eintrags:

| Adresse auf der Website | Ein Eintrag mit dem Slug `about-us` erscheint unter |
| --- | --- |
| `/{slug}` | `/about-us` |
| `/blog/{slug}` | `/blog/about-us` |
| `/news/2026/{slug}` | `/news/2026/about-us` |

Der Teil vor `{slug}` darf Kleinbuchstaben, Ziffern und Bindestriche enthalten. Lass das Feld leer, um die Seiten wieder zu entfernen; die Einträge selbst bleiben erhalten.

ferrotta lehnt eine Adresse mit einer dieser Meldungen ab:

| Meldung | Was zu tun ist |
| --- | --- |
| **Die Adresse wie /{slug} oder /blog/{slug} schreiben: Kleinbuchstaben, Ziffern und Bindestriche, am Ende {slug}.** | Beginne mit `/` und ende mit `{slug}` |
| **Diese Adresse gehört zum Admin oder zur Anwendung selbst.** | Beginne nicht mit `/admin`, `/api`, `/build`, `/storage` oder `/up` |
| **Eine andere Sammlung verwendet diese Adresse bereits.** | Gib jeder Sammlung eine eigene Adresse |

### Die Startseite

Eine Sammlung mit der Adresse `/{slug}` kann deine Startseite enthalten, die unter `/` erscheint.

1. Öffne den Eintrag, der die Startseite sein soll.
2. Schalte unter **Einstellungen** den Schalter **Startseite** ein. Der Slug des Eintrags ändert sich zu `home` und lässt sich nicht bearbeiten, solange der Schalter eingeschaltet ist.
3. Wähle **Speichern** und veröffentliche den Eintrag, falls er es noch nicht ist.

Die Startseite ist einfach der Eintrag mit dem Slug `home`. Wenn du `home` in das Feld **Slug** eingibst, erreichst du also dasselbe. In der Eintragsliste der Sammlung trägt er die Markierung **Startseite**.

- Nur ein Eintrag kann die Startseite sein. Ist es bereits ein anderer, antwortet das Speichern mit **Ein anderer Eintrag dieser Sammlung verwendet diesen Slug bereits.** Schalte den Schalter zuerst beim anderen Eintrag aus.
- Wenn du den Schalter ausschaltest, bekommt der Eintrag seinen früheren Slug zurück oder einen, der aus dem Titel gebildet wird.
- Der Schalter erscheint nur in Sammlungen mit der Adresse `/{slug}`.

Solange kein solcher Eintrag veröffentlicht ist, zeigt `/` die Willkommensseite, die ferrotta mitbringt.

## Die Einträge einer Sammlung auflisten

Eine Sammlung kann eine Übersichtsseite haben, die ihre veröffentlichten Einträge auflistet, etwa die Einstiegsseite eines Blogs. Die Seite liegt im Ordner der Adresse der Sammlung: Bei `/blog/{slug}` erscheint sie unter `/blog`.

1. Wähle in der Seitenleiste **Sammlungen**, öffne die Sammlung und wähle **Blueprint bearbeiten**.
2. Schalte **Übersichtsseite** ein. Die Zeile unter dem Schalter zeigt die Adresse der Seite.
3. Wähle **Speichern**.

Die Seite zeigt die Titel der Einträge als Links, nach Veröffentlichungsdatum sortiert mit den neuesten zuerst, jeweils mit dem Datum der Veröffentlichung. Sie fasst zehn Einträge; weitere werden auf Folgeseiten unter `/blog?page=2` und so weiter verteilt, mit Pfeilen zum Blättern. Eine Sammlung ohne veröffentlichte Einträge hat eine leere Übersichtsseite.

Die Seite jedes Eintrags zeigt dann über dem Titel einen Link zurück zur Übersicht.

- Der Schalter braucht eine Adresse mit Ordner. Bei `/{slug}` oder ohne Adresse lässt er sich nicht einschalten, und wer eine solche Kombination auf anderem Weg speichert, bekommt die Antwort **Eine Übersichtsseite braucht eine Adresse mit Ordner, zum Beispiel /blog/{slug}.**
- Hat ein Eintrag einer anderen Sammlung dieselbe Adresse wie die Übersichtsseite, bekommen Besucher die Übersichtsseite.
- Um die Übersicht aus dem Admin zu öffnen, wähle **Übersicht im Frontend anzeigen** über der Eintragsliste der Sammlung.
- Wie du die Übersicht in ein Menü aufnimmst, steht unter [Ein Link zur Übersichtsseite einer Sammlung](navigation.md#ein-link-zur-übersichtsseite-einer-sammlung).

## Was Besucher sehen können

Nur **veröffentlichte** Einträge haben eine Seite. Ein Entwurf oder ein [geplanter Eintrag](entries.md#geplante-einträge) antwortet mit der Seite „Nicht gefunden“ (404), auch für dich, während du angemeldet bist. Um einen solchen Eintrag vor dem Veröffentlichen zu sehen, nutze seine [Vorschau](entries.md#einen-eintrag-vor-dem-veröffentlichen-ansehen) im Admin. Die Seite eines geplanten Eintrags funktioniert, sobald sein Veröffentlichungsdatum erreicht ist.

Änderungen sind sofort sichtbar: Sobald du einen veröffentlichten Eintrag speicherst, hat seine Seite den neuen Inhalt. Das gilt auch mit eingeschaltetem [Seiten-Cache](settings.md#seiten-cache), denn Speichern im Admin leert ihn.

Um die Seite eines Eintrags aus dem Admin zu öffnen, wähle **Im Frontend anzeigen** neben dem Eintrag in der Liste der Sammlung oder oben rechts im Eintrag selbst. Die Seite öffnet sich in einem neuen Tab. Die Schaltfläche ist da, sobald der Eintrag veröffentlicht ist und seine Sammlung eine Adresse hat.

## Sitemap und robots.txt

ferrotta teilt Suchmaschinen mit, welche Seiten deine Website hat. Dafür ist nichts einzurichten.

- `/sitemap.xml` führt die Seite jedes veröffentlichten Eintrags, jede [Übersichtsseite](#die-einträge-einer-sammlung-auflisten) und die [Seiten von Begriffen](taxonomies.md#seiten-für-begriffe) auf, jeweils mit dem Tag der letzten Änderung. Entwürfe, geplante Einträge und Einträge von Sammlungen ohne Adresse fehlen darin.
- `/robots.txt` bittet Suchmaschinen, den Admin nicht zu besuchen, und nennt ihnen die Sitemap.

Beide verwenden `APP_URL` aus `.env` für die Adressen, die sie schreiben. Trage dort die Adresse ein, die Besucher verwenden, etwa `https://example.com`.

Um eine Seite aus der Sitemap herauszuhalten, schalte im Tab **SEO** des Eintrags **Vor Suchmaschinen verbergen** ein; siehe [Festlegen, was Suchmaschinen von einem Eintrag sehen](seo.md#festlegen-was-suchmaschinen-von-einem-eintrag-sehen). Ist unter [Globals](globals.md#festlegen-was-suchmaschinen-sehen) **Website vor Suchmaschinen verbergen** eingeschaltet, hat die Website keine Sitemap, und `robots.txt` erwähnt keine mehr.

## Suche und Feeds

Jede Website hat eine Suche unter `/search`, und eine Sammlung kann ihre neuesten Einträge als Feed anbieten. Siehe [Suche und Feeds](search.md).

## Das Aussehen einer Seite ändern

Seiten werden von Templates erzeugt. Das sind HTML-Dateien im Ordner `resources/views/site` deiner ferrotta-Installation. ferrotta bringt drei mit:

| Datei | Was sie ist |
| --- | --- |
| `layout.html` | Der Rahmen um jede Seite: der `<head>`, oben der Name der Website und das [Menü](navigation.md) namens `main` sowie die Links zu deinem [Stylesheet und Skript](#farben-schriften-und-skripte) |
| `entry.html` | Die Seite eines Eintrags. Sie zeigt den Titel und danach jedes Feld der Sammlung in der Reihenfolge des Eintragsformulars |
| `list.html` | Die [Übersichtsseite](#die-einträge-einer-sammlung-auflisten) einer Sammlung: die Titel und Veröffentlichungsdaten der Einträge und die Pfeile zwischen ihren Seiten |

`entry.html` und `list.html` funktionieren für jede Sammlung, eine neue Sammlung hat also Seiten, ohne dass du dich um Templates kümmern musst. Bearbeite die Dateien, wie du möchtest.

### Ein Template für eine Sammlung

Um einer Sammlung eine eigene Seite zu geben, lege eine Datei an, die nach dem Handle der Sammlung benannt ist. Eine Sammlung mit dem Handle `articles` verwendet `resources/views/site/articles.html`, wenn es diese Datei gibt, und sonst `entry.html`.

```html
{% extends "site.layout" %}

{% block title %}{{ entry.title }} | {{ site.name }}{% endblock %}

{% block content %}
    <article>
        <h1>{{ entry.title }}</h1>
        <p>{{ entry.subtitle }}</p>

        {{ entry.body|safe }}
    </article>
{% endblock %}
```

Templates verwenden die Template-Sprache Jinja: `{{ … }}` gibt einen Wert aus, und `{% … %}` enthält Logik wie `if` und `for`. Solange in `.env` `APP_DEBUG=true` gesetzt ist, gilt ein geändertes Template beim nächsten Laden der Seite; andernfalls starte ferrotta neu.

### Ein Template für die Übersichtsseite einer Sammlung

Um einer Sammlung eine eigene Übersichtsseite zu geben, lege eine Datei an, die nach dem Handle der Sammlung benannt ist, gefolgt von `-list`. Eine Sammlung mit dem Handle `articles` verwendet `resources/views/site/articles-list.html`, wenn es diese Datei gibt, und sonst `list.html`.

```html
{% extends "site.layout" %}

{% block title %}{{ collection.title }} | {{ site.name }}{% endblock %}

{% block content %}
    <h1>{{ collection.title }}</h1>

    {% for entry in entries %}
        <article>
            <h2><a href="{{ entry.url }}">{{ entry.title }}</a></h2>
            <p>{{ entry.subtitle }}</p>
        </article>
    {% endfor %}

    {% if pagination.previous_url %}<a href="{{ pagination.previous_url }}">Newer</a>{% endif %}
    {% if pagination.next_url %}<a href="{{ pagination.next_url }}">Older</a>{% endif %}
{% endblock %}
```

Eine Übersichtsseite bekommt:

| Name | Was er enthält |
| --- | --- |
| `entries` | Die Einträge dieser Seite der Liste. Jeder hat alles, was `entry` auf seiner eigenen Seite hat: `title`, `url`, `published_at` und die Felder nach Handle |
| `pagination.page`, `pagination.pages` | Die Nummer der angezeigten Seite und wie viele es gibt |
| `pagination.total` | Wie viele veröffentlichte Einträge die Sammlung hat |
| `pagination.previous_url`, `pagination.next_url` | Die Adressen der Nachbarseiten, oder nichts am jeweiligen Ende |
| `collection`, `nav`, `site` | Dasselbe wie auf der Seite eines Eintrags; siehe [Was ein Template verwenden kann](#was-ein-template-verwenden-kann) |

### Ein Template für einen einzelnen Eintrag

Ein Eintrag kann ein anderes Template verwenden als der Rest seiner Sammlung, etwa eine Landingpage zwischen gewöhnlichen Seiten.

1. Lege das Template als HTML-Datei in `resources/views/site` an, zum Beispiel `landing.html`. Verwende im Namen Buchstaben, Ziffern, Bindestriche und Unterstriche.
2. Öffne den Eintrag im Admin.
3. Wähle unter **Einstellungen** bei **Template** den Namen der Datei.
4. Wähle **Speichern**.

**Template** führt jede HTML-Datei im Ordner auf, außer `layout.html`, den Übersichts-Templates (`list.html` und Dateien, deren Name auf `-list` endet) und Dateien, deren Name mit `_` beginnt. Beginne den Namen einer Datei mit `_`, wenn sie ein Baustein ist, den andere Templates einbinden, und keine eigene Seite.

**Template der Sammlung**, die erste Wahl in der Liste, führt zurück zu dem, was die Sammlung verwendet: `site/{handle}.html`, wenn es diese Datei gibt, und sonst `entry.html`. Die Einstellung erscheint nur bei Sammlungen, die eine [Adresse auf der Website](#einer-sammlung-eine-adresse-geben) haben.

Wird ein gewähltes Template gelöscht oder umbenannt, fällt die Seite des Eintrags auf das Template der Sammlung zurück. Wenn du den Eintrag das nächste Mal speicherst, fordert ferrotta dich mit **Dieses Template gibt es nicht mehr. Bitte ein anderes wählen.** auf, ein anderes auszusuchen.

### Was ein Template verwenden kann

| Name | Was er enthält |
| --- | --- |
| `entry.title`, `entry.slug` | Titel und Slug des Eintrags |
| `entry.url` | Die Adresse des Eintrags, etwa `/blog/about-us` |
| `entry.published_at` | Wann der Eintrag veröffentlicht wurde. Formatiere den Wert mit `{{ entry.published_at\|date }}` |
| `entry.` + das Handle eines Feldes | Der Wert dieses Feldes; siehe die nächste Tabelle |
| `fields` | Jedes Feld in der Reihenfolge des Formulars, jeweils mit `handle`, `type`, `label` und `value`. `entry.html` verwendet diese Liste |
| `collection.handle`, `collection.title` | Die Sammlung des Eintrags |
| `collection.url` | Die Adresse der [Übersichtsseite](#die-einträge-einer-sammlung-auflisten) der Sammlung, oder nichts, wenn sie keine hat |
| `nav.` + das Handle eines Menüs | Die Menüpunkte dieses [Menüs](navigation.md#ein-menü-auf-deiner-website-anzeigen) |
| `globals.` + das Handle eines Sets | Die Werte dieses [Global-Sets](globals.md#globals-in-templates-verwenden), etwa `globals.company.phone` |
| `taxonomies.` + das Handle einer Taxonomie | Jeder Begriff dieser [Taxonomie](#taxonomien-in-templates), nach Namen |
| `seo.title`, `seo.description`, … | Was die Seite Suchmaschinen mitteilt; siehe [Suchmaschinen-Einstellungen in Templates](globals.md#suchmaschinen-einstellungen-in-templates) |
| `preview` | `true`, solange die Seite als [Vorschau](entries.md#einen-eintrag-vor-dem-veröffentlichen-ansehen) im Admin gezeigt wird. Ein Template kann sie so kennzeichnen oder Tracking-Skripte weglassen |
| `site.name` | Der Name deiner Website, aus `APP_NAME` in `.env` |
| `site.locale` | Die Sprache der gezeigten Website, etwa `en` oder `en-GB`; siehe [Die Sprache der Website](#die-sprache-der-website) |
| `site.handle`, `site.title`, `site.url` | Die gezeigte [Website](websites.md#websites-in-templates): ihr Handle, ihr Name und die Adresse ihrer Startseite |
| `breadcrumbs`, `parent`, `children` | Wo die Seite im [Seitenbaum](tree.md#der-baum-in-templates) ihrer Sammlung steht, und der Weg von oben zu ihr |
| `translations` | Dieselbe Seite auf jeder [Website](websites.md#die-fassungen-einer-seite-verlinken), die sie hat, für einen Sprachumschalter |
| `form("contact")` | Das [Formular](forms.md#ein-formular-auf-deine-website-setzen) mit diesem Handle, bereit zum Ausfüllen |
| `trackers()`, `privacy_url(site.handle)` | Die unter [Tracking](tracking.md#in-deinem-eigenen-layout) eingerichteten Dienste und die Adresse der Datenschutzerklärung der Website, für den Hinweis zur Einwilligung |
| `year()` | Das aktuelle Jahr, wie es die Fußzeile von `layout.html` zeigt: `&copy; {{ year() }} {{ site.name }}` |

Was der Wert eines Feldes ist, hängt von seinem Typ ab:

| Feldtyp | Wert | Beispiel |
| --- | --- | --- |
| **Text**, **Textbereich** | Der Text | `{{ entry.subtitle }}` |
| **Markdown**, **Formatierter Text** | Fertiges HTML. Ergänze `\|safe`, sonst wird das HTML als Text angezeigt | `{{ entry.body\|safe }}` |
| **Zahl** | Die Zahl, oder nichts | `{{ entry.price }}` |
| **Schalter** | `true` oder `false` | `{% if entry.featured %}…{% endif %}` |
| **Datum** | Das Datum in der Form `2026-12-02`, oder nichts | `{{ entry.published_on\|date }}` |
| **Auswahl** | Der gespeicherte `value` der Option und ihr `label` | `{{ entry.category.label }}` |
| **Bild** | Die `url` des Bildes, sein `alt` (die [Beschreibung](assets.md#eine-datei-umbenennen-und-ein-bild-beschreiben), die es unter **Assets** bekommen hat) und mehr, siehe [Bilder in Templates](#bilder-in-templates); nichts, wenn es kein Bild gibt | `{% if entry.photo %}<img src="{{ image(entry.photo, width=800) }}" alt="{{ entry.photo.alt }}">{% endif %}` |
| **Bilder** | Eine Liste von Bildern, jedes mit allem, was ein Feld vom Typ **Bild** liefert; siehe [Galerien und Downloads](#galerien-und-downloads) | `{% for item in entry.gallery %}{{ picture(item, width=600) }}{% endfor %}` |
| **Dateien** | Eine Liste von Dateien, jede mit `url`, `name`, `type`, `size` und mehr | `{% for file in entry.downloads %}<a href="{{ file.url }}">{{ file.name }}</a>{% endfor %}` |
| **Einträge** | Eine Liste der verknüpften Einträge, jeweils mit `title`, `slug` und `url` | `{% for item in entry.related %}…{% endfor %}` |
| **Begriffe** | Eine Liste der [Begriffe](taxonomies.md), die der Eintrag trägt, jeweils mit `title`, `slug` und `url` | `{% for topic in entry.topics %}<a href="{{ topic.url }}">{{ topic.title }}</a>{% endfor %}` |
| **Link** | Die `url`, zu der der Link führt, und sein `type`: `url`, `entry` oder `asset`. Ein Eintrag oder eine Datei bringt auch den `title` mit. Nichts, wenn der Eintrag nicht veröffentlicht oder die Datei weg ist | `{% if entry.button %}<a href="{{ entry.button.url }}">Mehr</a>{% endif %}` |
| **Video** | Die `url`, der `provider` (`youtube`, `vimeo` oder `file`) und bei den beiden Diensten die `id` des Videos und die `embed_url` seines Players. Der Player von YouTube kommt von der Domain, die vor dem Start des Videos keine Cookies setzt | `{% if entry.film.embed_url %}<iframe src="{{ entry.film.embed_url }}" allowfullscreen></iframe>{% endif %}` |
| **Farbe** | Die Farbe als `#rrggbb` | `<div style="background: {{ entry.accent }}">` |
| **Uhrzeit** | Die Uhrzeit als `18:30` | `{{ entry.opens }}` |
| **Benutzer** | Eine Liste der Benutzer, jeweils mit `id` und `name`. Mehr wird von einem Benutzer nicht herausgegeben | `{% for author in entry.authors %}{{ author.name }}{% endfor %}` |
| **Liste** | Eine Liste der Texte | `{% for step in entry.steps %}<li>{{ step }}</li>{% endfor %}` |
| **Tabelle** | Eine Liste von Zeilen, jede eine Liste der Texte ihrer Zellen. Ob die erste Zeile eine Überschrift ist, entscheidest du | `{% for row in entry.prices %}<tr>{% for cell in row %}<td>{{ cell }}</td>{% endfor %}</tr>{% endfor %}` |
| **Code** | Der Text mit seinen Zeilenumbrüchen | `<pre><code>{{ entry.snippet }}</code></pre>` |
| **E-Mail**, **Telefon** | Der Text | `<a href="mailto:{{ entry.contact }}">{{ entry.contact }}</a>` |
| **Optionsfelder** | Der gespeicherte `value` der Option und ihr `label` | `{{ entry.size.label }}` |
| **Checkboxen** | Eine Liste der gewählten Optionen, jeweils mit `value` und `label` | `{% for extra in entry.extras %}{{ extra.label }}{% endfor %}` |
| **Wiederholbare Gruppe** | Eine Liste von Zeilen; jede Zeile enthält ihre Felder nach Handle | `{% for step in entry.steps %}{{ step.name }}{% endfor %}` |
| **Formular** | Das Handle des gewählten [Formulars](forms.md#ein-formular-auf-deine-website-setzen), oder nichts | `{{ form(entry.contact) }}` |
| **Inhaltsblöcke** | Eine Liste von Blöcken; jeder Block enthält seinen Typ als `type` und seine Felder nach Handle, siehe [Inhaltsblöcke in Templates](#inhaltsblöcke-in-templates) | `{% for block in entry.content %}…{% endfor %}` |

Verknüpfte Einträge, die Entwürfe oder geplant sind, fehlen in der Liste. Die `url` eines verknüpften Eintrags ist leer, wenn seine Sammlung keine Adresse hat.

> [!WARNING]
> Verwende `|safe` nur bei Feldern vom Typ **Markdown** und **Formatierter Text**. ferrotta bereinigt diese, bevor sie angezeigt werden: In Markdown eingegebenes HTML erscheint als Text, und formatierter Text behält nur harmlose Formatierungen. Bei jedem anderen Feld würde `|safe` alles, was dort eingegeben wurde, auf deiner Website als HTML ausführen.

Ein Bild in einem Feld vom Typ **Formatierter Text** kommt als fertiges `<img>`-Tag an, mit der Beschreibung des Assets und einer Auswahl an Größen bis 1600 Pixel Breite, wie [`picture()`](#die-richtige-größe-für-jeden-bildschirm) sie schreibt. Es hat keine Klasse; gestalte es über sein Tag.

### Inhaltsblöcke in Templates

Ein Feld vom Typ **Inhaltsblöcke** kommt als Liste seiner Blöcke an, in der Reihenfolge des Redakteurs. Jeder Block nennt in `block.type` seinen Typ, also das Handle des [Blocktyps](collections.md#blocktypen), und enthält die Werte der Felder dieses Typs unter ihren Handles. Die Werte sind aufbereitet wie bei jedem anderen Feld: Ein **Markdown**-Feld ist HTML, ein **Bild**-Feld ist ein Bild und so weiter.

Gehe die Blöcke durch und entscheide anhand ihres Typs, was gezeichnet wird:

```jinja
{% for block in entry.content %}
    {% if block.type == "text" %}
        <section>
            <h2>{{ block.heading }}</h2>
            {{ block.body|safe }}
        </section>
    {% elif block.type == "gallery" %}
        <div class="gallery">
            {% for item in block.pictures %}{{ picture(item, width=600) }}{% endfor %}
        </div>
    {% elif block.type == "divider" %}
        <hr>
    {% endif %}
{% endfor %}
```

Hier ist `content` das Handle des Feldes, und `text`, `gallery` und `divider` sind die Handles seiner Blocktypen. Blöcke eines Typs, der aus dem Blueprint entfernt wurde, fehlen in der Liste.

Das mitgelieferte Template kennt deine Blocktypen nicht und zeigt deshalb die Felder jedes Blocks untereinander. Gib der Sammlung [ein eigenes Template](#ein-template-für-eine-sammlung), um jeden Typ so zu zeichnen, wie er aussehen soll.

## Listen von Einträgen in Templates

Jedes Template kann Einträge jeder Sammlung zeigen: die neuesten News auf der Startseite, verwandte Produkte unter einem Artikel, das Team auf der Kontaktseite. Frage sie mit `entries()` und dem Handle der Sammlung ab:

```html
<h2>Neueste News</h2>

<ul>
    {% for item in entries("news", limit=3) %}
        <li>
            <a href="{{ item.url }}">{{ item.title }}</a>
            <time datetime="{{ item.published_at }}">{{ item.published_at|date }}</time>
        </li>
    {% endfor %}
</ul>
```

Die Liste enthält nur veröffentlichte Einträge. Jeder hat alles, was `entry` auf seiner eigenen Seite hat: `title`, `slug`, `url`, `published_at` und den Wert jedes Felds, etwa `item.photo` oder `item.teaser`.

Ohne weitere Angaben liefert `entries("news")` alle veröffentlichten Einträge der Sammlung, die neuesten zuerst. Diese Optionen ändern das:

| Option | Was sie bewirkt | Beispiel |
| --- | --- | --- |
| `limit` | Wie viele Einträge die Liste höchstens enthält | `entries("news", limit=3)` |
| `offset` | Wie viele Einträge am Anfang übersprungen werden | `entries("news", limit=3, offset=1)` |
| `sort` | Wonach die Einträge geordnet sind: `title`, `slug`, `published_at`, `position` (die Reihenfolge eines [Seitenbaums](tree.md)) oder das Handle eines Felds. Ein `-` davor kehrt die Reihenfolge um | `entries("team", sort="title")`, `entries("events", sort="-starts_on")` |
| das Handle eines Felds | Nur Einträge, deren Feld diesen Wert hat | `entries("news", featured=true)`, `entries("products", category="shoes")` |
| das Handle eines Felds vom Typ **Begriffe** | Nur Einträge, die den Begriff mit diesem Slug tragen | `entries("blog", topics="rust")` |

Ein paar Details, die du kennen solltest:

- Die übliche Reihenfolge ist `sort="-published_at"`: die neuesten zuerst.
- Text wird ohne Rücksicht auf Großbuchstaben geordnet, Zahlen nach Größe und Daten nach Tag. Einträge, deren Feld leer ist, kommen zuletzt.
- Der Wert eines Felds wird mit dem verglichen, was das Feld speichert: `true` oder `false` bei einem **Schalter**, der gespeicherte Wert der Option bei einer **Auswahl**, sonst der Text oder die Zahl. Ein Schalter, der nie eingeschaltet wurde, zählt als `false`.
- Auch eine Sammlung ohne Adresse lässt sich auflisten. Ihre Einträge haben eine leere `url`.
- Um den Eintrag auszulassen, den die Seite selbst zeigt, vergleiche die IDs: `{% if item.id != entry.id %}`.
- Die Listen vertragen sich mit dem [Seiten-Cache](settings.md#seiten-cache): Jede im Admin gespeicherte Änderung leert ihn, eine Liste zeigt also nie veraltete Einträge.

Gibt es die Sammlung nicht oder nennt `sort` oder ein Filter ein Feld, das die Sammlung nicht hat, antwortet die Seite mit einem Fehler, und das Log unter `storage/logs` nennt das fehlerhafte `entries()`.

### Die Startseite mit den neuesten News

Ein häufiger Fall: Die [Startseite](#die-startseite) ist ein Eintrag der Sammlung `pages` und soll unter ihrem eigenen Inhalt die drei neuesten Einträge von `news` zeigen.

1. Lege `resources/views/site/home.html` an:

    ```html
    {% extends "site.layout" %}

    {% block content %}
        <h1>{{ entry.title }}</h1>
        {{ entry.body|safe }}

        <h2>Neueste News</h2>
        {% for item in entries("news", limit=3) %}
            <article>
                <h3><a href="{{ item.url }}">{{ item.title }}</a></h3>
                <time datetime="{{ item.published_at }}">{{ item.published_at|date }}</time>
            </article>
        {% endfor %}
    {% endblock %}
    ```

2. Öffne den Eintrag der Startseite, wähle unter **Template** den Punkt **home** und speichere; siehe [Ein Template für einen einzelnen Eintrag](#ein-template-für-einen-einzelnen-eintrag).

## Taxonomien in Templates

Ein Feld vom Typ **Begriffe** gibt einem Template die [Begriffe](taxonomies.md), die ein Eintrag trägt. Jeder Begriff hat einen `title`, einen `slug`, die `taxonomy`, zu der er gehört, und eine `url`, die leer ist, wenn die Taxonomie keine Adresse hat:

```html
{% for topic in entry.topics %}
    <a href="{{ topic.url }}">{{ topic.title }}</a>
{% endfor %}
```

Jede Seite kennt außerdem alle Begriffe jeder Taxonomie, nach Namen, als `taxonomies.` plus das Handle der Taxonomie. Eine Liste aller Themen in einer Seitenleiste:

```html
<ul>
    {% for topic in taxonomies.topics %}
        <li><a href="{{ topic.url }}">{{ topic.title }}</a></li>
    {% endfor %}
</ul>
```

Um irgendwo die Einträge mit einem Begriff aufzulisten, übergib [`entries()`](#listen-von-einträgen-in-templates) den Slug des Begriffs oder den Begriff selbst unter dem Handle des Feldes. Weitere Beiträge zum ersten Thema des gezeigten:

```html
{% for item in entries("blog", topics=entry.topics[0], limit=3) %}
    <a href="{{ item.url }}">{{ item.title }}</a>
{% endfor %}
```

### Templates für die Seiten einer Taxonomie

Die [Seiten von Begriffen](taxonomies.md#seiten-für-begriffe) zeichnen zwei mitgelieferte Templates in `resources/views/site`. Um einer Taxonomie eigene Seiten zu geben, füge eine Datei hinzu, die nach ihrem Handle benannt ist:

| Seite | Mitgeliefertes Template | Das eigene einer Taxonomie, für `topics` | Was es verwenden kann |
| --- | --- | --- | --- |
| Ein Begriff, etwa `/topics/rust` | `term.html` | `topics-term.html` | `term`, `entries` mit allem, was [`entries()`](#listen-von-einträgen-in-templates) liefert, und `pagination` wie auf einer [Übersichtsseite](#ein-template-für-die-übersichtsseite-einer-sammlung) |
| Alle Begriffe, unter `/topics` | `terms.html` | `topics-terms.html` | `terms`, die Liste aller Begriffe |

Beide haben außerdem `taxonomy.title`, `taxonomy.handle` und `taxonomy.url`, die Adresse der Liste aller Begriffe, dazu `site`, `nav`, `globals`, `taxonomies` und `seo`. Kopiere das mitgelieferte Template, um davon auszugehen.

Dateien mit dem Namen `term.html` oder `terms.html` oder mit der Endung `-term.html` oder `-terms.html` werden nicht als Templates für Einträge angeboten.

## Bilder in Templates

Ein Feld vom Typ **Bild** gibt einem Template das Bild mit diesen Werten:

| Wert | Was er ist |
| --- | --- |
| `url` | Die Adresse der Datei, wie sie hochgeladen wurde, ohne ihren [Zuschnitt](assets.md#ein-bild-zuschneiden) |
| `alt` | Die [Beschreibung](assets.md#eine-datei-umbenennen-und-ein-bild-beschreiben), die das Bild unter **Assets** bekommen hat |
| `width`, `height` | Die Größe dessen, was vom Bild gezeigt wird, in Pixeln: der Zuschnitt, wenn es einen gibt, sonst das ganze Bild. Nichts bei einem SVG |
| `focus` | Der [Fokuspunkt](assets.md#den-fokuspunkt-eines-bildes-setzen) innerhalb des gezeigten Ausschnitts, fertig für CSS, etwa `30% 75%` |
| `focus_x`, `focus_y` | Der Fokuspunkt als zwei Zahlen, in Prozent von links und von oben |
| `name`, `type`, `id` | Der Name unter **Assets**, der Dateityp wie `image/png` und die Nummer des Assets |

### Kleinere und zugeschnittene Bilder

Ein Foto aus einer Kamera ist weit größer, als eine Seite es braucht. Die Funktion `image` gibt dir die Adresse einer Kopie in der gewünschten Größe:

```html
<img src="{{ image(entry.photo, width=800) }}" alt="{{ entry.photo.alt }}">
```

| Option | Was sie bewirkt |
| --- | --- |
| `width` | Die Breite der Kopie in Pixeln, bis 4000. Die Höhe richtet sich nach dem Seitenverhältnis des Bildes |
| `height` | Die Höhe der Kopie in Pixeln, bis 4000. Die Breite richtet sich nach dem Seitenverhältnis des Bildes |
| `width` und `height` | Das Bild wird genau auf dieses Format zugeschnitten, um seinen [Fokuspunkt](assets.md#den-fokuspunkt-eines-bildes-setzen) herum |
| `format` | `"jpg"`, `"png"`, `"webp"` oder `"avif"`. Ohne Angabe bleibt ein JPEG ein JPEG, ein WebP bleibt ein WebP, und alles andere wird zu einem PNG. AVIF-Dateien sind die kleinsten, aber eine zu erzeugen dauert ein Mehrfaches eines WebP, der erste Besucher wartet also länger darauf |
| `quality` | Wie viele Details eine JPEG- oder WebP-Kopie behält, von 1 bis 100. Der Standard ist 82 |

Ein Bild, das [unter **Assets** zugeschnitten](assets.md#ein-bild-zuschneiden) wurde, ist in jeder Kopie zugeschnitten, und `width` und `height` bestimmen dann die Größe dieses Zuschnitts. Ohne jede Option gibt `image(entry.photo)` den Zuschnitt in voller Größe zurück, oder die Adresse der Datei selbst, wenn das Bild nicht zugeschnitten ist. Verwende also `image(…)` statt `url`, wo immer ein Zuschnitt zu sehen sein soll.

Ein quadratischer Teaser, um den Fokuspunkt herum zugeschnitten, als JPEG:

```html
<img src="{{ image(entry.photo, width=400, height=400, format="jpg") }}" alt="{{ entry.photo.alt }}">
```

### Die richtige Größe für jeden Bildschirm

Ein Smartphone braucht ein weit kleineres Bild als ein großer Monitor. Die Funktion `picture` schreibt ein vollständiges `<img>`-Tag, das das Bild in mehreren Breiten anbietet, und der Browser jedes Besuchers lädt die kleinste, die auf seinem Bildschirm noch scharf aussieht:

```html
{{ picture(entry.photo, sizes="(min-width: 60rem) 50vw, 100vw") }}
```

Das Tag enthält die Beschreibung des Bildes als `alt`, seine `width` und `height`, damit die Seite beim Laden nicht springt, und `loading="lazy"`, sodass Bilder weiter unten auf der Seite erst geladen werden, wenn der Besucher zu ihnen scrollt. Die Kopien sind WebP-Dateien, die viel kleiner sind als JPEG- oder PNG-Dateien und von jedem aktuellen Browser angezeigt werden.

| Option | Was sie bewirkt |
| --- | --- |
| `sizes` | Wie breit das Bild auf der Seite gezeigt wird, in der Schreibweise des HTML-Attributs `sizes`. Ohne Angabe `100vw`: die volle Breite des Bildschirms. Je genauer die Angabe stimmt, desto weniger wird geladen |
| `width` | Die breiteste Kopie in Pixeln, bis 4000. Ohne Angabe die eigene Breite des Bildes |
| `ratio` | Ein Format, auf das jede Kopie um den [Fokuspunkt](assets.md#den-fokuspunkt-eines-bildes-setzen) herum zugeschnitten wird, etwa `"16:9"` oder `"1:1"` |
| `widths` | Deine eigene Liste von Breiten in Pixeln, etwa `[400, 800, 1200]`. Ohne Angabe: 320, 480, 640, 800, 1024, 1280, 1600, 1920 und 2560 |
| `format` | `"webp"`, sofern du nicht `"jpg"`, `"png"` oder `"avif"` verlangst |
| `quality` | Wie viele Details eine Kopie behält, von 1 bis 100. Der Standard ist 82 |
| `class` | Das Attribut `class` des Tags |
| `loading` | `"lazy"`, sofern du nicht `"eager"` setzt. Verwende `"eager"` für das große Bild oben auf einer Seite; das Tag bekommt dann auch `fetchpriority="high"`, damit der Browser es zuerst holt |
| `alt` | Eine andere Beschreibung als die aus **Assets** |

Ein breiter Teaser oben auf einer Seite, auf 16:9 zugeschnitten:

```html
{{ picture(entry.photo, ratio="16:9", sizes="100vw", loading="eager", class="teaser") }}
```

Wenn du das Tag lieber selbst schreibst, gibt dir `srcset` nur die Liste der Kopien. Die Funktion nimmt `width`, `widths`, `ratio`, `format` und `quality` entgegen:

```html
<img
    src="{{ image(entry.photo, width=800, format="webp") }}"
    srcset="{{ srcset(entry.photo) }}"
    sizes="(min-width: 60rem) 50vw, 100vw"
    alt="{{ entry.photo.alt }}">
```

Keine Kopie ist breiter als das Bild selbst, und die eigene Breite des Bildes schließt die Liste ab. Ein SVG oder ein GIF bekommt ein schlichtes Tag mit der Datei selbst, und ein Feld ohne Bild bekommt gar kein Tag, sodass `picture` kein `if` drumherum braucht.

Gut zu wissen:

- Eine Kopie wird erzeugt, wenn der Browser eines Besuchers sie zum ersten Mal anfordert, und liegt von da an in `storage/app/private/asset-variants`. Dieser Ordner kann jederzeit geleert werden; die Kopien werden bei Bedarf neu erzeugt.
- Ein Bild wird nie größer gemacht, als es ist. Wer 1600 Pixel von einem 1000 Pixel breiten Bild verlangt, bekommt 1000.
- SVG-Dateien und GIFs bekommen keine Kopien. `image` antwortet mit der Adresse der Datei selbst, sodass ein Template für jedes Bild funktioniert.
- WebP-Kopien geben wie JPEG-Dateien etwas Detail für eine viel kleinere Datei auf und behalten Transparenz. Erhöhe `quality`, wenn eine Zeichnung oder ein Screenshot verwaschen aussieht, oder verlange `"png"`.
- Die Adressen sind mit `APP_KEY` signiert. Wenn du diesen Schlüssel änderst, ändert sich jede Adresse; die Seiten übernehmen die neuen von selbst.
- Wenn du stattdessen mit CSS zuschneidest, hält `object-position: {{ entry.photo.focus }}` den Fokuspunkt im Bild.

Das mitgelieferte Template `site/entry.html` verwendet `picture` mit Kopien bis 1600 Pixel Breite.

### Galerien und Downloads

Ein Feld vom Typ **Bilder** gibt einem Template eine Liste von Bildern in der Reihenfolge, die sie im Eintrag haben. Jedes funktioniert mit `image()`, `srcset()` und `picture()` wie das Bild eines Feldes vom Typ **Bild**:

```html
<div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
    {% for item in entry.gallery %}
        <a href="{{ image(item, width=1600) }}">{{ picture(item, width=600, ratio="1:1") }}</a>
    {% endfor %}
</div>
```

Ein Feld vom Typ **Dateien** gibt eine Liste von Dateien jeder Art. Zusätzlich zu dem, was ein Bild hat, hat jede Datei diese Werte:

| Name | Was er enthält |
| --- | --- |
| `file.url` | Die Adresse der Datei |
| `file.name` | Ihr Name in den Assets, etwa `Preisliste.pdf` |
| `file.type` | Ihr Typ, etwa `application/pdf` |
| `file.size` | Ihre Größe in Bytes. `{{ file.size\|filesize }}` schreibt sie als `340 KB` oder `1.4 MB` |
| `file.is_image`, `file.is_video` | `true` bei einem Bild oder einem Video |

```html
<ul class="list-none pl-0">
    {% for file in entry.downloads %}
        <li><a href="{{ file.url }}" download>{{ file.name }}</a> ({{ file.size|filesize }})</li>
    {% endfor %}
</ul>
```

Dateien, die aus den Assets gelöscht wurden, fehlen in beiden Listen, und ein Feld vom Typ **Bilder** lässt alles weg, was kein Bild ist. Das mitgelieferte `entry.html` zeigt ein Feld vom Typ **Bilder** als Raster quadratischer Bilder und ein Feld vom Typ **Dateien** als Liste von Links.

## Farben, Schriften und Skripte

Die mitgelieferten Seiten sind mit [Tailwind CSS](https://tailwindcss.com) 4 gestaltet: Die Templates tragen Klassen wie `text-sm` oder `grid grid-cols-2`, und das Stylesheet `resources/css/site.css` macht daraus Styles. Ganz oben legt diese Datei die Farben, die Schriften und die Breite der Seite einmal fest:

```css
@theme {
    --color-page: light-dark(#ffffff, #0c0a09);
    --color-ink: light-dark(#1c1917, #f5f5f4);
    --color-accent: light-dark(#c2410c, #fb923c);
    --font-sans: system-ui, sans-serif;
    --container-page: 64rem;
}
```

Ändere dort einen Wert, und jede Seite zieht mit. Von den zwei Werten einer Farbe gilt der erste im hellen Modus und der zweite für Besucher, deren Gerät auf den Dunkelmodus eingestellt ist.

Jeder Name gibt dir außerdem Klassen für deine Templates:

| Name | Klassen, die er ergibt |
| --- | --- |
| `--color-page`, `--color-ink`, `--color-muted`, `--color-line`, `--color-accent` | `bg-accent`, `text-accent`, `border-accent` und so weiter für jede Farbe |
| `--font-sans`, `--font-heading` | `font-sans`, `font-heading` |
| `--container-page` | `max-w-page`, die Breite von Kopfzeile, Inhalt und Fußzeile |

Ergänze im Block einen eigenen Namen, etwa `--color-brand`, und `bg-brand` und `text-brand` funktionieren sofort.

Der Rest der Datei gestaltet den Text, der im Admin geschrieben wird. Markdown und Rich Text kommen ohne Klassen an, deshalb werden Überschriften, Absätze, Listen, Links und Tabellen innerhalb von `main` über ihre Tags gestaltet. Jede Klasse in einem Template hat Vorrang vor diesen Regeln.

Zwei Dinge solltest du beim Schreiben von Templates wissen:

- Nur die Templates in `resources/views/site` werden nach Klassen durchsucht. Eine Klasse, die woanders steht, etwa im Text eines Eintrags, hat keine Wirkung.
- Eine Klasse muss vollständig im Template stehen. `text-{{ color }}` wird nicht gefunden; schreibe die ganzen Namen aus und wähle mit `{% if %}` zwischen ihnen.

Du musst Tailwind nicht verwenden. Gewöhnliche CSS-Regeln, die du in `site.css` schreibst, funktionieren ebenso.

JavaScript für deine Seiten gehört in `resources/js/site.ts`. Die Datei bringt das Skript mit, mit dem [Formulare](forms.md#ein-formular-auf-deine-website-setzen) ihre Antworten senden, ohne die Seite zu verlassen; ergänze dein eigenes darunter.

`layout.html` lädt beide Dateien mit dieser Zeile:

```html
{{ vite("resources/css/site.css", "resources/js/site.ts") }}
```

Die Dateien werden von Vite verarbeitet, dem Werkzeug, das auch den Admin baut. Was du nach einer Änderung tun musst, hängt davon ab, wie ferrotta läuft:

| Wie ferrotta läuft | Nach einer Änderung an Stylesheet oder Skript |
| --- | --- |
| Mit `npm run dev` | Nichts. Die geöffnete Seite aktualisiert sich von selbst |
| Mit `cargo run` oder auf einem Server | Führe den Befehl unten aus und lade die Seite dann neu |

```sh
npm run build
```

Um deine Styles oder Skripte auf mehrere Dateien aufzuteilen, importiere sie in `site.css` oder `site.ts`. Eine Datei, die du mit `vite(...)` einzeln laden möchtest, muss außerdem in `vite.config.ts` unter `input` aufgeführt sein.

### Die Sprache der Website

Die Bezeichnungen von Auswahloptionen und der Name der Sammlung können einen englischen und einen deutschen Text haben. Die Website zeigt die englischen, solange du die Sprache nicht in `.env` festlegst:

```ini
SITE_LOCALE=de
```

Die Einstellung füllt auch das Attribut `lang` der Seite. Starte ferrotta nach einer Änderung neu.

Sobald du unter **Einstellungen**, dann **Websites** eine Sprache für die Standard-Website festlegst, gilt diese stattdessen. Um deine Website in mehreren Sprachen zu betreiben, füge pro Sprache eine Website hinzu; siehe [Websites](websites.md).

## Was noch nicht möglich ist

- Über mehrere Seiten verteilte Listen außer der Übersichtsseite einer Sammlung und der [Suche](search.md). Auch lässt sich nicht ändern, wie viele Einträge eine Übersichtsseite fasst oder in welcher Reihenfolge sie stehen; ein eigenes Template mit [`entries()`](#listen-von-einträgen-in-templates) kann sie anders zeigen.
- Eine Liste nach mehr als genauen Werten filtern: nach einem Zeitraum, nach einem Teil eines Texts oder nach verknüpften Einträgen.
- Eigene Regeln in der `robots.txt` und mehr als 50.000 Adressen in der Sitemap.
- Das Bearbeiten von Templates, Stylesheet oder Skript im Admin. Es sind Dateien auf dem Server.
- Felder mit dem Namen `id` oder `url`: Wie `title`, `slug` und `published` sind diese Handles durch das belegt, was jeder Eintrag ohnehin hat.
