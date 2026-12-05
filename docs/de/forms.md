# Formulare

Über Formulare schreiben dir die Besucher deiner Website: ein Kontaktformular, die Anmeldung zu einer Veranstaltung, eine Umfrage. Du baust ein Formular im Admin aus Fragen, setzt es auf eine Seite und liest unter **Formulare**, was Besucher gesendet haben.

Ein Formular kann seine Fragen auf mehreren Seiten stellen, eine Frage erst nach einer bestimmten Antwort zeigen, Dateien annehmen, ein CAPTCHA verlangen, E-Mails versenden und jede Einsendung an einen anderen Dienst weitergeben.

> [!NOTE]
> Was du hier tun kannst, hängt von deiner Rolle ab. Einsendungen lesen, exportieren und löschen braucht das Recht **Einsendungen lesen**; Formulare anlegen, ändern und löschen braucht **Formulare verwalten**. Die Rolle Redakteur, die ferrotta mitbringt, hat das erste; siehe [Rollen](users.md#rollen).

## Ein Formular anlegen

1. Wähle in der Seitenleiste **Formulare**, dann **Neues Formular**.
2. Gib einen **Namen** auf Englisch ein, und auf Deutsch, wenn deine Website deutsche Seiten hat. Besucher sehen den Namen als Überschrift der eigenen Seite des Formulars.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem englischen Namen vor. Es ist der Name des Formulars in Templates und in seiner Adresse, wie in `/forms/contact`, und darf deshalb nur Kleinbuchstaben, Ziffern, Bindestriche und Unterstriche enthalten und beginnt mit einem Buchstaben. Es lässt sich später nicht ändern.
4. Wähle **Formular anlegen**. Das Formular öffnet sich mit seinen Fragen, die du als Nächstes anlegst.

## Die Fragen anlegen

1. Wähle **Formulare**, dann **Formular bearbeiten** neben dem Formular.
2. Wähle unter **Feld hinzufügen** die Art von Frage, die du brauchst.
3. Das neue Feld erscheint am Ende der Liste mit geöffneten Einstellungen. Fülle sie aus; siehe [Feld-Einstellungen](#feld-einstellungen).
4. Ziehe die Felder in die Reihenfolge, in der Besucher sie beantworten sollen.
5. Wähle **Speichern**.

Besucher sehen das geänderte Formular, sobald du speicherst.

### Feldtypen

| Typ | Was Besucher sehen | Was gespeichert wird |
| --- | --- | --- |
| **Text** | Ein einzeiliges Textfeld | Text ohne Zeilenumbrüche |
| **Textbereich** | Ein Feld für mehrere Zeilen | Text |
| **E-Mail** | Ein Feld für eine E-Mail-Adresse. Eine Adresse, die keine sein kann, wird abgelehnt | Die Adresse |
| **Telefon** | Ein Feld für eine Telefonnummer: Ziffern, Leerzeichen und die Zeichen `+ - / ( ) .` | Die Nummer, wie eingegeben |
| **Zahl** | Ein Feld für eine ganze Zahl oder Dezimalzahl | Eine Zahl |
| **Datum** | Eine Datumsauswahl | Ein Datum wie `2026-10-05` |
| **Auswahl** | Ein Dropdown mit den Optionen, die du festlegst | Der gespeicherte Wert der gewählten Option |
| **Optionsfelder** | Dieselben Optionen, alle sichtbar, von denen eine gewählt werden kann | Der gespeicherte Wert der gewählten Option |
| **Checkboxen** | Dieselben Optionen, von denen beliebig viele gewählt werden können | Die gespeicherten Werte der gewählten Optionen |
| **Schalter** | Ein einzelnes Häkchen mit der Bezeichnung daneben, etwa für eine Einwilligung | Ja oder nein |
| **Bewertung** | Fünf Sterne, von denen Besucher einen bis fünf wählen | Eine Zahl von 1 bis 5 |
| **Datei-Upload** | Ein Button, um eine Datei zu wählen; siehe [Besucher Dateien senden lassen](#besucher-dateien-senden-lassen) | Die Datei, dort, wo nur der Admin sie erreicht |
| **Abschnitt** | Eine Überschrift, wahlweise mit Text darunter, die das Formular gliedert | Nichts |

Felder, die Inhalte statt einer Antwort enthalten, etwa **Formatierter Text**, **Bild** oder **Inhaltsblöcke**, gehören zu [Sammlungen](collections.md#feldtypen) und lassen sich einem Formular nicht hinzufügen.

### Feld-Einstellungen

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Bezeichnung** | Die Frage, wie Besucher sie lesen. Gib sie auf Englisch ein, und auf Deutsch für deutsche Seiten |
| **Handle** | Der Name, unter dem die Antwort gespeichert wird. ferrotta schlägt einen aus der englischen Bezeichnung vor. Er lässt sich nicht mehr ändern, sobald das Formular gespeichert ist |
| **Hinweis** | Ein Hinweis unter dem Feld |
| **Optionen** | Die Wahlmöglichkeiten eines Feldes vom Typ **Auswahl**, **Optionsfelder** oder **Checkboxen**, jede mit einem gespeicherten Wert und einer Bezeichnung |
| **Breite** | Felder, die schmaler als die volle Breite sind, stehen auf ausreichend breiten Bildschirmen nebeneinander |
| **Pflichtfeld** | Besucher kommen nicht weiter, solange das Feld leer ist. Bei einem **Schalter** als Pflichtfeld muss das Häkchen gesetzt sein – so fragst du nach einer Einwilligung |
| **Dieses Feld zeigen** | Zeigt das Feld erst nach einer bestimmten Antwort; siehe [Eine Frage erst nach einer bestimmten Antwort zeigen](#eine-frage-erst-nach-einer-bestimmten-antwort-zeigen) |

> [!WARNING]
> Ein Feld zu entfernen entfernt nicht, was Besucher bereits geantwortet haben, aber Liste und Export zeigen diese Antworten nicht mehr. Eine einzelne Einsendung zeigt sie weiterhin, unter dem Handle des Feldes.

### Die Fragen auf mehreren Seiten stellen

Ein langes Formular lässt sich Schritt für Schritt leichter ausfüllen. Jeder Tab der Felder ist eine Seite des Formulars:

1. Wähle **Tab hinzufügen** und gib dem Tab einen Namen. Besucher sehen ihn über den Fragen der Seite.
2. Füge dem Tab Felder hinzu oder verschiebe ein Feld mit seiner Einstellung **Tab** dorthin.
3. Bringe die Seiten mit den Pfeilen neben dem Namen des Tabs in die richtige Reihenfolge.

Besucher beantworten Seite für Seite. Über den Fragen sehen sie, bei welchem Schritt sie sind, und einen Balken, der sich füllt. **Weiter** prüft die Antworten der Seite, bevor es weitergeht, **Zurück** führt zur vorigen Seite, ohne dass etwas verloren geht, und der Button auf der letzten Seite schickt das Formular ab.

Was ein Besucher bisher geantwortet hat, bleibt erhalten, solange seine Browser-Sitzung dauert; eine neu geladene Seite zeigt das Formular also dort, wo er es verlassen hat. Unter **Formulare** wird nichts gespeichert, bevor die letzte Seite abgeschickt ist.

### Eine Frage erst nach einer bestimmten Antwort zeigen

Ein Feld kann auf die Antwort auf eine Frage warten, die vor ihm steht, auf derselben Seite oder einer früheren:

1. Öffne die Einstellungen des Feldes und wähle die Frage unter **Dieses Feld zeigen**.
2. Wähle die **Bedingung**:

    | Bedingung | Das Feld erscheint, wenn |
    | --- | --- |
    | **ist** | Die Antwort die ist, die du angibst. Bei Checkboxen: die Option ist unter den gewählten |
    | **ist nicht** | Die Antwort eine andere ist, oder keine |
    | **ist beantwortet** | Die Frage irgendeine Antwort hat. Bei einem **Schalter**: das Häkchen ist gesetzt |
    | **ist nicht beantwortet** | Die Frage leer geblieben ist. Bei einem **Schalter**: das Häkchen ist nicht gesetzt |

3. Wähle bei **ist** und **ist nicht** die **Antwort**, mit der verglichen wird, oder gib sie ein. Bei einem Feld mit Optionen ist das eine seiner Optionen.

Solange ein Feld verborgen ist, wird es nicht abgefragt, auch wenn es ein Pflichtfeld ist, und nichts dafür gespeichert.

Ein Feld hat eine Bedingung. Mehrere zu verknüpfen oder eine ganze Seite zu überspringen ist noch nicht möglich.

### Besucher Dateien senden lassen

Ein Feld vom Typ **Datei-Upload** nimmt eine Datei an, etwa einen Lebenslauf oder das Foto eines beschädigten Pakets:

- Besucher können Bilder (JPEG, PNG, GIF, WebP, HEIC), PDFs, Text- und CSV-Dateien, Office-Dokumente (Word, Excel, PowerPoint, OpenDocument, RTF) und ZIP-Archive senden. Andere Dateien werden abgelehnt.
- Eine Datei darf bis zu 10 MB groß sein. `FORMS_MAX_UPLOAD_MB` in `.env` ändert das; alles, was ein Besucher mit einer Seite sendet, darf zusammen nicht mehr als 16 MB haben.
- Muss ein anderes Feld der Seite korrigiert werden, bleibt die Datei erhalten, und das Formular sagt, welche Datei es hat.

Dateien gehören nicht zu deinen [Assets](assets.md) und haben keine Adresse auf der Website. Sie liegen in `storage/app/private/form-uploads`, und nur wer Einsendungen lesen darf, kann sie herunterladen; siehe [Lesen, was Besucher gesendet haben](#lesen-was-besucher-gesendet-haben). E-Mails und der Webhook nennen eine Datei und ihre Größe, enthalten sie aber nicht.

Ein Formular mit einem Feld vom Typ **Datei-Upload** muss seine Einsendungen speichern, weil die Dateien keinen anderen Ort haben.

Eine Datei, die mit einem Formular gesendet wurde, das niemand abgeschlossen hat, bleibt zurück. Dieser Befehl entfernt solche Dateien, sobald sie älter als ein Tag sind; führe ihn hin und wieder aus, zum Beispiel jede Nacht:

```shell
laravel forms:prune-uploads
```

## Festlegen, was mit den Antworten geschieht

Die Karten unter den Fragen legen fest, was das Formular sagt und wohin die Antworten gehen. Wähle **Speichern**, nachdem du sie geändert hast.

### Texte

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Button-Text** | Was auf dem Button steht, der das Formular abschickt. Bleibt er leer, steht dort **Absenden** |
| **Nachricht nach dem Absenden** | Was Besucher anstelle des Formulars lesen, nachdem sie es abgeschickt haben. Bleibt sie leer, bedankt sich das Formular |
| **Weiterleiten zu** | Eine Seite deiner Website wie `/thanks` oder eine vollständige Adresse. Besucher werden dorthin geleitet, statt die Nachricht zu lesen |

### Einsendungen

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Einsendungen speichern** | Bewahrt unter **Formulare** auf, was Besucher senden, zum Lesen und Exportieren. Bei einem neuen Formular ist es eingeschaltet |
| **Per E-Mail benachrichtigen** | Bis zu zehn Adressen, durch Kommas getrennt, die zu jeder Einsendung eine E-Mail erhalten. Hat das Formular ein Feld vom Typ **E-Mail**, geht eine Antwort auf diese E-Mail an den Besucher |
| **Webhook** | Eine Adresse, die jede Einsendung erhält; siehe [Einsendungen an einen anderen Dienst weitergeben](#einsendungen-an-einen-anderen-dienst-weitergeben) |

Ein Formular, das seine Einsendungen weder speichert noch weitergibt, würde sie verlieren; deshalb speichert ferrotta es so nicht.

E-Mails werden nur versendet, wenn der E-Mail-Versand eingerichtet ist; siehe [E-Mail](email.md).

### Bestätigungs-E-Mail

Ein Formular mit einem Feld vom Typ **E-Mail** kann der Person schreiben, die es ausgefüllt hat:

1. Speichere das Formular einmal, nachdem du das **E-Mail**-Feld hinzugefügt hast.
2. Wähle unter **Senden an** dieses Feld.
3. Gib **Betreff** und **Text** ein oder lass sie leer, um die üblichen zu verwenden.

Im Text steht das Handle eines Feldes in geschweiften Klammern für die Antwort des Besuchers: Aus `Hallo {name}` wird „Hallo Ada“. Eine Leerzeile beginnt einen neuen Absatz.

### Schließen

| Einstellung | Was sie bewirkt |
| --- | --- |
| **Höchstzahl an Einsendungen** | Das Formular schließt, sobald es so viele gespeicherte Einsendungen hat, über alle Websites hinweg |
| **Letzter Tag** | Das Formular nimmt Einsendungen bis zum Ende dieses Tages an |

Ein geschlossenes Formular sagt das anstelle seiner Fragen. Lass beides leer, damit das Formular offen bleibt.

## Ein Formular auf deine Website setzen

Es gibt drei Wege, und ein Formular kann auf allen zugleich gezeigt werden.

### Auf der Seite eines Eintrags

Redakteure wählen ein Formular in einem Eintrag aus, so wie sie ein Bild wählen:

1. Öffne den Blueprint der Sammlung und füge ein Feld vom Typ **Formular** hinzu; siehe [Sammlungen](collections.md#feldtypen). Damit Redakteure Formulare frei zwischen anderen Inhalten platzieren können, füge das Feld stattdessen einem [Blocktyp](collections.md#blocktypen) hinzu, etwa einem Block namens „Formular“.
2. Speichere den Blueprint, öffne einen Eintrag und wähle das Formular im neuen Feld.

Die Seiten, die ferrotta mitbringt, zeigen das Formular dort, wo das Feld steht. Ein eigenes Template übergibt das Feld an `form()`, wie in `{{ form(entry.contact) }}`, oder `{{ form(block.which) }}` für einen Block. Ein Feld, das leer geblieben ist, zeigt nichts.

### Auf einer eigenen Seite

Jedes Formular hat eine Seite unter `/forms/`, gefolgt von seinem Handle, etwa `/forms/contact`. **Formular öffnen** oben auf der Seite des Formulars im Admin führt dorthin. Verlinke sie aus einem [Menü](navigation.md) oder aus jedem Text.

### In einem Template

Um dasselbe Formular auf jeder Seite zu zeigen, die ein [Template](site.md#das-aussehen-einer-seite-ändern) zeichnet, rufe `form()` mit dem Handle des Formulars auf:

```html
{{ form("contact") }}
```

Ein Handle, das kein Formular hat, zeigt nichts.

### Wie ein Formular auf der Seite funktioniert

Das Formular sendet seine Antworten, ohne die Seite zu verlassen. In einem Browser ohne JavaScript führt das Abschicken der ersten Seite zur eigenen Seite des Formulars, wo es genauso funktioniert, nur mit neu geladenen Seiten.

Wie ein Formular aussieht, bestimmt `resources/views/site/_form.html`, das du wie jedes andere Template ändern kannst. `resources/views/site/_form-page.html` zeichnet die eigene Seite des Formulars.

Mit mehr als einer [Website](websites.md) zeigt ein Formular die Bezeichnungen in der Sprache der Website und steht auf jeder Website zur Verfügung. Jede Einsendung merkt sich die Website, auf der sie gesendet wurde.

## Lesen, was Besucher gesendet haben

1. Wähle **Formulare**, dann den Namen des Formulars.
2. Die Liste zeigt die Einsendungen der Website, die oben im Admin gewählt ist, das Neueste zuerst, mit den Antworten auf die ersten drei Fragen.
3. Wähle das Datum einer Einsendung, um alle ihre Antworten zu lesen. Eine Datei, die ein Besucher gesendet hat, ist ein Link, der sie herunterlädt.

**Als CSV exportieren** lädt alle Einsendungen der Liste als Datei herunter, die Tabellenprogramme öffnen, mit einer Spalte pro Frage.

Um eine Einsendung zu entfernen, öffne sie, wähle **Einsendung löschen** und bestätige. Sie ist endgültig weg, ebenso ihre Dateien.

## Einsendungen an einen anderen Dienst weitergeben

Ein Formular mit einem **Webhook** sendet jede Einsendung als `POST`-Anfrage mit einem JSON-Inhalt an diese Adresse:

```json
{
    "form": "contact",
    "site": "default",
    "submitted_at": "2026-12-03T14:05:00Z",
    "data": { "name": "Ada", "email": "ada@example.com", "message": "Hallo" }
}
```

`data` enthält die Antworten unter den Handles ihrer Felder. Eine Datei wird mit `name` und `size` angegeben. Antwortet die Adresse nicht innerhalb von zehn Sekunden mit Erfolg, versucht ferrotta es nach zehn Sekunden und noch einmal nach einer Minute erneut und gibt dann auf. Die Einsendung selbst bleibt in jedem Fall gespeichert.

## Schutz vor Spam

Jedes Formular hat ein Feld, das Menschen nicht sehen. Einem Programm, das es ausfüllt, wird wie einem Besucher gedankt, und was es gesendet hat, wird verworfen. Von einer Adresse können außerdem höchstens 30 Formularseiten pro Minute gesendet werden.

### Ein CAPTCHA verlangen

Mit einem CAPTCHA bestehen Besucher eine kurze Prüfung, bevor das Formular abgeschickt wird. ferrotta arbeitet mit drei Diensten; jeder gibt dir einen Site-Key und einen Secret-Key, sobald du deine Website dort angemeldet hast:

| `CAPTCHA_PROVIDER` | Dienst |
| --- | --- |
| `turnstile` | Cloudflare Turnstile |
| `hcaptcha` | hCaptcha |
| `recaptcha` | Google reCAPTCHA v2 („Ich bin kein Roboter“) |

1. Trage den Dienst und seine Schlüssel in `.env` ein und starte ferrotta neu:

    ```ini
    CAPTCHA_PROVIDER=turnstile
    CAPTCHA_SITE_KEY=your-site-key
    CAPTCHA_SECRET=your-secret-key
    ```

2. Öffne das Formular, schalte unter **Schutz vor Spam** **CAPTCHA verlangen** ein und wähle **Speichern**.

Die Prüfung erscheint über dem Button, der das Formular abschickt, auf der letzten Seite. Ein Formular, das ohne bestandene Prüfung gesendet wird, kommt mit den Antworten und der Bitte um Bestätigung zurück. Solange kein Dienst eingerichtet ist, bewirkt der Schalter nichts, und das Formular sagt das im Admin.

Gut zu wissen:

- Die Prüfung zeichnet das Skript des Dienstes; Besucher brauchen für ein Formular mit CAPTCHA also JavaScript, und ihr Browser spricht mit dem Dienst. Erwähne den Dienst in deiner Datenschutzerklärung.
- Ist der Dienst nicht erreichbar, wird das Formular nicht gesendet, statt alles durchzulassen.

## Wo Formulare gespeichert sind

Jedes Formular ist eine Datei in `content/forms`, benannt nach seinem Handle: `content/forms/contact.yaml`. Die Datei enthält den Namen des Formulars, seine Fragen und seine Einstellungen, sodass du sie mit dem Rest von `content` unter Versionskontrolle halten kannst. Einsendungen liegen in der Datenbank.

## Ein Formular löschen

1. Wähle **Formulare**, dann **Formular bearbeiten** neben dem Formular.
2. Wähle **Formular löschen** und bestätige.

Das Formular und alles, was Besucher darüber gesendet haben, ist endgültig weg. Seiten, die das Formular zeigen, zeigen an seiner Stelle nichts.

## Was noch nicht möglich ist

- Mehr als eine Datei pro Upload-Feld und Dateien als Anhang der E-Mails.
- Felder für eine Adresse, eine Unterschrift oder eine Rangfolge sowie die Auswahl zwischen Bildern.
- Mehr als eine Bedingung pro Feld und das Überspringen von Seiten abhängig von einer Antwort.
- Andere CAPTCHA-Dienste als die drei oben und die Beschränkung eines Formulars auf angemeldete Besucher.
- Diagramme der Antworten. Der Export enthält alles für eine Tabellenkalkulation.
- Einsendungen direkt an einen Newsletter- oder CRM-Dienst weitergeben. Ein Webhook erreicht Dienste, die einen annehmen.
- Das Handle eines Formulars umbenennen.
