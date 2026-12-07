# Einträge

Ein Eintrag ist ein einzelner Inhalt, zum Beispiel eine Seite oder ein Artikel. Jeder Eintrag gehört zu einer [Sammlung](collections.md), die festlegt, welche Felder er hat. Diese Seite erklärt, wie du Einträge im Admin anlegst, bearbeitest und löschst.

## Deine Einträge finden

1. Wähle in der Seitenleiste **Sammlungen**. Du siehst alle Sammlungen und die Zahl ihrer Einträge.
2. Wähle den Namen einer Sammlung, um ihre Einträge zu öffnen.

Die Liste zeigt zu jedem Eintrag **Titel**, **Slug**, **Status** (**Veröffentlicht**, **Entwurf** oder **Geplant für** ein Datum) und wann er **Zuletzt geändert** wurde. Der zuletzt geänderte Eintrag steht oben. Eine Sammlung mit mehr als 25 Einträgen wird auf mehrere Seiten verteilt; mit **Zurück** und **Weiter** unter der Liste blätterst du zwischen ihnen.

Um einen Eintrag zu finden, tippe in das Feld **Suchen** über der Liste. Die Liste wird schon beim Tippen kürzer; leere das Feld, um wieder alles zu sehen. Die Suche berücksichtigt Titel, Slugs und den Inhalt der Felder, auch Änderungen, die noch nicht veröffentlicht sind. Bei mehreren Wörtern muss ein Eintrag jedes davon enthalten, in beliebiger Reihenfolge. Die Liste markiert, was sie gefunden hat, und zeigt bei einem Eintrag, der über seine Felder gefunden wurde, den Text um die Fundstelle unter dem Titel.

Um nur Einträge in einem bestimmten Zustand zu sehen, wähle ihn neben der Suche: **Veröffentlicht**, **Entwurf** oder **Geplant**, in einer Sammlung mit [Versionen](versions.md) auch **Unveröffentlichte Änderungen** und **Wartet auf Freigabe**. **Jeder Status** zeigt wieder alle. Suche und Status wirken zusammen.

**Filter** daneben grenzt die Liste weiter ein:

- **Nach dem Wert eines Feldes:** Wähle das **Feld** und tippe oder wähle seinen **Wert**. Kurze Texte, E-Mail-Adressen, Telefonnummern, Daten, Uhrzeiten und Farben passen, wenn sie enthalten, was du tippst; Zahlen, Schalter, Bewertungen und Felder mit Optionen passen beim genauen Wert. Andere Feldtypen, etwa formatierter Text oder Bilder, werden nicht angeboten; was Texte enthalten, findet die Suche.
- **Nach einem Datum:** Wähle **Zuletzt geändert**, **Angelegt** oder **Veröffentlichungsdatum** und den ersten und den letzten Tag. Einer der beiden Tage genügt.

Beides wirkt mit der Suche und dem Status zusammen. **Filter aufheben** zeigt wieder alles.

Um die Liste zu sortieren, wähle die Überschrift von **Titel**, **Slug**, **Angelegt** oder **Zuletzt geändert**. Ein Pfeil zeigt die Reihenfolge; wähle die Überschrift erneut, um sie umzukehren. **Angelegt** ist nur auf breiten Bildschirmen zu sehen.

Mit mehr als einer [Website](websites.md) zeigt die Liste die Einträge der Website, die oben im Admin gewählt ist, und nennt diese Website neben dem Titel der Sammlung. Unter der Liste bietet **Noch nicht auf „…“** die Einträge der Standard-Website an, die diese Website nicht hat.

### Mehrere Einträge auf einmal ändern

Setze den Haken vor jedem Eintrag, den du meinst, oder den Haken in der Überschrift für alle Einträge der Seite. Eine Leiste über der Liste nennt, wie viele ausgewählt sind, und bietet an:

