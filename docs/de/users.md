# Benutzer

Ein Benutzer ist eine Person, die sich im Admin anmelden kann. Diese Seite erklärt, wie du jemandem Zugang gibst, wie Rollen bestimmen, was jeder Benutzer darf, und wie du einen Benutzer änderst oder entfernst.

**Benutzer** steht in der Seitenleiste für Administratoren und für Rollen mit dem Recht **Benutzer und Rollen**.

## Rollen

Jeder Benutzer hat eine Rolle, und die Rolle bestimmt, was er darf. Eine neue Website bringt zwei mit:

| Rolle | Was der Benutzer darf |
| --- | --- |
| **Administrator** | Alles, was der Admin bietet. Diese Rolle ist eingebaut: Sie lässt sich weder ändern noch löschen |
| **Redakteur** | An Inhalten arbeiten: [Einträge](entries.md) anlegen, bearbeiten, veröffentlichen und löschen, [Menüs](navigation.md) anordnen, [Globals](globals.md) ausfüllen, [Assets](assets.md) mit ihren Ordnern verwalten und lesen, was Besucher über [Formulare](forms.md) gesendet haben |

Du kannst ändern, was der Redakteur darf, und eigene Rollen hinzufügen, etwa einen Autor, der nur an den News arbeitet.

Der Admin blendet die Schaltflächen und Einträge der Seitenleiste aus, die eine Rolle nicht erlaubt. Öffnet ein Benutzer eine dieser Adressen direkt, bekommt er die Seite **Du hast keinen Zugriff auf diese Seite** (Fehler 403).

### Was eine Rolle erlauben kann

