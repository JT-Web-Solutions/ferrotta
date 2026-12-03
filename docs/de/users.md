# Benutzer

Ein Benutzer ist eine Person, die sich im Admin anmelden kann. Diese Seite erklärt, wie du jemandem Zugang gibst.

> [!NOTE]
> Benutzer werden vorerst im Terminal verwaltet. Der Bereich **Benutzer** im Admin ist geplant, und Rollen oder Berechtigungen gibt es noch nicht: Jeder Benutzer kann alles tun, was der Admin bietet.

## Einen Benutzer anlegen

Du brauchst Terminalzugriff auf den Server, auf dem CRUST läuft. Führe im Ordner von CRUST aus:

```sh
cargo run -- user:create
```

Beantworte die drei Fragen:

| Frage | Was du eingibst |
| --- | --- |
| What is the user's name? | Den Namen, der im Admin angezeigt wird, zum Beispiel `Ada Lovelace` |
| What is their email address? | Die Adresse, mit der sich der Benutzer anmeldet |
| Choose a password | Das Passwort des Benutzers. Beim Tippen erscheint nichts auf dem Bildschirm |

Sobald der Befehl ``User `Ada Lovelace` created.`` ausgibt, kann sich die Person sofort [anmelden](signing-in.md). CRUST schickt ihr keine E-Mail. Gib E-Mail-Adresse und Passwort also selbst weiter, über einen Kanal, dem du vertraust, und bitte sie, [das Passwort nach dem Anmelden zu ändern](passwords.md#dein-passwort-ändern).

Ein paar Details, die du kennen solltest:

- Jede E-Mail-Adresse kann nur zu einem Benutzer gehören. Ist die Adresse schon vergeben, meldet der Befehl das und legt nichts an.
- Bei E-Mail-Adressen spielt Groß- und Kleinschreibung keine Rolle. `Ada@Example.com` und `ada@example.com` sind derselbe Benutzer.
- CRUST speichert Passwörter nur als Hash. Niemand, auch du nicht, kann ein Passwort später nachschlagen.

## Was noch nicht geht

- **Den Namen oder die E-Mail-Adresse eines Benutzers ändern.** Lege stattdessen einen neuen Benutzer mit einer anderen E-Mail-Adresse an. Passwörter lassen sich ändern: siehe [Passwörter](passwords.md).
- **Einen Benutzer entfernen.** Wer keinen Zugang mehr haben soll, behält ihn, bis das Entfernen von Benutzern möglich ist.
- **Einschränken, was ein Benutzer tun darf.** Alle Benutzer haben denselben, vollen Zugriff.
