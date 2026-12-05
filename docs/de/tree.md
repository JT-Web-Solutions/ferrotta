# Seitenbaum

Eine Sammlung kann ihre Einträge als Seitenbaum anordnen. Eine Seite kann dann unter einer anderen liegen, und ihre Adresse zeigt das: Die Seite **Design** unter **Leistungen** liegt unter `/leistungen/design`. Seiten behalten außerdem die Reihenfolge, die du ihnen gibst, und ein Menü auf deiner Website kann ihr folgen.

Ein Baum passt zu den Seiten einer Website: Leistungen mit ihren Details, ein Bereich über das Unternehmen mit Team und Jobs oder die Kapitel eines Handbuchs. Ein Blog oder eine Liste von Neuigkeiten braucht keinen.

## Den Baum für eine Sammlung einschalten

1. Wähle **Sammlungen** und dann die Sammlung.
2. Schalte **Einträge als Seitenbaum anordnen** ein. Der Schalter braucht eine **Adresse auf der Website**; siehe [Einer Sammlung eine Adresse geben](site.md#einer-sammlung-eine-adresse-geben).
3. Wähle **Speichern**.

Noch bewegt sich nichts: Jeder Eintrag steht ganz oben im Baum und behält seine Adresse.

## Die Seiten anordnen

1. Wähle die Sammlung unter **Sammlungen** in der Seitenleiste und dann **Seitenbaum** über der Liste der Einträge.
2. Ändere den Baum:

    | Um | Tu das |
    | --- | --- |
    | Die Reihenfolge zu ändern | Ziehe eine Seite an ihrem Griff links |
    | Eine Seite unter die Seite davor zu legen | Wähle den Pfeil nach rechts |
    | Eine Seite eine Ebene nach oben zu holen | Wähle den Pfeil nach links |

    Die Seiten unter einer Seite wandern mit.

3. Wähle **Speichern** oder drücke <kbd>Strg</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> auf einem Mac). Bis dahin ändert sich auf deiner Website nichts.

Der Baum kann so tief sein, wie du willst. Bei mehr als einer [Website](websites.md) hat jede ihren eigenen Baum; wähle die Website oben im Admin.

