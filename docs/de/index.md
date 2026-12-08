# ferrotta-Dokumentation

ferrotta ist ein Content-Management-System. Du installierst es auf einem Server, meldest dich im Browser an seinem Admin an und verwaltest dort die Inhalte deiner Website.

> [!NOTE]
> ferrotta steht noch am Anfang. Heute kannst du es installieren, Benutzer anlegen, dich anmelden, Passwörter verwalten, die Sprache des Admins umstellen, Sammlungen mit eigenen Feldern anlegen, ihre Einträge bearbeiten, veröffentlichen und zeitlich planen, veröffentlichte Einträge als Seiten deiner Website zeigen, die Einträge einer Sammlung auf einer Übersichtsseite auflisten, die Menüs der Website aufbauen, Einträge nach Themen oder Schlagwörtern sortieren, Besucher die Website durchsuchen und Feeds abonnieren lassen, alte Adressen auf neue weiterleiten, Entwürfe und Versionen von Einträgen führen und sie vor dem Veröffentlichen freigeben lassen, Werte festlegen, die die ganze Website teilt, etwa was Suchmaschinen sehen, fertige Seiten in einem Cache behalten ihre Bilder, Videos und Dateien in Ordnern und Containern verwalten, auf deinem Server oder in einem S3-Bucket, Formulare für deine Besucher bauen und lesen, was sie senden, mehrere Websites mit eigenen Inhalten betreiben, etwa eine pro Sprache, und andere Anwendungen deine Inhalte über eine API lesen lassen. Diese Seiten beschreiben nur, was schon funktioniert, und wachsen mit jeder Version.

## Erste Schritte

- [Installation](installation.md): ferrotta einrichten, den ersten Benutzer anlegen und den Admin öffnen.
- [Docker und Downloads](packages.md): ferrotta aus seinem Docker-Image oder einem fertigen Download betreiben, ohne es zu bauen.

## Den Admin nutzen

- [An- und abmelden](signing-in.md): anmelden, angemeldet bleiben und was zu tun ist, wenn die Anmeldung fehlschlägt.
- [Passwörter](passwords.md): dein Passwort ändern, ein vergessenes zurücksetzen oder eines im Terminal setzen.
- [Zwei-Faktor-Anmeldung](two-factor.md): dein Konto mit einem Code aus einer App auf deinem Handy schützen.
- [Im Admin zurechtfinden](admin.md): die Seitenleiste, das Dashboard und das Umstellen der Sprache.

## Mit Inhalten arbeiten

- [Sammlungen](collections.md): die Arten von Inhalten anlegen, die deine Website hat, und ihre Felder anordnen.
- [Einträge](entries.md): Inhalte anlegen, bearbeiten, veröffentlichen, zeitlich planen und löschen.
- [Einträge importieren](import.md): viele Einträge auf einmal aus einer CSV-Datei anlegen.
- [Versionen und Freigaben](versions.md): Änderungen als Entwurf speichern, zu früheren Versionen zurückgehen und Einträge vor dem Veröffentlichen freigeben lassen.
- [Deine Website](site.md): Einträgen eine Adresse geben und mit Templates ändern, wie ihre Seiten aussehen.
- [Seitenbaum](tree.md): Seiten unter andere Seiten legen, ihnen eine Reihenfolge geben und Brotkrumen zeigen.
- [Suche und Feeds](search.md): Besucher die Website durchsuchen lassen und die neuesten Einträge einer Sammlung als Feed anbieten.
- [Navigation](navigation.md): die Menüs deiner Website aufbauen und ihre Menüpunkte in Reihenfolge bringen.
- [Globals](globals.md): Werte festlegen, die jede Seite teilt, etwa Name und Beschreibung der Website für Suchmaschinen.
- [Suchmaschinen](seo.md): sehen, was deine Seiten Suchmaschinen und sozialen Netzwerken sagen, es für einen Eintrag ändern und Bilder ohne Beschreibung finden.
- [Tracking und Einwilligung](tracking.md): deine Besucher mit Matomo, Fathom Analytics oder Google Analytics zählen und sie vorher nach ihrer Einwilligung fragen.
- [Weiterleitungen](redirects.md): Besucher einer alten Adresse an eine neue weiterschicken und Adressen erhalten, wenn ein Eintrag umzieht.
- [Taxonomien](taxonomies.md): Einträge nach Themen oder Schlagwörtern sortieren und jedem Begriff eine Seite geben, die seine Einträge auflistet.
- [Formulare](forms.md): Besucher über Formulare mit einer oder mehreren Seiten schreiben lassen und lesen, exportieren und weitergeben, was sie gesendet haben.
- [Websites](websites.md): deine Website in mehreren Sprachen oder Fassungen betreiben und Einträge von einer zur anderen bringen.
- [Assets](assets.md): Bilder, Videos und Dateien hochladen, sortieren und verschlagworten, beschreiben, zuschneiden, Fokuspunkte setzen und sie auf deinem Server oder in S3 ablegen.

## Deine Website verwalten

- [Benutzer](users.md): andere Personen in den Admin einladen und festlegen, was sie dürfen.
- [Aktivität](activity.md): sehen, wer im Admin wann was geändert hat.
- [Einstellungen](settings.md): die Website mit dem Seiten-Cache schneller machen, den E-Mail-Versand prüfen und sehen, worauf die Installation läuft.
- [API](api.md): andere Anwendungen deine veröffentlichten Inhalte lesen lassen, mit Tokens, die du vergibst.
- [ferrotta auf einem Server betreiben](deployment.md): ferrotta für den Betrieb bauen, am Laufen halten, aktualisieren und sichern.
- [ferrotta auf Laravel Cloud betreiben](cloud.md): ferrotta ohne eigenen Server betreiben, mit einer MySQL-Datenbank und Buckets.
- [E-Mail](email.md): ferrotta E-Mails über SMTP, Mailgun oder Resend senden lassen.