- **Veröffentlichen:** bringt die ausgewählten Einträge sofort auf die Website. In einer Sammlung mit [Versionen](versions.md) gehen auch ihre unveröffentlichten Änderungen live, und ein Eintrag, der eine Freigabe braucht, wird stattdessen dafür eingereicht.
- **Zurückziehen:** nimmt sie von der Website. Sie bleiben als Entwürfe erhalten.
- **Löschen:** entfernt sie endgültig, nachdem du bestätigt hast.

Einträge, die auf eine Freigabe warten, bleiben beim Veröffentlichen unverändert, und die Meldung danach sagt das. Die Auswahl gilt für eine Seite der Liste; sie wird aufgehoben, wenn du zu einer anderen Seite wechselst oder einen Filter änderst.

Wenn unter **Sammlungen** der Hinweis **Noch keine Sammlungen** steht, [lege zuerst eine Sammlung an](collections.md#eine-sammlung-anlegen). Um zu ändern, welche Felder die Einträge einer Sammlung haben, wähle über der Liste **Blueprint bearbeiten**.

## Einen Eintrag anlegen

1. Öffne die Sammlung und wähle **Neuer Eintrag**.
2. Gib einen **Titel** ein. Das ist das einzige Feld, das jeder Eintrag braucht.
3. Fülle unter **Inhalt** die Felder der Sammlung aus. Ein Hinweis unter einem Feld erklärt, was hineingehört, und ein rotes Sternchen kennzeichnet die Pflichtfelder. Hat das Formular Tabs, gehören alle Tabs zum selben Eintrag: Fülle sie in beliebiger Reihenfolge aus und speichere einmal.
4. Schalte unter **Einstellungen** **Veröffentlicht** ein, sobald der Eintrag fertig ist. Mehr dazu unter [Einen Eintrag veröffentlichen](#einen-eintrag-veröffentlichen).
5. Wähle **Speichern**.

ferrotta öffnet den gespeicherten Eintrag, damit du daran weiterarbeiten kannst. Um die Seite ohne Speichern zu verlassen, wähle **Abbrechen**.

Fehlt etwas oder ist etwas ungültig, wird nichts gespeichert. Jedes betroffene Feld zeigt eine Meldung in Rot, und ein roter Punkt kennzeichnet jeden Tab, der ein solches Feld enthält. Korrigiere diese Felder und wähle erneut **Speichern**.

### Der Slug

Der Slug ist der Name des Eintrags in URLs, zum Beispiel `about-us`. Lass **Slug** leer, dann bildet ferrotta ihn aus dem Titel: Aus **About us** wird `about-us`, und Buchstaben mit Akzent oder Umlaut verlieren ihre Zeichen, sodass aus **Größer** `grosser` wird.

Um den Slug selbst festzulegen, trage ihn unter **Einstellungen** ein. Ein Slug darf Kleinbuchstaben, Ziffern und Bindestriche enthalten, und jeder Slug kann pro Sammlung nur einmal vergeben werden. Zwei Sammlungen dürfen denselben Slug verwenden.

Wenn du einen Eintrag später umbenennst, bleibt sein Slug unverändert, damit Adressen, die ihn schon verwenden, weiter funktionieren. Ändere den Slug von Hand, wenn er zum neuen Titel passen soll, oder leere das Feld, damit ferrotta einen neuen bildet. Ändert sich der Slug eines veröffentlichten Eintrags, [leitet ferrotta seine alte Adresse](redirects.md#weiterleitungen-die-ferrotta-für-dich-anlegt) auf die neue weiter.

### Formatierten Text schreiben

Zwei Arten von Feldern nehmen formatierten Text auf. Welche ein Feld verwendet, legt der [Blueprint](collections.md#feldtypen) der Sammlung fest.

- Ein Feld vom Typ **Formatierter Text** zeigt den Text so, wie er später aussieht. Markiere Text und nutze die Werkzeugleiste für fett, kursiv, durchgestrichen, Überschriften, Listen, Zitate, Links, Bilder und Tabellen, oder mache eine Änderung rückgängig und wiederhole sie. Um einen Link zu entfernen, wähle die Link-Schaltfläche und leere die Adresse.
- Ein Feld vom Typ **Markdown** enthält einfachen Text in [Markdown](https://commonmark.org/help/)-Schreibweise. Die Werkzeugleiste fügt die Schreibweise für dich ein, und **Vorschau** zeigt das formatierte Ergebnis; wähle **Schreiben**, um weiterzuarbeiten.

#### Bilder in formatiertem Text

1. Setze den Cursor an die Stelle, an der das Bild erscheinen soll.
2. Wähle in der Werkzeugleiste **Bild** und dann **Bild hochladen**, um eine neue Datei hinzuzufügen, oder **Aus Assets wählen**, um ein Bild zu nehmen, das du schon hochgeladen hast.

Das Bild steht in einer eigenen Zeile, so breit wie der Text es zulässt. Um es zu entfernen, wähle es aus und drücke <kbd>Entf</kbd>.

Ein Bild in einem Text ist eines deiner [Assets](assets.md). Deine Website holt Beschreibung, Zuschnitt und Adresse jedes Mal von dort, wenn eine Seite angezeigt wird. Eine Änderung am Asset erreicht also jeden Text, der es zeigt. Ein Bild, dessen Asset gelöscht wurde, verschwindet auf deiner Website aus dem Text. Bilder, die von einer anderen Website hineinkopiert werden, werden weggelassen; lade sie stattdessen hoch.

#### Tabellen in formatiertem Text

1. Setze den Cursor an die Stelle, an der die Tabelle erscheinen soll.
2. Wähle in der Werkzeugleiste **Tabelle** und dann **Tabelle einfügen**. Du erhältst drei Spalten und drei Zeilen, von denen die erste eine Kopfzeile ist.
3. Schreibe in die Zellen. <kbd>Tab</kbd> springt in die nächste Zelle und fügt am Ende der Tabelle eine Zeile hinzu.

Steht der Cursor in einer Zelle, fügt das Menü **Tabelle** eine Zeile darüber oder darunter ein, eine Spalte links oder rechts, löscht die Zeile oder die Spalte, schaltet die Kopfzeile an oder aus und löscht die ganze Tabelle.

### Einen Text von einem KI-Dienst schreiben lassen

Ist ein KI-Dienst eingerichtet, haben Felder vom Typ **Text**, **Textbereich**, **Formatierter Text** und **Markdown** eine Schaltfläche mit Funken, **Text schreiben lassen**: neben dem Feld oder am Ende der Werkzeugleiste des Editors.

1. Wähle die Schaltfläche. Ein Fenster öffnet sich.
2. Beschreibe unter **Worum soll es gehen?** kurz, was du brauchst, etwa „Unsere Bäckerei backt jeden Morgen frisch, mit Mehl aus der Region“. Nenne die Fakten, die im Text stehen sollen, und Länge oder Ton, wenn sie wichtig sind.
3. Wähle **Text schreiben**. Nach einigen Sekunden erscheint darunter der **Entwurf**.
4. Lies den Entwurf. Für einen anderen änderst du bei Bedarf deine Beschreibung und wählst **Neu schreiben**.
5. In einem leeren Feld wählst du **Übernehmen**. In einem Feld, das schon Text enthält, entscheidest du zwischen **Text im Feld ersetzen** und **An den Text im Feld anhängen**.
6. Korrigiere den Text im Feld wie jeden anderen und speichere den Eintrag. Bis dahin wird nichts übernommen.

Der Entwurf ist in der Sprache der [Website](websites.md) geschrieben, an der du gerade arbeitest, und im Format des Feldes: eine Zeile für ein Feld vom Typ **Text**, einfache Absätze für einen **Textbereich**, Überschriften, Listen und Hervorhebungen für **Formatierter Text** und **Markdown**. Neben deiner Beschreibung erfährt der Dienst den Titel des Eintrags und die Beschriftung des Feldes, damit der Text zur Seite passt. Was in den Feldern des Eintrags steht, erfährt er nicht.

Ein KI-Dienst kann sich bei Fakten irren und erfindet, was man ihm nicht sagt. Prüfe deshalb Namen, Zahlen und Preise, bevor du veröffentlichst. Kommt kein Entwurf zustande, nennt eine Meldung im Fenster den Grund: Der Dienst hat den Schlüssel nicht akzeptiert, ist ausgelastet, hat die Anfrage abgelehnt oder nicht rechtzeitig geantwortet.

Die Schaltfläche fehlt, solange kein Dienst eingerichtet ist, und für Personen, deren Rolle nur das Ansehen erlaubt; siehe [Den KI-Dienst einrichten](assets.md#den-ki-dienst-einrichten). Dieselbe Schaltfläche gibt es an den Feldern von [Globals](globals.md).

### Bilder

Ein Feld vom Typ **Bild** enthält ein einzelnes Bild. Wähle **Bild hochladen** und suche eine JPEG-, PNG-, GIF-, BMP-, WebP- oder SVG-Datei mit bis zu 20 MB aus (deine Installation kann [eine andere Grenze](assets.md#die-maximale-upload-größe-ändern) festlegen), oder wähle **Aus Assets wählen**, um ein Bild zu nehmen, das du schon hochgeladen hast. Das Bild erscheint sofort, gehört aber erst zum Eintrag, wenn du speicherst. **Bild ersetzen** tauscht es gegen eine andere Datei aus, und **Bild entfernen** leert das Feld.

Jedes hochgeladene Bild landet außerdem in deinen [Assets](assets.md). Dort kannst du beschreiben, was es zeigt, und es in anderen Einträgen verwenden.

### Galerien und Downloads

Ein Feld vom Typ **Bilder** enthält mehrere Bilder, etwa eine Galerie. Ein Feld vom Typ **Dateien** enthält mehrere Dateien jeder Art, etwa PDFs zum Herunterladen.

1. Wähle **Hochladen** und suche eine oder mehrere Dateien aus, oder wähle **Aus Assets wählen**, um eine Datei zu nehmen, die du schon hochgeladen hast.
2. Verschiebe eine Datei mit den Pfeilen daneben nach oben oder unten. Deine Website zeigt die Dateien in dieser Reihenfolge.
3. Um eine Datei aus der Liste zu nehmen, wähle das **×** daneben. Die Datei bleibt in deinen [Assets](assets.md).

Erlaubt das Feld nur eine bestimmte Zahl von Dateien, sind die Schaltflächen abgeschaltet, sobald diese Zahl erreicht ist. Eine Zeile mit dem Text **Diese Datei wurde gelöscht.** verweist auf eine Datei, die inzwischen aus den Assets entfernt wurde; nimm sie aus der Liste.

### Verknüpfungen zu anderen Einträgen

Ein Feld vom Typ **Einträge** verknüpft diesen Eintrag mit anderen, zum Beispiel mit verwandten Artikeln.

1. Wähle das Suchfeld. Es listet die Einträge der Sammlung auf, auf die das Feld verweist.
2. Tippe einen Teil eines Titels, um die Liste einzugrenzen, und wähle dann einen Eintrag, um ihn zu verknüpfen.
3. Um eine Verknüpfung zu entfernen, wähle das **×** daneben.

Auch Entwürfe lassen sich verknüpfen; sie sind mit **Entwurf** gekennzeichnet. Erlaubt das Feld nur eine bestimmte Zahl von Verknüpfungen, verschwindet das Suchfeld, sobald diese Zahl erreicht ist. Eine Verknüpfung, die als Nummer wie `#12` angezeigt wird, verweist auf einen Eintrag, der inzwischen gelöscht wurde; entferne sie.

### Wiederholbare Gruppen

Ein Feld vom Typ **Wiederholbare Gruppe** enthält Zeilen mit jeweils denselben Feldern, zum Beispiel eine Liste von Downloads.

- Wähle **Zeile hinzufügen**, um am Ende eine Zeile anzufügen, und fülle ihre Felder aus.
- Ziehe eine Zeile am Griff oben links, um die Reihenfolge zu ändern.
- Wähle das Papierkorb-Symbol oben rechts in einer Zeile, um sie zu entfernen.

### Inhaltsblöcke

Ein Feld vom Typ **Inhaltsblöcke** baut eine Seite aus Bausteinen verschiedener Art, etwa Text, einer Galerie oder einem Zitat. Welche Blocktypen es gibt, wird [im Blueprint der Sammlung festgelegt](collections.md#blocktypen).

- Wähle **Block hinzufügen** und dann den Blocktyp. Der Block wird am Ende angefügt; fülle seine Felder aus. Bietet das Feld nur einen Typ an, nennt die Schaltfläche ihn und fügt ihn sofort hinzu.
- Ziehe einen Block am Griff oben links, um die Reihenfolge zu ändern.
- Wähle den Namen eines Blocks, um seine Felder einzuklappen, und noch einmal, um sie wieder zu zeigen. Das hilft, bei einer langen Seite den Überblick zu behalten. Das Einklappen ändert nichts an dem, was gespeichert wird, und ein Block mit einem Fehler bleibt offen.
- Wähle das Papierkorb-Symbol oben rechts in einem Block, um ihn zu entfernen.

Erlaubt das Feld nur eine bestimmte Zahl von Blöcken, verschwindet die Schaltfläche, sobald diese Zahl erreicht ist.

Ein Block, der als **Unbekannter Block** angezeigt wird, gehört zu einem Typ, der aus dem Blueprint entfernt wurde. Deine Website zeigt ihn nicht mehr, und beim Speichern des Eintrags wird er entfernt.

## Einen Eintrag veröffentlichen

Ein Eintrag ist ein **Entwurf**, bis du ihn veröffentlichst. In einer Sammlung, die Versionen führt, hat das Formular statt des hier beschriebenen Schalters **Entwurf speichern** und **Veröffentlichen** und verlangt möglicherweise zuerst eine Freigabe; siehe [Versionen und Freigaben](versions.md). Sonst unter **Einstellungen**:

| Was du möchtest | Was zu tun ist |
| --- | --- |
| Jetzt veröffentlichen | **Veröffentlicht** einschalten und **Veröffentlichungsdatum** leer lassen |
| Später veröffentlichen | **Veröffentlicht** einschalten und als **Veröffentlichungsdatum** ein Datum mit Uhrzeit in der Zukunft eintragen |
| Ein früheres Datum festhalten | **Veröffentlicht** einschalten und als **Veröffentlichungsdatum** ein Datum in der Vergangenheit eintragen. Der Eintrag wird sofort veröffentlicht und behält dieses Datum |
| Zurücknehmen | **Veröffentlicht** ausschalten. Der Eintrag wird wieder zum Entwurf und verliert sein Veröffentlichungsdatum |

Wähle danach **Speichern**. Datum und Uhrzeit gelten in deiner eigenen Zeitzone, so wie dein Browser sie meldet.

### Geplante Einträge

Ein Eintrag mit einem Veröffentlichungsdatum in der Zukunft ist **geplant**: Die Liste und die Seite des Eintrags zeigen **Geplant für** mit dem Datum, und der Eintrag bleibt bis dahin unveröffentlicht. Zu diesem Zeitpunkt veröffentlicht ferrotta ihn von selbst. Du musst dafür nicht angemeldet sein.

- Um den Termin zu verschieben, ändere das **Veröffentlichungsdatum** und speichere.
- Um stattdessen sofort zu veröffentlichen, leere das **Veröffentlichungsdatum** und speichere.
- Um die Planung abzubrechen, schalte **Veröffentlicht** aus und speichere.
- Trägst du bei einem bereits veröffentlichten Eintrag ein Datum in der Zukunft ein, wird er bis zu diesem Datum wieder unveröffentlicht.

> [!IMPORTANT]
> Geplante Einträge veröffentlicht der Queue-Worker von ferrotta, derselbe Hintergrundprozess, der auch [E-Mails versendet](email.md#den-queue-worker-laufen-lassen). Läuft er zum geplanten Zeitpunkt nicht, bleibt der Eintrag geplant und wird veröffentlicht, sobald der Worker wieder startet.

Nur veröffentlichte Einträge erscheinen auf [deiner Website](site.md), und auch nur, wenn ihre Sammlung dort eine Adresse hat. Entwürfe und geplante Einträge bleiben für Besucher verborgen. Sobald ein Eintrag veröffentlicht ist, öffnet **Im Frontend anzeigen** seine Seite in einem neuen Tab. Du findest die Schaltfläche neben dem Eintrag in der Liste und oben rechts im Eintrag selbst. Hat die Sammlung eine [Übersichtsseite](site.md#die-einträge-einer-sammlung-auflisten), öffnet **Übersicht im Frontend anzeigen** über der Liste diese Seite.

### Einen Eintrag vor dem Veröffentlichen ansehen

Ein Entwurf oder ein geplanter Eintrag hat oben rechts **Vorschau** statt **Im Frontend anzeigen**. Die Schaltfläche öffnet die Seite des Eintrags in einem neuen Tab, mit seinem Template gezeichnet, genau so, wie Besucher sie sehen werden. Nur wer im Admin angemeldet ist, kann eine Vorschau öffnen.

Die Vorschau zeigt den Eintrag so, wie er zuletzt gespeichert wurde. Um Änderungen zu sehen, die du noch nicht gespeichert hast, nutze die [Live-Vorschau](#die-seite-beim-bearbeiten-sehen). Die Schaltfläche ist da, wenn die Sammlung des Eintrags eine Adresse auf der Website hat. Wenn deine Website woanders gebaut wird, kann sich die Vorschau stattdessen dort öffnen; siehe [Entwürfe in der Vorschau zeigen](api.md#entwürfe-in-der-vorschau-zeigen).

### Eine Vorschau teilen

Um einen Eintrag jemandem zu zeigen, der kein Konto hat, etwa einer Kundin, die einen Entwurf lesen soll, wähle oben rechts **Vorschau teilen**. Das kopiert einen Link in deine Zwischenablage. Wer ihn öffnet, sieht die Seite des Eintrags so, wie er zuletzt gespeichert wurde, veröffentlicht oder nicht, ohne sich anzumelden.

Der Link funktioniert 7 Tage lang ab dem Moment, in dem du den Eintrag geöffnet hast, und nur für diesen einen Eintrag. Er zeigt immer den zuletzt gespeicherten Stand, du brauchst also nicht nach jeder Änderung einen neuen Link. Ein Link lässt sich nicht zurückziehen, bevor er abläuft; gib ihn also mit Bedacht weiter. Suchmaschinen wird gesagt, dass sie die Seite nicht aufnehmen sollen.

### Die Seite beim Bearbeiten sehen

Wähle oben rechts in einem Eintrag **Live-Vorschau**, um seine Seite neben dem Formular zu zeigen. Sobald du beim Tippen kurz pausierst, wird die Seite mit dem Inhalt des Formulars neu gezeichnet, mit dem Template des Eintrags, genau so, wie Besucher sie sähen. Gespeichert wird dafür nichts: Website und gespeicherter Eintrag bleiben, wie sie sind, bis du speicherst.

Auf einem schmalen Bildschirm erscheint die Seite unter dem Formular statt daneben. Wähle **Live-Vorschau** noch einmal, um sie auszublenden. ferrotta merkt sich deine Wahl in diesem Browser für den nächsten Eintrag, den du öffnest.

Die Live-Vorschau zeichnet nur, was sich speichern ließe. Solange im Formular etwas steht, das sich nicht speichern lässt, etwa ein leerer Titel oder ein Pflichtfeld ohne Wert, behält die Seite ihren früheren Stand, und ein Hinweis darunter sagt das. Speichere, um zu sehen, was fehlt.

In der Live-Vorschau laufen keine Skripte. Teile deiner Seite, die JavaScript brauchen, etwa die Suchvorschläge, bleiben dort also stehen. Öffne **Vorschau** oder **Im Frontend anzeigen**, um sie auszuprobieren.

Die Live-Vorschau gibt es für einen gespeicherten Eintrag, dessen Sammlung eine Adresse auf der Website hat. Ein neuer Eintrag bekommt sie, sobald er zum ersten Mal gespeichert wurde.

### Das Template für die Seite eines Eintrags

In einer Sammlung mit der Adresse `/{slug}` zeigt **Startseite** unter **Einstellungen** den Eintrag unter der obersten Adresse deiner Website. Mehr dazu unter [Die Startseite](site.md#die-startseite).

In einer Sammlung, deren Einträge Seiten auf deiner Website haben, legt **Template** unter **Einstellungen** fest, wie die Seite dieses Eintrags aussieht. Belasse es bei **Template der Sammlung**, solange dieser Eintrag kein eigenes Aussehen braucht. [Deine Website](site.md#ein-template-für-einen-einzelnen-eintrag) erklärt, woher die Templates in der Liste kommen.

## Einen Eintrag bearbeiten

1. Öffne die Sammlung und wähle den Titel des Eintrags.
2. Ändere, was du ändern möchtest.
3. Wähle **Speichern** oder drücke <kbd>Strg</kbd> + <kbd>S</kbd> (<kbd>⌘</kbd> + <kbd>S</kbd> auf dem Mac). Die Meldung **Der Eintrag wurde gespeichert.** bestätigt es.

**Speichern** und **Abbrechen** stehen sowohl oben rechts auf der Seite als auch unter dem Formular, du musst bei einem langen Eintrag also nicht bis zum Ende scrollen.

Änderungen werden nicht automatisch gespeichert, und es gibt keine Warnung, wenn du die Seite mit ungespeicherten Änderungen verlässt. Speichere also, bevor du weitergehst. ferrotta bewahrt keine früheren Versionen eines Eintrags auf; Speichern ersetzt den bisherigen Stand.

Bearbeiten zwei Personen denselben Eintrag gleichzeitig, überschreibt die Person, die zuletzt speichert, die Änderungen der anderen.

## Einen Eintrag löschen

1. Öffne den Eintrag.
2. Wähle unten rechts **Löschen**.
3. Bestätige mit **Eintrag löschen**.

> [!WARNING]
> Ein gelöschter Eintrag ist endgültig weg. Es gibt keinen Papierkorb, aus dem er sich wiederherstellen ließe.

## Was noch nicht möglich ist

- Die Vorschau eines neuen Eintrags, bevor er zum ersten Mal gespeichert wurde. Änderungen an einem veröffentlichten Eintrag aufzubewahren, ohne sie zu veröffentlichen, braucht eingeschaltete [Versionen](versions.md) für die Sammlung.
- Einen geteilten Vorschau-Link zurückziehen, bevor seine 7 Tage um sind, oder wählen, wie lange er funktioniert.
- Die Liste danach filtern, wer einen Eintrag geschrieben hat. ferrotta hält den Autor eines Eintrags nicht fest; auch ein eigenes Feld vom Typ **Benutzer** wird nicht als Filter angeboten.
- Einträge über mehrere Seiten der Liste hinweg auf einmal auswählen.
- Ein geplantes Datum, an dem ein Eintrag wieder unveröffentlicht wird. Frühere Versionen eines Eintrags gibt es nur in Sammlungen mit eingeschalteten [Versionen](versions.md).
- Videos und andere eingebettete Inhalte in formatiertem Text. Bildunterschriften, eine selbst gewählte Größe und Text, der ein Bild umfließt, sind ebenfalls nicht möglich.
- Zellen einer Tabelle verbinden oder die Breite ihrer Spalten festlegen.
- Das Umsortieren verknüpfter Einträge. Entferne sie und verknüpfe sie erneut in der gewünschten Reihenfolge.
- Mehrere Einträge auf einmal auf eine andere [Website](websites.md) bringen. Jeder Eintrag wird dort einzeln angelegt.
