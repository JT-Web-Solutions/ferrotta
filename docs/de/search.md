# Suche und Feeds

Deine Website hat eine Suche, mit der Besucher Seiten über ihre Wörter finden, und jede Sammlung kann einen Feed anbieten, der Feedreader über neue Einträge informiert. Die Suche funktioniert ohne Einrichtung; ein Feed wird pro Sammlung eingeschaltet.

## Die Suche auf deiner Website

Jede Website hat eine Suche unter `/search`, zum Beispiel `https://example.com/search`. Eine Website mit eigener Adresse, etwa `/de`, hat sie unter `/de/search`. Das mitgelieferte Layout zeigt oben auf jeder Seite ein Suchfeld.

Die Suche findet jeden veröffentlichten Eintrag, dessen Sammlung eine [Adresse auf der Website](site.md#einer-sammlung-eine-adresse-geben) hat. Sie liest den Titel des Eintrags und den Text seiner Felder vom Typ **Text**, **Textbereich**, **Formatierter Text** und **Markdown**, auch innerhalb von wiederholbaren Gruppen und Inhaltsblöcken.

- Jedes Wort, das ein Besucher eingibt, muss im Eintrag vorkommen, in beliebiger Reihenfolge. Groß- und Kleinschreibung spielen keine Rolle, und ein Wortteil genügt: `back` findet „backen“.
- Einträge mit den Wörtern im Titel stehen zuerst, dann die, in denen die Wörter am häufigsten vorkommen, dann die neuesten.
- Jedes Ergebnis zeigt den Titel des Eintrags, den Teil seines Texts um das erste Wort und den Namen seiner Sammlung. Auf eine Seite passen zehn Ergebnisse.
- Jede Website durchsucht nur ihre eigenen Einträge.
- Während ein Besucher in das Suchfeld oben auf einer Seite tippt, bietet eine Liste darunter die sechs besten Treffer mit Titel und Sammlung an. Sie erscheint ab dem zweiten Buchstaben. Ein gewählter Treffer öffnet seine Seite; die Pfeiltasten und <kbd>Enter</kbd> funktionieren ebenfalls, und <kbd>Enter</kbd> ohne gewählten Treffer zeigt alle Ergebnisse.

Entwürfe, geplante Einträge und Einträge von Sammlungen ohne Adresse werden nie gefunden. Ebenso wenig Einträge, die ein Feld `noindex` einschalten; siehe [Sitemap und robots.txt](site.md#sitemap-und-robotstxt).

Hat einer deiner Einträge eine Seite unter `/search`, sehen Besucher diese Seite, und die Suche ist nicht erreichbar.

### Das Aussehen der Suche ändern

Die Ergebnisseite wird vom Template `resources/views/site/search.html` gezeichnet, und das Suchfeld oben auf jeder Seite gehört zu `resources/views/site/layout.html`. Beides sind [Templates](site.md#das-aussehen-einer-seite-ändern), die du ändern kannst. Sie können verwenden:

| Name | Was es enthält |
| --- | --- |
| `search_url` | Die Adresse der Suche der Website. Jede Seite hat sie, sodass ein Formular sein Feld `q` dorthin senden kann |
| `search_suggestions_url` | Die Adresse, die beantwortet, was beim Tippen angeboten wird. Jede Seite hat sie |
| `search.query` | Wonach der Besucher gesucht hat |
| `search.total` | Wie viele Einträge gefunden wurden |
| `search.results` | Die Einträge auf dieser Ergebnisseite. Jeder ist ein Eintrag, wie [Listen](site.md#listen-von-einträgen-in-templates) ihn zeigen, mit `title`, `url` und Feldern, dazu `excerpt` und der Name seiner Sammlung in `collection` |
| `pagination` | Die Ergebnisseite, wie auf einer [Übersichtsseite](site.md#ein-template-für-die-übersichtsseite-einer-sammlung) |

Ein eigenes Suchformular, irgendwo in einem Template:

```html
<form action="{{ search_url }}" method="get" role="search">
    <input type="search" name="q" placeholder="Suchen">
</form>
```

Die Liste der Treffer unter dem mitgelieferten Suchfeld besteht aus drei Dingen: dem Attribut `data-search-suggestions="{{ search_suggestions_url }}"` am Formular, einer Liste mit `role="listbox"` darin und einem `<template>` in dieser Liste, das einen Treffer enthält. Das Skript `resources/js/site.ts` kopiert die Vorlage für jeden Treffer und füllt die Elemente, die mit `data-suggestion-title` und `data-suggestion-collection` markiert sind. Ändere Markup und Klassen der Vorlage in `layout.html`, um das Aussehen der Treffer zu ändern, oder entferne das Attribut, um auf die Liste zu verzichten.

Die Adresse antwortet mit JSON, sodass auch ein eigenes Skript sie nutzen kann: `/search/suggestions?q=bak` liefert eine Liste mit bis zu sechs Treffern, jeweils mit `title`, `url` und `collection`.

### Die Suche aktuell halten

Die Suche folgt jeder Änderung im Admin: dem Veröffentlichen, Bearbeiten, Zurücknehmen und Löschen eines Eintrags und Änderungen an den Feldern einer Sammlung.

Nachdem du Sammlungsdateien oder die Datenbank von Hand geändert hast, baue sie neu auf: Wähle unter **Einstellungen** **Suche** und dann **Suche neu aufbauen**. Dieselbe Seite zeigt, wie viele Seiten die Suche kennt. Im Terminal:

```shell
laravel search:rebuild
```

### Einen Suchdienst verwenden

Standardmäßig läuft die Suche in ferrottas eigener Datenbank. Das braucht keine Einrichtung und ist für die meisten Websites die richtige Wahl.

Ein Suchdienst wie [Meilisearch](https://www.meilisearch.com) bringt, was eine Datenbank nicht kann: Er verzeiht Tippfehler, gewichtet Ergebnisse feiner und bleibt auch bei vielen Tausend Seiten schnell. Du betreibst den Dienst selbst oder mietest ihn. So wechselst du:

1. Trage den Dienst in `.env` ein:

   ```ini
   SEARCH_ENGINE=meilisearch
   MEILISEARCH_HOST=http://127.0.0.1:7700
   MEILISEARCH_KEY=your-key
   ```

2. Starte ferrotta neu, richte dann den Dienst ein und gib ihm alle Seiten: Wähle unter **Einstellungen** den Bereich **Suche** und dann **Suche neu aufbauen**. Oder im Terminal:

   ```shell
   laravel search:rebuild
   ```

Der Neuaufbau legt die Indizes des Dienstes an, teilt ihm mit, wie ferrotta sie durchsucht, und schickt ihm alle Seiten. Bis du das getan hast und immer dann, wenn der Dienst nicht erreichbar ist, beantwortet ferrotta Suchen aus der eigenen Datenbank, die Suche funktioniert also weiter.

ferrotta führt im Dienst zwei Indizes: `search_documents` für die Suche deiner Website und `admin_search_documents` für die [Suche im Admin](admin.md#den-admin-durchsuchen). Nutzen andere Anwendungen denselben Dienst, setze vor dem Neuaufbau `SEARCH_PREFIX` in `.env`, zum Beispiel `SEARCH_PREFIX=ferrotta_`; die Indizes heißen dann `ferrotta_search_documents` und `ferrotta_admin_search_documents`.

Von da an schickt ferrotta dem Dienst jede Änderung an einem Eintrag. **Einstellungen**, **Suche** zeigt, welcher Dienst die Suchen beantwortet. Mit einem Dienst trifft eine Suche ganze Wörter und Wortanfänge, nicht Teile mitten in einem Wort.

Um zurückzuwechseln, entferne `SEARCH_ENGINE` aus `.env` und starte ferrotta neu.

`SEARCH_ENGINE=typesense` funktioniert genauso mit `TYPESENSE_HOST`, `TYPESENSE_PORT`, `TYPESENSE_PROTOCOL` und `TYPESENSE_API_KEY`.

## Feeds

Ein Feed listet die neuesten Einträge einer Sammlung in einem Format auf, das Feedreader und andere Websites verstehen. Menschen abonnieren ihn und erfahren von neuen Einträgen, ohne deine Website zu besuchen.

### Einen Feed für eine Sammlung anbieten

1. Wähle in der Seitenleiste **Sammlungen** und dann **Blueprint bearbeiten** neben der Sammlung.
2. Schalte **Feed** ein. Die Sammlung braucht eine **Adresse auf der Website**.
3. Wähle **Speichern**.

Der Feed liegt neben den Seiten der Einträge: `/blog/feed.xml` bei einer Sammlung mit der Adresse `/blog/{slug}` und `/feed.xml` bei einer mit `/{slug}`. Zwei Sammlungen, deren Seiten sich einen Ordner teilen, können nicht beide einen Feed anbieten. Jede [Website](websites.md) hat den Feed mit ihren eigenen Einträgen, etwa `/de/blog/feed.xml`.

### Was ein Feed enthält

Der Feed ist ein Atom-Feed mit den 30 neuesten veröffentlichten Einträgen der Sammlung, die neuesten zuerst. Zu jedem Eintrag nennt er den Titel, die Adresse seiner Seite, wann er veröffentlicht und zuletzt geändert wurde, und eine Zusammenfassung: die `meta_description` des Eintrags, wenn seine Sammlung ein solches Feld hat und der Eintrag es ausfüllt, sonst den Anfang seines Texts.

Entwürfe, geplante Einträge und Einträge, die ein Feld `noindex` einschalten, bleiben außen vor.

### Lesern helfen, den Feed zu finden

Das mitgelieferte Layout nennt jeden Feed der Website im Kopf jeder Seite, sodass Browser und Feedreader ihn über die Adresse jeder Seite finden. In einem eigenen Template enthält `feeds` sie, jeweils mit `title`, `url` und `absolute_url`:

```html
{% for feed in feeds %}
    <a href="{{ feed.url }}">{{ feed.title }} (Feed)</a>
{% endfor %}
```

## Was noch nicht möglich ist

- Begriffe, Formulare oder den Inhalt von Dateien wie PDFs durchsuchen. Die Suche kennt nur Einträge.
- Einzelne Sammlungen oder Felder von der Suche ausnehmen, außer über das Feld `noindex` eines Eintrags.
- Das Hervorheben der gesuchten Wörter in den Ergebnissen.
- Feeds im RSS- oder JSON-Format, Feeds mit dem ganzen Inhalt eines Eintrags und ein Feed für mehrere Sammlungen oder für einen Begriff.
- Ändern, wie viele Einträge ein Feed oder eine Ergebnisseite fasst.
