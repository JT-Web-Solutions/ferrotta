# Taxonomien

Eine Taxonomie sortiert Einträge nach etwas, das sie gemeinsam haben: die Themen eines Blogs, die Schlagwörter eines Rezepts, die Abteilungen eines Teams. Sie ist eine Liste von Begriffen, etwa „Rust“ oder „Dessert“. Redakteure geben einem Eintrag seine Begriffe, und deine Website kann sie zeigen, verlinken und jeden Eintrag auflisten, der einen Begriff trägt.

Öffne **Taxonomien** in der Seitenleiste, um die Taxonomien deiner Website zu sehen und wie viele Begriffe jede hat.

## Eine Taxonomie anlegen

Du brauchst die Berechtigung **Taxonomien verwalten**; siehe [Benutzer](users.md#was-eine-rolle-erlauben-kann).

1. Öffne **Taxonomien** und wähle **Neue Taxonomie**.
2. Gib einen **Namen** ein, auf Englisch und, wenn du magst, auf Deutsch. Der Admin zeigt den Namen in der Sprache, in der er genutzt wird.
3. Prüfe das **Handle**. Es ist der Name der Taxonomie in Templates und Dateien, wird aus dem englischen Namen gebildet und lässt sich später nicht ändern. Es besteht aus Kleinbuchstaben, Ziffern und Unterstrichen und beginnt mit einem Buchstaben.
4. Damit die Begriffe Seiten auf deiner Website bekommen, gib eine **Adresse auf der Website** ein, etwa `/topics/{slug}`; siehe [Seiten für Begriffe](#seiten-für-begriffe). Lass sie leer, wenn die Begriffe Einträge nur kennzeichnen.
5. Wähle **Taxonomie anlegen**.

ferrotta zeigt dann die Begriffe der Taxonomie, wo du die ersten hinzufügst.

Um Namen oder Adresse später zu ändern, öffne **Taxonomien** und wähle neben der Taxonomie **Einstellungen**.

## Begriffe hinzufügen und ändern

Du brauchst die Berechtigung **Begriffe bearbeiten**.

1. Öffne **Taxonomien** und wähle eine Taxonomie.
2. Tippe den Namen eines neuen Begriffs in das Feld oben und wähle **Begriff hinzufügen**.

Ein Begriff hat einen Namen und einen Slug. Der Slug ist der Name des Begriffs in Adressen und Templates; ferrotta bildet ihn aus dem Namen, aus „Web Design“ wird also `web-design`. Zwei Begriffe einer Taxonomie können nicht denselben Slug haben.

Um einen Begriff umzubenennen oder seinen Slug zu ändern, wähle seinen Namen, ändere ihn und wähle **Speichern**. Einträge behalten den Begriff dabei. Wer den Slug ändert, ändert die Adresse der Seite des Begriffs; Links anderer Websites auf die alte Adresse funktionieren dann nicht mehr.

Hat eine Taxonomie viele Begriffe, findet das Suchfeld über der Liste einen Begriff über Namen oder Slug.

### Begriffe auf mehreren Websites

Begriffe gehören allen deinen [Websites](websites.md) gemeinsam. Ein Begriff behält überall seinen Slug, aber jede Website außer der Standard-Website darf ihn anders nennen: Öffne den Begriff und fülle **Name auf „…“** für diese Website aus. Eine Website ohne eigenen Namen zeigt den üblichen Namen des Begriffs.

### Einen Begriff löschen

Öffne den Begriff, wähle **Begriff löschen** und bestätige. Der Begriff ist endgültig weg. Einträge, die ihn trugen, bleiben, wie sie sind, und zeigen ihn einfach nicht mehr.

## Einträgen Begriffe geben

Einträge bekommen Begriffe über ein Feld:

1. Öffne den Blueprint der Sammlung und füge ein Feld vom Typ **Begriffe** hinzu; siehe [Sammlungen](collections.md#feldtypen).
2. Wähle unter **Taxonomie** die Taxonomie, aus der das Feld seine Begriffe nimmt. Um zu begrenzen, wie viele Begriffe ein Eintrag tragen darf, etwa eine Kategorie, gib eine **Maximale Anzahl an Begriffen** ein.
3. Speichere den Blueprint.

In einem Eintrag ist das Feld ein Suchfeld. Tippe, um einen Begriff zu finden, und wähle ihn; die Begriffe eines Eintrags erscheinen über dem Feld, in der Reihenfolge, in der sie gewählt wurden, jeder mit einem Button zum Entfernen. Darfst du Begriffe bearbeiten, bietet das Feld bei einem Wort, das die Taxonomie noch nicht hat, an, es hinzuzufügen; du musst den Eintrag dafür nicht verlassen.

Eine Sammlung kann mehrere Felder vom Typ **Begriffe** haben, für dieselbe Taxonomie oder für verschiedene, ebenso ein [Global-Set](globals.md), eine wiederholbare Gruppe und ein Inhaltsblock.

## Seiten für Begriffe

Eine Taxonomie mit einer **Adresse auf der Website** hat eigene Seiten. Mit `/topics/{slug}`:

- `/topics/rust` ist die Seite des Begriffs mit dem Slug `rust`. Sie listet die veröffentlichten Einträge mit dem Begriff, die neuesten zuerst und zehn pro Seite, aus jeder Sammlung, die ein Feld vom Typ **Begriffe** für die Taxonomie hat.
- `/topics` listet alle Begriffe der Taxonomie nach Namen, jeden mit Link zu seiner Seite.

Die Adresse braucht einen Ordner vor `{slug}`, `/{slug}` allein ist also nicht möglich, und sie darf keine sein, die eine Sammlung oder eine andere Taxonomie schon hat.

Gut zu wissen:

- Für die Seite eines Begriffs zählen nur Felder, die direkt in einer Sammlung stehen. Ein Feld vom Typ **Begriffe** in einer wiederholbaren Gruppe oder einem Inhaltsblock zeigt seine Begriffe, bringt den Eintrag aber nicht auf deren Seiten.
- Auf einer anderen Website als der Standard-Website liegen die Seiten unter der Adresse dieser Website, etwa `/de/topics/rust`, und listen die Einträge dieser Website.
- Die [Sitemap](site.md#sitemap-und-robotstxt) nennt die Liste der Begriffe und die Seite jedes Begriffs, den mindestens ein veröffentlichter Eintrag trägt.
- Die Seiten, die ferrotta mitbringt, zeigen die Begriffe eines Eintrags als Links zu ihren Seiten.

Wie du das Aussehen dieser Seiten änderst oder Begriffe an anderer Stelle zeigst, steht unter [Taxonomien in Templates](site.md#taxonomien-in-templates).

## Eine Taxonomie löschen

Öffne **Taxonomien**, wähle neben der Taxonomie **Einstellungen**, dann **Taxonomie löschen** und bestätige. Die Taxonomie und alle ihre Begriffe werden endgültig entfernt. Einträge bleiben, zeigen die Begriffe aber nicht mehr. Ein Feld vom Typ **Begriffe**, das die Taxonomie noch nennt, bleibt in seinem Blueprint und zeigt nichts, bis du es entfernst oder auf eine andere Taxonomie zeigen lässt.

## Wo Taxonomien gespeichert sind

Jede Taxonomie ist eine Datei in `content/taxonomies`, benannt nach ihrem Handle, etwa `content/taxonomies/topics.yaml`. Nimm diese Dateien mit dem Rest von `content` in die Versionsverwaltung. Die Begriffe selbst liegen in der Datenbank, wie Einträge.

## Was noch nicht möglich ist

- Felder für Begriffe, etwa eine Beschreibung oder ein Bild. Ein Begriff hat einen Namen und einen Slug.
- Begriffe unterhalb anderer Begriffe, etwa eine Kategorie mit Unterkategorien.
- Die Liste der Einträge im Admin nach einem Begriff filtern.
- Zählen, wie viele Einträge einen Begriff tragen.
- Zwei Begriffe zu einem zusammenführen.
