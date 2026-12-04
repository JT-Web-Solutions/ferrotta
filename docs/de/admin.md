# Im Admin zurechtfinden

Nach dem [Anmelden](signing-in.md) arbeitest du im Admin. Diese Seite erklärt, was du auf dem Bildschirm siehst und wie du die Sprache änderst.

## Die Seitenleiste

Über die Seitenleiste links wechselst du zwischen den Bereichen des Admins. Sie ist in drei Abschnitte gegliedert:

| Abschnitt | Bereich | Wofür er da ist | Status |
| --- | --- | --- | --- |
| **Übersicht** | **Dashboard** | Deine Startseite | Verfügbar |
| **Inhalte** | **Sammlungen** | [Einträge](entries.md) wie Seiten oder Artikel | Verfügbar |
| | **Taxonomien** | [Themen, Schlagwörter und andere Begriffe](taxonomies.md), die Einträge sortieren | Verfügbar |
| | **Navigation** | [Die Menüs deiner Website](navigation.md) | Verfügbar |
| | **Assets** | Bilder und Dateien | Verfügbar |
| | **Globals** | [Werte, die die ganze Website teilt](globals.md), etwa die Einstellungen für Suchmaschinen | Verfügbar |
| | **Formulare** | [Formulare für deine Besucher](forms.md) und was sie gesendet haben | Verfügbar |
| **System** | **Freigaben** | [Workflows](versions.md#einen-freigabe-workflow-einrichten), mit denen Einträge vor dem Veröffentlichen freigegeben werden | Verfügbar |
| | **Benutzer** | [Personen, die sich anmelden können](users.md), und ihre Rollen | Verfügbar |
| | **Einstellungen** | [Der Seiten-Cache, E-Mail und das System](settings.md) | Verfügbar |

Die Seitenleiste zeigt die Bereiche, die deine Rolle erlaubt. Ein Administrator sieht alle; die mitgelieferte Rolle Redakteur sieht die unter **Übersicht** und **Inhalte**; siehe [Rollen](users.md#rollen).

Oben in der Seitenleiste bringt dich der Name deiner Website zurück zum Dashboard. Unten öffnet dein Name ein Menü, in dem du [dein Passwort ändern](passwords.md#dein-passwort-ändern) und [dich abmelden](signing-in.md#abmelden) kannst.

### Mehr Platz schaffen

Um die Seitenleiste auf einen schmalen Streifen mit Symbolen einzuklappen, wähle die Schaltfläche oben links auf der Seite neben dem Seitentitel oder drücke <kbd>Strg</kbd> + <kbd>B</kbd> (<kbd>⌘</kbd> + <kbd>B</kbd> auf einem Mac). Auf dieselbe Weise klappst du sie wieder aus. Solange sie eingeklappt ist, zeigt dir ein Symbol seinen Namen, wenn du mit dem Mauszeiger darauf zeigst.

Auf einem Smartphone oder in einem schmalen Fenster ist die Seitenleiste ausgeblendet. Dieselbe Schaltfläche schiebt sie über die Seite.

## Die Fußzeile

Am unteren Rand jeder Seite zeigt die Fußzeile den Copyright-Hinweis und die Version des CMS, mit der du arbeitest. Nenne die Version, wenn du ein Problem meldest.

## Meldungen

Wenn du etwas speicherst, anlegst oder löschst, erscheint unten rechts im Fenster eine kurze Meldung, die nach fünf Sekunden wieder verschwindet. Ein grünes Häkchen bestätigt, dass es geklappt hat. Ein rotes Zeichen bedeutet, dass nichts gespeichert wurde, weil etwas fehlt oder ungültig ist; die Felder, die du korrigieren musst, sind im Formular markiert.

## Fehlerseiten

Kann eine Seite nicht gezeigt werden, erklärt CRUST auf einer eigenen Seite, warum, mit der Nummer des Fehlers über der Erklärung:

| Nummer | Seite | Was sie bedeutet |
| --- | --- | --- |
| 403 | **Du hast keinen Zugriff auf diese Seite** | Deine [Rolle](users.md#rollen) umfasst diesen Bereich nicht |
| 404 | **Diese Seite gibt es nicht** | Die Adresse stimmt nicht, oder ihr Ziel wurde gelöscht |
| 419 | **Diese Seite ist abgelaufen** | Die Seite war zu lange geöffnet. Wähle **Seite neu laden** und wiederhole deinen letzten Schritt |
| 429 | **Zu viele Anfragen** | Zu viel in kurzer Zeit, etwa mehrere Anmeldeversuche. Warte einen Moment |
| 500 | **Etwas ist schiefgelaufen** | Der Server konnte die Anfrage nicht abschließen. Die Ursache steht im Log unter `storage/logs` |
| 503 | **Gleich wieder da** | An der Website wird gerade gearbeitet |

**Zurück** führt dorthin, woher du gekommen bist, **Zum Dashboard** öffnet das Dashboard. Besucher deiner Website sehen dieselben Seiten, mit **Zur Startseite** stattdessen.

Solange `APP_DEBUG` auf `true` steht, wie während der Entwicklung, zeigt ein Serverfehler statt **Etwas ist schiefgelaufen** eine technische Seite mit der Ursache.

## Tastenkürzel

| Kürzel unter Windows und Linux | Kürzel auf einem Mac | Was es bewirkt |
| --- | --- | --- |
| <kbd>Strg</kbd> + <kbd>S</kbd> | <kbd>⌘</kbd> + <kbd>S</kbd> | Speichert die Seite, die du bearbeitest, wie deren Schaltfläche **Speichern** |
| <kbd>Strg</kbd> + <kbd>F</kbd> | <kbd>⌘</kbd> + <kbd>F</kbd> | Springt in das Feld **Suchen** der Seite |
| <kbd>Strg</kbd> + <kbd>K</kbd> | <kbd>⌘</kbd> + <kbd>K</kbd> | Öffnet oder schließt die [Dokumentation](#hilfe-erhalten) |
| <kbd>Strg</kbd> + <kbd>B</kbd> | <kbd>⌘</kbd> + <kbd>B</kbd> | Klappt die Seitenleiste ein oder aus |

Die Schaltflächen und das Suchfeld zeigen ihr Kürzel an, du musst es dir also nicht merken.

Speichern funktioniert auf jeder Seite mit einem Formular: bei Einträgen, Blueprints, einer neuen Sammlung und deinem Passwort. Suchen funktioniert in den Listen der Sammlungen und Einträge. Auf Seiten ohne Formular oder Suchfeld tun diese beiden Kürzel das, was dein Browser sonst mit ihnen macht, zum Beispiel den Text der Seite durchsuchen.

## Hilfe erhalten

Wähle oben rechts auf einer beliebigen Seite **Dokumentation** oder drücke <kbd>Strg</kbd> + <kbd>K</kbd> (<kbd>⌘</kbd> + <kbd>K</kbd> auf einem Mac). Diese Dokumentation öffnet sich in einem Bereich neben der Seite und beginnt mit dem Thema, das zu dem passt, woran du gerade arbeitest. Links zwischen den Themen bleiben in diesem Bereich, und **Alle Themen** bringt dich zur Übersicht.

Die Seite dahinter bleibt, wie sie ist. Du kannst also beim Bearbeiten etwas nachschlagen, ohne ungespeicherte Änderungen zu verlieren. Schließe den Bereich mit der Schaltfläche oben rechts darin, mit <kbd>Esc</kbd> oder erneut mit dem Kürzel.

Um etwas zu finden, tippe oben im Bereich in **Dokumentation durchsuchen**. Der Cursor steht beim Öffnen schon dort, du kannst also sofort lostippen. CRUST listet jeden Abschnitt auf, der alle eingegebenen Wörter enthält, zusammen mit dem Thema, zu dem er gehört; wähle einen aus, um das Thema an dieser Stelle zu öffnen. Groß- und Kleinschreibung spielen keine Rolle. Leere das Feld, um zu dem Thema zurückzukehren, das du gerade gelesen hast.

Die Dokumentation folgt der Sprache des Admins: Sie ist auf Deutsch, wenn der Admin auf Deutsch ist, und sonst auf Englisch. Die Suche durchsucht die Sprache, in der du liest.

## Das Dashboard

Das Dashboard ist die erste Seite, die du siehst. Es zeigt für jeden Hauptbereich eine Karte: Wähle **Öffnen** auf der Karte **Sammlungen**, um zu deinen Inhalten zu gelangen. Warten Einträge auf eine [Freigabe](versions.md#einen-eintrag-freigeben-oder-ablehnen), die du erteilen darfst, listet das Dashboard sie unter **Wartet auf deine Freigabe** auf. Eine Übersicht über deine Inhalte folgt noch.

## Die Sprache ändern

Den Admin gibt es auf Englisch und Deutsch.

1. Wähle oben rechts auf einer beliebigen Seite die Sprachschaltfläche. Sie zeigt die aktuelle Sprache.
2. Wähle **English** oder **Deutsch**.

Die Seite wechselt sofort, und deine Wahl bleibt auch nach dem Abmelden erhalten. Du kannst die Sprache auch schon auf der Anmeldeseite ändern, bevor du dich anmeldest.

Solange du selbst keine Sprache gewählt hast, verwendet CRUST die Sprache deines Browsers, wenn sie Englisch oder Deutsch ist, und sonst Englisch.

> [!NOTE]
> Deine Wahl merkt sich der Browser, in dem du sie getroffen hast, nicht dein Konto. Auf einem anderen Gerät oder in einem anderen Browser wählst du sie noch einmal.
