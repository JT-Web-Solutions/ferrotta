# An- und abmelden

Der Admin steht nur Personen mit einem Benutzerkonto offen. Auf dieser Seite geht es darum, wie du dich anmeldest, wie du angemeldet bleibst und was du tust, wenn es nicht klappt.

Wenn du noch kein Konto hast, muss dich ein Administrator [einladen](users.md).

## Anmelden

1. Öffne die Adresse deiner Website, gefolgt von `/admin`, zum Beispiel `https://example.com/admin`.
2. Gib **E-Mail** und **Passwort** ein.
3. Wähle **Anmelden**.

Hast du die [Zwei-Faktor-Anmeldung](two-factor.md) eingeschaltet, fragt ferrotta jetzt nach dem Code aus deiner Authenticator-App.

Du landest auf dem Dashboard. Hattest du vor dem Anmelden einen Link zu einer anderen Seite des Admins geöffnet, bringt ferrotta dich stattdessen zu dieser Seite.

## Angemeldet bleiben

Ohne **Angemeldet bleiben** meldet ferrotta dich nach zwei Stunden ohne Aktivität ab.

Setze vor dem Anmelden das Häkchen bei **Angemeldet bleiben**, um in diesem Browser angemeldet zu bleiben, auch nachdem du ihn geschlossen hast. Nutze das nur auf einem Gerät, das du allein verwendest.

## Abmelden

1. Wähle unten in der Seitenleiste deinen Namen.
2. Wähle **Abmelden**.

Das Abmelden beendet **Angemeldet bleiben** außerdem auf jedem Gerät, auf dem du das Häkchen gesetzt hattest. Jedes davon fragt also wieder nach deinem Passwort.

## Wenn das Anmelden fehlschlägt

**„Diese Zugangsdaten stimmen nicht mit unseren Daten überein.“** Die E-Mail-Adresse oder das Passwort ist falsch. ferrotta sagt nicht, welches von beiden, damit niemand ausprobieren kann, zu welchen Adressen es ein Konto gibt. Prüfe beides und versuche es noch einmal.

**„Zu viele Anmeldeversuche. Bitte in einer Minute erneut versuchen.“** Nach fünf fehlgeschlagenen Versuchen in Folge sperrt ferrotta die Anmeldung für diese E-Mail-Adresse aus deinem Netzwerk eine Minute lang. Warte und versuche es dann noch einmal. Das schützt Konten davor, dass jemand Passwörter durchprobiert.

## Wenn du dein Passwort vergessen hast

Wähle auf der Anmeldeseite **Passwort vergessen?**, und ferrotta schickt dir per E-Mail einen Link, über den du ein neues wählst. [Passwörter](passwords.md#ein-vergessenes-passwort-zurücksetzen) führt dich Schritt für Schritt hindurch und erklärt, was zu tun ist, wenn keine E-Mail ankommt.