Die [Startseite](site.md#die-startseite) bleibt ganz oben und kann keine Seiten unter sich haben, denn ihre Adresse ist `/`.

Hat jemand eine Seite angelegt oder gelöscht, während du geordnet hast, sagt ferrotta das und lädt den Baum neu, statt zu speichern.

## Eine Seite unter einer anderen anlegen

Wähle das **+** neben einer Seite im Baum. Das Formular für einen neuen Eintrag öffnet sich und sagt, unter welcher Seite die neue liegen wird.

Eine Seite, die du mit **Neuer Eintrag** anlegst, steht zunächst ganz oben im Baum, hinter den anderen. Verschiebe sie von dort.

Das Formular eines Eintrags zeigt unter dem **Slug**, unter welchen Seiten er liegt. Um die Seite woanders hinzulegen, nutze **Seitenbaum**.

## Was mit Adressen geschieht

Die Adresse einer Seite besteht aus den Slugs der Seiten über ihr und ihrem eigenen: `/leistungen/design/logos`.

- Verschiebst du eine veröffentlichte Seite im Baum oder änderst den Slug einer Seite über ihr, legt ferrotta von jeder alten Adresse eine dauerhafte Weiterleitung zur neuen an. Siehe [Weiterleitungen, die ferrotta für dich anlegt](redirects.md#weiterleitungen-die-ferrotta-für-dich-anlegt).
- Löschst du eine Seite, rücken die Seiten unter ihr an ihre Stelle, und ihre alten Adressen leiten weiter.
- Schaltest du den Baum aus, steht jede Seite wieder ganz oben, unter `/logos`, und die alten Adressen leiten weiter. Die Anordnung bleibt erhalten, falls du den Baum wieder einschaltest.

Ein Entwurf hat seinen Platz im Baum wie jede andere Seite. Veröffentlichte Seiten unter ihm behalten den Slug des Entwurfs in ihrer Adresse, und die eigene Adresse des Entwurfs zeigt **Seite nicht gefunden**, bis er veröffentlicht ist.

## Der Baum in Templates

Das Template einer Seite bekommt, was es braucht, um zu zeigen, wo die Seite steht:

| Name | Was er enthält |
| --- | --- |
| `breadcrumbs` | Der Weg von oben zur Seite: jede Seite über ihr und dann die Seite selbst, mit `title`, `url` und `current` (`true` für die Seite selbst). In einer Sammlung mit [Übersichtsseite](site.md#die-einträge-einer-sammlung-auflisten) steht diese zuerst. Sammlungen ohne Baum bekommen ihn auch |
| `parent` | Die Seite über dieser mit `id`, `title`, `slug` und `url`, oder nichts ganz oben |
| `children` | Die veröffentlichten Seiten direkt unter dieser, in ihrer Reihenfolge, jede mit `id`, `title`, `slug` und `url` |
| `entry.parent_id`, `entry.depth` | Die Id der Seite darüber und wie viele Seiten über dieser liegen. Jeder Eintrag eines Baums hat beides, auch in [Listen](site.md#listen-von-einträgen-in-templates) und in der [API](api.md) |

Ein Brotkrumenpfad über dem Titel einer Seite:

```html
<nav aria-label="Breadcrumb">
    {% for step in breadcrumbs %}
        {% if step.current %}<span aria-current="page">{{ step.title }}</span>
        {% else %}<a href="{{ step.url }}">{{ step.title }}</a> ›{% endif %}
    {% endfor %}
</nav>
```

Die Seiten unter der aktuellen, wie auf einer Übersicht der Leistungen:

```html
{% if children %}
    <ul>
        {% for child in children %}<li><a href="{{ child.url }}">{{ child.title }}</a></li>{% endfor %}
    </ul>
{% endif %}
```

`entries()` listet einen Baum mit `sort="position"` in seiner Reihenfolge. Ein Menü der Seiten ganz oben:

```html
{% for page in entries("pages", sort="position") %}
    {% if page.depth == 0 %}<a href="{{ page.url }}">{{ page.title }}</a>{% endif %}
{% endfor %}
```

Die strukturierten Daten, die ferrotta für [Suchmaschinen](seo.md#was-jede-seite-über-sich-sagt) schreibt, nennen die Seiten über einer Seite als ihren Brotkrumenpfad.

## In der Datei der Sammlung

`tree: true` in `content/collections/{handle}.yaml` schaltet den Baum ein. Es braucht eine `route`. Wo jeder Eintrag im Baum steht, ist bei den Einträgen in der Datenbank gespeichert, nicht in der Datei.

## Was noch nicht möglich ist

- Zwei Seiten mit demselben Slug in einer Sammlung, auch unter verschiedenen Seiten. `/leistungen/kontakt` und `/kontakt` brauchen verschiedene Slugs.
- Die Seite darüber im Formular eines Eintrags wählen oder eine Seite in eine andere Sammlung verschieben.
- Die Anordnung freigeben lassen oder als Entwurf aufbewahren. Ein gespeicherter Baum ist sofort live, auch in Sammlungen mit [Versionen](versions.md).
- Einen ganzen Zweig auf einmal auf eine andere [Website](websites.md) bringen. Ein Eintrag, der für eine andere Website angelegt wird, kommt unter die Seite, unter der sein Original liegt, sofern die Website sie hat, und sonst ganz nach oben.
- Importierte Einträge unter eine Seite legen. Ein [CSV-Import](import.md) fügt sie ganz oben an.
- [Menüs](navigation.md), die dem Baum von selbst folgen. Baue so ein Menü in einem Template mit `entries()`.
- Teile eines großen Baums im Admin einklappen.
