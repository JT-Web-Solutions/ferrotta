# Versionen und Freigaben

Eine Sammlung kann Versionen ihrer Einträge führen. Änderungen werden dann als Entwurf gespeichert und gehen erst live, wenn jemand sie veröffentlicht, und jeder Schritt bleibt im Verlauf des Eintrags erhalten. Zusätzlich kann ein Workflow Freigaben verlangen: Einträge der Sammlung werden erst veröffentlicht, nachdem die von dir benannten Personen sie freigegeben haben.

Beides wird pro Sammlung eingeschaltet und ist bei einer neuen Sammlung aus. Zum Einschalten und zum Einrichten von Workflows brauchst du die Berechtigung **Sammlungen verwalten**; siehe [Rollen](users.md#rollen).

## Versionen für eine Sammlung einschalten

1. Wähle in der Seitenleiste **Sammlungen** und dann **Blueprint bearbeiten** neben der Sammlung.
2. Schalte **Versionen und Entwürfe führen** ein.
3. Wähle **Speichern**.

Von da an hat das Eintragsformular dieser Sammlung statt des Schalters **Veröffentlicht** zwei Schaltflächen: **Entwurf speichern** und **Veröffentlichen**.

Um Versionen wieder auszuschalten, schalte den Schalter aus und speichere. Das geht nicht, solange Einträge der Sammlung unveröffentlichte Änderungen haben oder auf Freigabe warten: Veröffentliche oder verwirf diese zuerst. Der bisherige Verlauf bleibt gespeichert und erscheint wieder, wenn du Versionen erneut einschaltest.

## Mit Entwürfen arbeiten

| Was du möchtest | Was zu tun ist |
| --- | --- |
| Deine Arbeit sichern, ohne sie zu zeigen | Wähle **Entwurf speichern**. Auf deiner Website ändert sich nichts |
| Jetzt auf die Website bringen | Wähle **Veröffentlichen** und lass **Veröffentlichungsdatum** leer |
| Später auf die Website bringen | Trage als **Veröffentlichungsdatum** ein Datum in der Zukunft ein und wähle **Veröffentlichen** |
| Einen veröffentlichten Eintrag ändern | Bearbeite ihn und wähle **Entwurf speichern**. Deine Website zeigt weiter die veröffentlichte Version, bis du **Veröffentlichen** wählst |
| Änderungen ansehen, die nicht live sind | Wähle **Vorschau** über dem Formular |
| Unveröffentlichte Änderungen verwerfen | Wähle in der Karte **Versionen** **Änderungen verwerfen** |
| Einen Eintrag von der Website nehmen | Wähle in der Karte **Versionen** **Veröffentlichung zurücknehmen**. Der Eintrag bleibt mit allen Inhalten als Entwurf erhalten |

Ein veröffentlichter Eintrag mit Änderungen, die nicht live sind, zeigt neben seinem Status **Unveröffentlichte Änderungen**, im Formular und in der Liste der Einträge.

Wird ein geplanter Eintrag als Entwurf gespeichert, ist die Planung aufgehoben. Trage das Datum beim Veröffentlichen erneut ein.

## Der Verlauf eines Eintrags

Die Karte **Versionen** neben dem Formular listet auf, was mit dem Eintrag passiert ist, das Neueste zuerst: wer ihn wann gespeichert, veröffentlicht, freigegeben oder abgelehnt hat. ferrotta behält die letzten 50 Schritte jedes Eintrags.

Um zu einer früheren Version zurückzugehen, wähle den Pfeil daneben und bestätige mit **Diese Version wiederherstellen**. Die Felder des Eintrags erhalten die Werte dieser Version als Entwurf; live geht erst etwas, wenn du veröffentlichst. Der Slug bleibt, wie er jetzt ist.

### Zwei Versionen vergleichen

Wähle das Vergleichen-Symbol neben einer Version. Es öffnet sich ein Bereich mit dieser Version rechts und der davor links, sodass du siehst, was der Schritt geändert hat. Wähle über jeder Seite eine andere Version, um zwei beliebige zu vergleichen.

Aufgeführt werden nur die Felder, die sich unterscheiden. Entfernte Wörter sind links rot markiert und durchgestrichen, hinzugefügte rechts grün markiert. Formatierter Text wird nach dem verglichen, was er sagt, ohne seine Formatierung. Felder, die mehr als Text enthalten, etwa eine Galerie oder Inhaltsblöcke, werden als die Werte gezeigt, die ferrotta für sie speichert.

## Einen Freigabe-Workflow einrichten

Ein Workflow ist der Weg, den ein Eintrag vom Autor bis auf deine Website nimmt. Er hat einen oder mehrere Schritte, und jeder Schritt braucht eine Freigabe.

1. Wähle in der Seitenleiste **Freigaben** und dann **Workflow anlegen**.
2. Gib dem Workflow einen Namen.
3. Benenne unter **Der Weg zur Veröffentlichung** den ersten Schritt, etwa „Redaktion“, und lege fest, wer ihn freigibt: Wähle Rollen unter **Rollen, die freigeben**, einzelne Personen unter **Benutzer, die freigeben**, oder beides. Eine Freigabe von einer dieser Personen genügt.
4. Wähle **Schritt hinzufügen** für jede weitere Freigabe, etwa eine rechtliche Prüfung nach der redaktionellen. Die Pfeile an einem Schritt verschieben ihn nach oben oder unten.
5. Wähle unter **Ohne Freigabe veröffentlichen** die Rollen, die direkt veröffentlichen, falls es welche gibt. Sie dürfen außerdem jede Freigabe erteilen.
6. Wähle **Workflow anlegen**.

Wähle den Workflow danach für eine Sammlung: Öffne die Sammlung mit **Blueprint bearbeiten**, wähle den Workflow unter **Freigabe-Workflow** und speichere. Eine Sammlung mit Workflow führt immer Versionen. Ein Workflow kann mehreren Sammlungen dienen.

Gut zu wissen:

- Administratoren veröffentlichen immer direkt und dürfen jede Freigabe erteilen.
- Wer einen Schritt freigibt, muss außerdem die Einträge der Sammlung bearbeiten dürfen; siehe [Rollen](users.md#rollen).
- Wer den ersten Schritt selbst freigeben darf, wartet nicht darauf: Der eigene Eintrag geht direkt zum nächsten Schritt oder wird veröffentlicht, wenn es keinen gibt.
- Änderungen an einem Workflow gelten auch für Einträge, die schon warten. Wird ein Workflow gelöscht, wird er aus seinen Sammlungen entfernt, und wartende Einträge werden zu Entwürfen.

## Einen Eintrag zur Freigabe einreichen

In einer Sammlung mit Workflow sehen Personen, die nicht direkt veröffentlichen dürfen, **Zur Freigabe einreichen** statt **Veröffentlichen**. Nach dem Einreichen:

- Der Eintrag zeigt **Wartet auf Freigabe**, und die Karte **Freigabe** zeigt die Schritte und an welchem er wartet.
- Die Personen, die diesen Schritt freigeben dürfen, erhalten eine E-Mail und finden den Eintrag auf ihrem Dashboard unter **Wartet auf deine Freigabe**.
- Der Eintrag kann nicht geändert werden, solange er wartet. Wähle **Zurückziehen** in der Karte **Freigabe**, um die Einreichung zurückzunehmen und weiterzuarbeiten.

Ein Veröffentlichungsdatum, das du vor dem Einreichen eingetragen hast, bleibt erhalten: Nach der Freigabe geht der Eintrag an diesem Datum live.

## Einen Eintrag freigeben oder ablehnen

Öffne den Eintrag über dein Dashboard oder aus der E-Mail. Du kannst ihn lesen, die **Vorschau** ansehen und ihn selbst korrigieren; das Speichern ändert nicht, wer freigeben muss.

- **Freigeben** gibt den Eintrag an den nächsten Schritt weiter. Nach dem letzten Schritt wird er veröffentlicht, und wer ihn eingereicht hat, erhält eine E-Mail. Du kannst einen Kommentar für den Verlauf hinzufügen.
- **Ablehnen** gibt den Eintrag zurück. Schreibe, was geändert werden muss: Der Autor erhält deine Notiz per E-Mail und sieht sie neben dem Formular. Der Eintrag ist wieder ein Entwurf und wird nach den Änderungen neu eingereicht.

## Workflows als Dateien

Jeder Workflow ist als YAML-Datei im Ordner `content/workflows` gespeichert, benannt nach seinem Handle:

```yaml
title:
  en: Editorial review
  de: Redaktionelle Prüfung
steps:
  - title: Editorial
    roles:
      - editor
  - title: Legal
    users:
      - 4
bypass:
  - chief_editor
```

`roles` und `bypass` enthalten die Handles von Rollen, `users` die Nummern von Benutzern. Die Datei einer Sammlung nennt ihren Workflow mit `workflow: handle` und führt Versionen mit `revisions: true`.

## Was noch nicht möglich ist

- Eine Version mit dem vergleichen, was du getippt, aber nicht gespeichert hast. Speichere zuerst; die neueste Version ist der zuletzt gespeicherte Stand.
- In lesbarer Form zeigen, was sich an einem Bild, einer Galerie oder Inhaltsblöcken geändert hat. Sie werden als gespeicherte Werte verglichen.
- Freigaben für anderes als Einträge, etwa Globals, Menüs oder Begriffe.
- Schritte, die Freigaben mehrerer Personen brauchen, oder ein anderer Workflow pro Website.
- Erinnerungen an Freigaben, die schon lange warten.
- Versionen von Einträgen aus der Zeit, in der Versionen für die Sammlung ausgeschaltet waren.