| Gruppe | Recht | Was es erlaubt |
| --- | --- | --- |
| Einträge | **Einträge aller Sammlungen** | Einträge anlegen, bearbeiten, veröffentlichen und löschen, auch in Sammlungen, die später dazukommen |
| Einträge | **Einträge von „…“** | Dasselbe für eine Sammlung. Es gibt ein Kästchen je Sammlung |
| Weitere Inhalte | **Menüs bearbeiten** | Die Punkte eines Menüs hinzufügen, ändern und anordnen |
| Weitere Inhalte | **Globals ausfüllen** | Die Werte der Global-Sets ändern |
| Weitere Inhalte | **Begriffe bearbeiten** | Begriffe von [Taxonomien](taxonomies.md) hinzufügen, umbenennen und löschen |
| Weitere Inhalte | **Assets verwalten** | Dateien und Ordner durchsehen, bearbeiten, verschieben und löschen |
| Weitere Inhalte | **Einsendungen lesen** | Lesen, exportieren und löschen, was Besucher über [Formulare](forms.md) gesendet haben |
| Weitere Inhalte | **Weiterleitungen verwalten** | [Weiterleitungen](redirects.md) anlegen, ändern und löschen |
| Nur ansehen | **Einträge aller Sammlungen ansehen** | Einträge, ihre Versionen und ihre Vorschau öffnen, auch in Sammlungen, die später dazukommen |
| Nur ansehen | **Einträge von „…“ ansehen** | Dasselbe für eine Sammlung. Es gibt ein Kästchen je Sammlung |
| Nur ansehen | **Menüs ansehen** | Die Menüs und ihre Punkte öffnen |
| Nur ansehen | **Globals ansehen** | Die Global-Sets und ihre Werte öffnen |
| Nur ansehen | **Begriffe ansehen** | Die Taxonomien und ihre Begriffe öffnen |
| Nur ansehen | **Assets ansehen** | Dateien und Ordner durchsehen und die Angaben einer Datei öffnen |
| Nur ansehen | **Einsendungen nur lesen** | Lesen und exportieren, was Besucher über Formulare gesendet haben, ohne etwas zu löschen |
| Nur ansehen | **Weiterleitungen ansehen** | Die Weiterleitungen und die nicht gefundenen Adressen öffnen |
| Struktur | **Sammlungen verwalten** | Sammlungen anlegen und löschen, ihre Felder und Einstellungen ändern und [Freigabe-Workflows](versions.md) festlegen |
| Struktur | **Menüs anlegen und löschen** | Ganze Menüs hinzufügen und entfernen |
| Struktur | **Global-Sets verwalten** | Sets anlegen und löschen und ihre Felder ändern |
| Struktur | **Taxonomien verwalten** | Taxonomien anlegen, löschen und ihre Einstellungen ändern |
| Struktur | **Asset-Container verwalten** | Die Orte anlegen, ändern und löschen, an denen Dateien gespeichert werden |
| Struktur | **Formulare verwalten** | Formulare anlegen und löschen und ihre Fragen und Einstellungen ändern |
| System | **Einstellungen** | Der Seiten-Cache, E-Mail, Systeminformationen und die Lizenz |
| System | **Benutzer und Rollen** | Alles auf dieser Seite, außer sich als anderer Benutzer anzumelden, und das [Aktivitätsprotokoll](activity.md) lesen |
| System | **Als anderer Benutzer anmelden** | [Den Admin so sehen, wie ein Benutzer ihn sieht](#als-anderer-benutzer-anmelden). Braucht zusätzlich **Benutzer und Rollen**, weil dort die Schaltfläche ist |

Ein paar Details, die du kennen solltest:

- Jeder Benutzer kann das Dashboard und diese Dokumentation öffnen und sein eigenes Passwort ändern.
- Jeder Benutzer, der an Einträgen arbeitet, kann aus einem Eintrag Dateien hochladen und vorhandene auswählen, auch ohne **Assets verwalten**. Eine Rolle, die nur Rechte unter **Nur ansehen** hat, kann nichts hochladen.
- Eine Rolle sieht nur die Sammlungen, an deren Einträgen sie arbeiten oder die sie ansehen darf. Mit **Sammlungen verwalten** sieht sie alle.
- Ein Recht, an etwas zu arbeiten, schließt das Ansehen ein. **Assets verwalten** braucht kein **Assets ansehen** daneben.
- Die Rechte unter **Struktur** schließen die unter **Weitere Inhalte** nicht ein. Eine Rolle, die Menüs anlegen und ihre Punkte anordnen soll, braucht beide.

> [!WARNING]
> Wer **Benutzer und Rollen** hat, kann sich selbst jedes andere Recht geben. Gib es nur Personen, die du auch zum Administrator machen würdest.

### Einen Gast einrichten, der nur ansieht

Damit jemand Inhalte sehen kann, ohne sie zu ändern, lege eine Rolle an, die nur Rechte aus der Gruppe **Nur ansehen** hat, und gib sie dem Benutzer.

So ein Benutzer öffnet dieselben Seiten wie ein Redakteur. Auf der Seite eines einzelnen Eintrags, einer Datei oder eines Menüs sagt ein Hinweis oben **Du kannst das ansehen, aber nicht ändern**, die Felder sind gesperrt, und die Schaltflächen zum Anlegen, Speichern, Veröffentlichen oder Löschen fehlen oder sind gesperrt. Was so ein Benutzer trotzdem zu ändern versucht, wird mit der Seite **Du hast keinen Zugriff auf diese Seite** abgelehnt.

Wer Einträge ansehen darf, kann auch die Seite hinter **Ansehen** und die Vorschau eines Eintrags öffnen und sieht damit Entwürfe, die noch nicht öffentlich sind.

### Eine Rolle auf Websites beschränken

Mit mehr als einer [Website](websites.md) hat das Formular einer Rolle die Gruppe **Websites**. **Alle Websites** ist zunächst angehakt: Die Rolle arbeitet an jeder Website, auch an später hinzugefügten.

Entferne das Häkchen bei **Alle Websites** und hake die Websites an, an denen die Rolle arbeiten soll. Benutzer mit dieser Rolle:

- sehen im Menü oben im Admin nur diese Websites und nichts von den anderen;
- können nur Einträge dieser Websites öffnen, anlegen, bearbeiten und löschen;
- ändern nur die Global-Werte und Menüs dieser Websites.

Eine Rolle, die auf andere Websites als die Standard-Website beschränkt ist, sieht die Einträge der Standard-Website weiterhin dort, wo sie zum Anlegen für ihre Website angeboten werden, und die Werte, die ihre Einträge übernehmen. Ändern kann sie sie nicht.

Die Beschränkung gilt für Inhalte. **Sammlungen verwalten**, **Einstellungen** und die anderen Rechte unter **Struktur** und **System** gelten für die ganze Installation, welche Websites eine Rolle auch hat.

### Eine Rolle anlegen

1. Wähle **Benutzer** in der Seitenleiste, dann **Rollen** und dann **Rolle anlegen**.
2. Gib den **Namen** auf Englisch und, wenn du magst, auf Deutsch ein. Der Admin zeigt den Namen, der zur Sprache des Benutzers passt.
3. Prüfe das **Handle**. ferrotta schlägt eines aus dem englischen Namen vor. Es darf Kleinbuchstaben, Ziffern und Unterstriche enthalten und lässt sich später nicht ändern.
4. Hake an, was die Rolle darf.
5. Wähle **Rolle anlegen**.

Die Rolle steht jetzt für Benutzer zur Auswahl.

### Eine Rolle ändern

1. Wähle **Benutzer**, dann **Rollen** und dann die Rolle.
2. Ändere die Namen oder die Rechte und wähle **Speichern**.

Änderungen gelten für jeden Benutzer mit dieser Rolle ab seinem nächsten Klick. Die Rolle **Administrator** lässt sich nicht öffnen: Sie erlaubt immer alles.

### Eine Rolle löschen

1. Wähle **Benutzer**, dann **Rollen** und dann die Rolle.
2. Wähle **Rolle löschen** und bestätige.

Eine Rolle, die noch Benutzer haben, lässt sich nicht löschen. Gib ihnen zuerst eine andere Rolle.

### Wo Rollen gespeichert werden

Jede Rolle ist eine Datei in `content/roles`, benannt nach ihrem Handle, zum Beispiel `content/roles/editor.yaml`. Wie Sammlungen und Menüs gehören Rollen zum Inhalt der Website und lassen sich so in der Versionsverwaltung führen. Die Administrator-Rolle hat keine Datei.

Wird die Datei einer Rolle von Hand entfernt, während Benutzer die Rolle noch haben, können sich diese Benutzer weiter anmelden, aber nur das Dashboard öffnen, bis du ihnen eine andere Rolle gibst.

## Einen Benutzer einladen

1. Wähle **Benutzer** in der Seitenleiste und dann **Benutzer einladen**.
2. Gib **Name** und **E-Mail-Adresse** der Person ein und wähle ihre **Rolle**.
3. Wähle **Einladung senden**.

ferrotta legt den Benutzer an und schickt ihm per E-Mail einen Link, über den er sein Passwort wählt. Niemand sonst erfährt dieses Passwort, auch du nicht. Danach [meldet sich die Person](signing-in.md) mit ihrer E-Mail-Adresse an.

Der Link gilt 60 Minuten. Ist er abgelaufen, wählt die Person auf der Anmeldeseite **Passwort vergessen?** und bekommt einen neuen; siehe [Passwörter](passwords.md#ein-vergessenes-passwort-zurücksetzen).

> [!IMPORTANT]
> Einladungen brauchen funktionierende E-Mails. Prüfe das unter **Einstellungen** und dann **E-Mail** mit einer Test-E-Mail; siehe [E-Mail](email.md). Ohne E-Mail legst du Benutzer stattdessen im Terminal an, wie unten beschrieben.

Ein paar Details, die du kennen solltest:

- Jede E-Mail-Adresse kann nur zu einem Benutzer gehören.
- Bei E-Mail-Adressen spielt Groß- und Kleinschreibung keine Rolle. `Ada@Example.com` und `ada@example.com` sind derselbe Benutzer.
- Die Einladung ist in der Sprache geschrieben, in der du den Admin verwendest.

## Einen Benutzer ändern

1. Wähle **Benutzer** und dann den Namen des Benutzers oder **Bearbeiten**.
2. Ändere **Name**, **E-Mail-Adresse** oder **Rolle**.
3. Wähle **Speichern**.

Eine geänderte Rolle gilt ab dem nächsten Klick des Benutzers. Deine eigene Rolle kannst du nicht ändern, damit eine Website nie versehentlich ihren letzten Administrator verliert. Bitte einen anderen Administrator darum.

Ein neues Passwort bekommt ein Benutzer, indem er selbst **Passwort vergessen?** verwendet oder du im Terminal eines setzt; siehe [Passwörter](passwords.md).

Die Seite eines Benutzers zeigt auch, ob er die [Zwei-Faktor-Anmeldung](two-factor.md) nutzt, und lässt dich sie [ausschalten](two-factor.md#wenn-jemand-ausgesperrt-ist), wenn er ausgesperrt ist.

## Einen Benutzer löschen

1. Wähle **Benutzer** und dann den Namen des Benutzers.
2. Wähle **Benutzer löschen** und bestätige.

Der Benutzer wird abgemeldet und kann sich nicht mehr anmelden. Einträge, Assets und alles andere, woran er gearbeitet hat, bleiben erhalten. Dich selbst kannst du nicht löschen.

## Als anderer Benutzer anmelden

Um zu sehen, was ein Benutzer sieht, oder einem Problem nachzugehen, das er beschreibt, meldest du dich als dieser Benutzer an. Du brauchst sein Passwort nicht, und er merkt davon nichts.

1. Wähle **Benutzer**.
2. Wähle **Anmelden als** in der Zeile des Benutzers, oder öffne den Benutzer und wähle **Als dieser Benutzer anmelden**.

Du arbeitest jetzt als dieser Benutzer im Admin, mit seiner Rolle. Eine gelbe Leiste bleibt oben auf jeder Seite stehen und nennt den Benutzer. Um zurückzukehren, wähle in dieser Leiste **Zurück zu …** mit deinem eigenen Namen. Abmelden beendet es ebenfalls.

Alles, was du als jemand anderes tust, geschieht als dieser Benutzer. Achte darauf, was du speicherst.

Wer das darf:

- Administratoren, bei jedem Benutzer außer sich selbst. In einer neuen Website kann es sonst niemand.
- Andere Rollen, sobald du ihnen **Als anderer Benutzer anmelden** zusammen mit **Benutzer und Rollen** gibst. Sie erreichen nur Benutzer, deren Rolle nichts erlaubt, was ihre eigene nicht erlaubt. Das schließt Administratoren aus und heißt: Das Recht gibt niemandem mehr, als er schon hat.

Solange du als jemand anderes angemeldet bist, kannst du nicht zu einem dritten Benutzer wechseln. Kehre zuerst zurück.

## Einen Benutzer im Terminal anlegen

Den ersten Benutzer einer Website legst du im Terminal an, weil sich noch niemand anmelden kann. Derselbe Befehl hilft, wenn keine E-Mails eingerichtet sind. Du brauchst Terminalzugriff auf den Server, auf dem ferrotta läuft. Führe im Ordner von ferrotta aus:

```sh
cargo run -- user:create
```

Beantworte die drei Fragen:

| Frage | Was du eingibst |
| --- | --- |
| What is the user's name? | Den Namen, der im Admin angezeigt wird, zum Beispiel `Ada Lovelace` |
| What is their email address? | Die Adresse, mit der sich der Benutzer anmeldet |
| Choose a password | Das Passwort des Benutzers. Beim Tippen erscheint nichts auf dem Bildschirm |

Sobald der Befehl ``User `Ada Lovelace` created.`` ausgibt, kann sich die Person sofort [anmelden](signing-in.md). Ein so angelegter Benutzer ist **Administrator**; ändere die Rolle unter **Benutzer**, wenn er eine andere haben soll. ferrotta schickt ihm keine E-Mail. Gib E-Mail-Adresse und Passwort also selbst weiter, über einen Kanal, dem du vertraust, und bitte die Person, [das Passwort nach dem Anmelden zu ändern](passwords.md#dein-passwort-ändern).

Ist die Adresse schon vergeben, meldet der Befehl das und legt nichts an. ferrotta speichert Passwörter nur als Hash, niemand kann ein Passwort später nachschlagen.

## Was noch nicht geht

- **Rechte je Eintrag, je Global-Set, je Menü oder je Asset-Container.** Einträge lassen sich je Sammlung erlauben, die anderen Rechte gelten für ihren ganzen Bereich.
- **Einer Rolle erlauben, Einträge zu bearbeiten, aber nicht zu veröffentlichen oder zu löschen.**
- **Einer Rolle erlauben, die Struktur, die Einstellungen oder die Benutzer zu sehen, ohne sie zu ändern.** Die Rechte unter **Struktur** und **System** haben kein Gegenstück unter **Nur ansehen**.
- **Einem Benutzer mehr als eine Rolle geben.**
- **Den eigenen Namen oder die eigene E-Mail-Adresse ändern** ohne das Recht **Benutzer und Rollen**. Wer es hat, ändert sie unter **Benutzer**.
- **Eine Einladung erneut senden.** Die Person fordert auf der Anmeldeseite mit **Passwort vergessen?** einen neuen Link an.
- **Sehen, wer einen Eintrag geändert hat, wann sich ein Benutzer zuletzt angemeldet hat oder wer sich als wer angemeldet hat.**
