# Benutzer

Ein Benutzer ist eine Person, die sich im Admin anmelden kann. Diese Seite erklärt, wie du jemandem Zugang gibst, was jede Rolle darf und wie du einen Benutzer änderst oder entfernst.

Nur Administratoren sehen **Benutzer** in der Seitenleiste.

## Rollen

Jeder Benutzer hat eine von zwei Rollen:

| Rolle | Was der Benutzer darf |
| --- | --- |
| **Administrator** | Alles, was der Admin bietet |
| **Redakteur** | An Inhalten arbeiten: [Einträge](entries.md) anlegen, bearbeiten, veröffentlichen und löschen, [Menüs](navigation.md) anordnen, [Globals](globals.md) ausfüllen und [Assets](assets.md) mit ihren Ordnern verwalten |

Was die Website formt, bleibt Administratoren vorbehalten. Ein Redakteur kann nicht:

- Sammlungen und ihre Felder anlegen, ändern oder löschen,
- Global-Sets anlegen oder löschen oder ihre Felder ändern,
- Menüs anlegen oder löschen,
- Asset-Container anlegen, ändern oder löschen,
- **Einstellungen** oder **Benutzer** öffnen.

Der Admin blendet diese Schaltflächen und Einträge der Seitenleiste für Redakteure aus. Öffnet ein Redakteur eine dieser Adressen direkt, bekommt er die Seite „Verboten“ (403).

## Einen Benutzer einladen

1. Wähle **Benutzer** in der Seitenleiste und dann **Benutzer einladen**.
2. Gib **Name** und **E-Mail-Adresse** der Person ein und wähle ihre **Rolle**.
3. Wähle **Einladung senden**.

CRUST legt den Benutzer an und schickt ihm per E-Mail einen Link, über den er sein Passwort wählt. Niemand sonst erfährt dieses Passwort, auch du nicht. Danach [meldet sich die Person](signing-in.md) mit ihrer E-Mail-Adresse an.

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

Eine geänderte Rolle gilt ab dem nächsten Klick des Benutzers. Deine eigene Rolle kannst du nicht ändern, damit eine Website nie versehentlich ihren letzten Administrator verliert. Bitte einen anderen Administrator darum oder mache zuerst jemand anderen zum Administrator.

Ein neues Passwort bekommt ein Benutzer, indem er selbst **Passwort vergessen?** verwendet oder du im Terminal eines setzt; siehe [Passwörter](passwords.md).

## Einen Benutzer löschen

1. Wähle **Benutzer** und dann den Namen des Benutzers.
2. Wähle **Benutzer löschen** und bestätige.

Der Benutzer wird abgemeldet und kann sich nicht mehr anmelden. Einträge, Assets und alles andere, woran er gearbeitet hat, bleiben erhalten. Dich selbst kannst du nicht löschen.

## Einen Benutzer im Terminal anlegen

Den ersten Benutzer einer Website legst du im Terminal an, weil sich noch niemand anmelden kann. Derselbe Befehl hilft, wenn keine E-Mails eingerichtet sind. Du brauchst Terminalzugriff auf den Server, auf dem CRUST läuft. Führe im Ordner von CRUST aus:

```sh
cargo run -- user:create
```

Beantworte die drei Fragen:

| Frage | Was du eingibst |
| --- | --- |
| What is the user's name? | Den Namen, der im Admin angezeigt wird, zum Beispiel `Ada Lovelace` |
| What is their email address? | Die Adresse, mit der sich der Benutzer anmeldet |
| Choose a password | Das Passwort des Benutzers. Beim Tippen erscheint nichts auf dem Bildschirm |

Sobald der Befehl ``User `Ada Lovelace` created.`` ausgibt, kann sich die Person sofort [anmelden](signing-in.md). Ein so angelegter Benutzer ist **Administrator**; ändere die Rolle unter **Benutzer**, wenn er Redakteur sein soll. CRUST schickt ihm keine E-Mail. Gib E-Mail-Adresse und Passwort also selbst weiter, über einen Kanal, dem du vertraust, und bitte die Person, [das Passwort nach dem Anmelden zu ändern](passwords.md#dein-passwort-ändern).

Ist die Adresse schon vergeben, meldet der Befehl das und legt nichts an. CRUST speichert Passwörter nur als Hash, niemand kann ein Passwort später nachschlagen.

## Was noch nicht geht

- **Eigene Rollen oder Rechte je Sammlung.** Es gibt die beiden Rollen oben.
- **Als Redakteur den eigenen Namen oder die eigene E-Mail-Adresse ändern.** Ein Administrator ändert sie unter **Benutzer**.
- **Eine Einladung erneut senden.** Die Person fordert auf der Anmeldeseite mit **Passwort vergessen?** einen neuen Link an.
- **Sehen, wer einen Eintrag geändert hat oder wann sich ein Benutzer zuletzt angemeldet hat.**
