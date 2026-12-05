# Aktivität

Das Aktivitätsprotokoll zeigt, wer im Admin was geändert hat: wer einen Eintrag angelegt, geändert, veröffentlicht oder gelöscht hat, wer eine Rolle oder eine Einstellung geändert hat und wer sich angemeldet hat. Damit findest du heraus, wann sich etwas geändert hat und wen du dazu fragen kannst.

Öffne **Aktivität** in der Seitenleiste, um das Protokoll zu lesen, das Neueste zuerst. Du brauchst das Recht **Benutzer und Rollen**; siehe [Benutzer](users.md#was-eine-rolle-erlauben-kann).

## Was das Protokoll zeigt

Jede Zeile hat vier Teile:

| Spalte | Was sie dir sagt |
| --- | --- |
| **Wann** | Datum und Uhrzeit. |
| **Wer** | Der Name des Benutzers zu diesem Zeitpunkt. Er bleibt im Protokoll, auch wenn der Benutzer umbenannt oder gelöscht wird. |
| **Was** | Woran gearbeitet wurde und was damit geschah, zum Beispiel „Eintrag veröffentlicht“. |
| **Name** | Der Titel oder Name dessen, woran gearbeitet wurde. Bei einem Eintrag folgen die Handles seiner Sammlung und seiner [Website](websites.md), bei einem Begriff das Handle seiner Taxonomie. |

War jemand [als anderer Benutzer angemeldet](users.md#als-anderer-benutzer-anmelden), nennt die Zeile diesen Benutzer und darunter mit „angemeldet durch“ den Namen dessen, der es wirklich war.

Tippe in das Suchfeld über der Liste, um nur die Zeilen zu sehen, deren Benutzer oder Name deinen Text enthält.

## Was aufgezeichnet wird

- Einträge: angelegt, geändert, veröffentlicht, zurückgezogen und gelöscht. Einen Entwurf zu speichern zählt als Änderung.
- Begriffe, Dateien, Benutzer und Weiterleitungen: angelegt, geändert und gelöscht.
- Sammlungen, Taxonomien, Menüs, Global-Sets, Formulare, Freigabe-Workflows und Rollen: angelegt, geändert und gelöscht. Das Protokoll nennt sie bei ihrem Handle.
- Einstellungen, auch die Websites: geändert. Das Protokoll nennt die Datei im Ordner `content`, in der sie stehen.
- Jede Anmeldung eines Benutzers.

Das Protokoll sagt, dass sich etwas geändert hat, nicht, wie es vorher war. Um einen früheren Stand eines Eintrags zu sehen oder zurückzuholen, nutze seine [Versionen](versions.md).

Was ohne einen Benutzer im Admin geschieht, wird nicht aufgezeichnet: ein Eintrag, der nach Zeitplan veröffentlicht wird, ein Befehl im Terminal, eine von Hand bearbeitete Datei im Ordner `content` oder ein Besucher, der einer Weiterleitung folgt oder ein Formular absendet.

## Wie lange das Protokoll aufbewahrt wird

ferrotta löscht Zeilen, die älter als 365 Tage sind. Das erledigt der [Scheduler](deployment.md#der-scheduler) einmal am Tag, das Protokoll schrumpft also nur auf einem Server, auf dem der Scheduler läuft.

Um ältere Zeilen selbst zu löschen oder kürzer aufzubewahren, führe das in einem Terminal auf dem Server aus:

```bash
cargo run -- activity:prune --days 90
```

## Was noch nicht geht

- Das Protokoll nach Benutzer, Art oder Datum filtern. Es gibt nur die Suche.
- Sehen, was in einer Zeile genau geändert wurde, oder es aus dem Protokoll heraus rückgängig machen.
- Das Protokoll exportieren.
- Fehlgeschlagene Anmeldeversuche sehen oder wer sich abgemeldet hat.
- Im Admin ändern, wie lange das Protokoll aufbewahrt wird.
