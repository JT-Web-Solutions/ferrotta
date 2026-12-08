# Tracking und Einwilligung

ferrotta kann die Besucher deiner Website mit Matomo, Fathom Analytics oder Google Analytics zählen. Sobald einer dieser Dienste eingerichtet ist, fragen deine Seiten die Besucher nach ihrer Einwilligung, laden den Dienst nur für die, die zustimmen, und lassen alle ihre Entscheidung später ändern. Diese Seite erklärt, wie du einen Dienst einrichtest, was Besucher sehen und wann gar nichts gefragt wird.

> [!NOTE]
> Der Bereich **Tracking** gehört zu den **Einstellungen**, die Administratoren und Rollen mit dem Recht **Einstellungen** offenstehen; siehe [Rollen](users.md#rollen).

## Einen Dienst einrichten

1. Öffne **Einstellungen** in der Seitenleiste und wähle **Tracking**.
2. Fülle die Felder des Dienstes aus, den du benutzt:

    | Dienst | Was du einträgst |
    | --- | --- |
    | **Matomo** | Die **Adresse von Matomo**, etwa `https://stats.example.com`, und die **Website-ID**, die Zahl, die deine Website in Matomo hat |
    | **Fathom Analytics** | Die **Site-ID** aus Fathom, die aus Buchstaben und Ziffern besteht |
    | **Google Analytics** | Die **Mess-ID** einer Google-Analytics-4-Property, die mit `G-` beginnt |

3. Wähle **Speichern**.

Du kannst mehrere Dienste gleichzeitig benutzen. Um einen Dienst nicht mehr zu benutzen, leere seine Felder und speichere.

Das Speichern leert den [Seiten-Cache](settings.md#seiten-cache), damit jede Seite die Änderung sofort zeigt.

Die Dienste sind für alle deine [Websites](websites.md) dieselben. Seiten, die als [Vorschau](entries.md#einen-eintrag-vor-dem-veröffentlichen-ansehen) im Admin gezeigt werden, laden nie einen Dienst.

## Was Besucher sehen

Solange mindestens ein Dienst eingerichtet ist, zeigt jede Seite deiner Website Besuchern, die sich noch nicht entschieden haben, unten am Bildschirm einen Hinweis namens **Datenschutz-Einstellungen**. Er bietet drei Möglichkeiten:

- **Alle akzeptieren** lädt jeden Dienst.
- **Alle ablehnen** lädt keinen.
- **Auswählen** listet die Dienste mit je einem Kästchen auf, und **Auswahl speichern** behält, was angekreuzt ist. Kein Kästchen ist angekreuzt, bevor der Besucher es ankreuzt.

**Alle akzeptieren** und **Alle ablehnen** sehen gleich aus, damit keine der beiden Möglichkeiten die leichtere ist.

Ein Dienst wird erst geladen, nachdem der Besucher ihm zugestimmt hat. Vorher lädt die Seite nichts von dem Dienst, und der Dienst setzt keine Cookies.

Die Entscheidung wird im Browser des Besuchers gespeichert und gilt für jede Seite der Website. Wenn du später einen weiteren Dienst hinzufügst, werden Besucher erneut gefragt, und zwar zu diesem Dienst.

### Die Einwilligung ändern oder widerrufen

Unten auf jeder Seite steht ein Link namens **Datenschutz-Einstellungen**. Er öffnet den Hinweis erneut, mit den Kästchen so, wie der Besucher sie hinterlassen hat. Widerruft ein Besucher die Einwilligung für einen Dienst, der schon läuft, löscht die Seite die Cookies des Dienstes und lädt sich ohne ihn neu.

### Deine Datenschutzerklärung verlinken

Trage unter **Einwilligung** im Bereich **Tracking** ein, wo deine Datenschutzerklärung steht, entweder als Seite deiner Website wie `/datenschutz` oder als vollständige Adresse. Der Hinweis verlinkt sie dann. Bei mehreren Websites hat jede ihr eigenes Feld.

ferrotta schreibt die Datenschutzerklärung nicht für dich. Nenne darin die Dienste, die du benutzt.

## Zählen, ohne vorher zu fragen

Matomo und Fathom Analytics haben einen Schalter namens **Zählen, ohne vorher zu fragen**. Ist er an:

- Der Dienst zählt jeden Besucher sofort, und der Hinweis erscheint für ihn nicht.
- Matomo wird angewiesen, keine Cookies zu setzen.
- Besucher können trotzdem widersprechen: **Datenschutz-Einstellungen** unten auf jeder Seite listet den Dienst mit angekreuztem Kästchen auf, und das Entfernen des Kreuzes beendet das Zählen.

> [!IMPORTANT]
> Ob du ohne Einwilligung zählen darfst, hängt vom Recht ab, das für dich gilt, und davon, wie der Dienst eingerichtet ist. Kläre das mit der Person, die dich zum Datenschutz berät, bevor du den Schalter einschaltest.

Google Analytics hat keinen solchen Schalter. Es setzt Cookies und sendet Daten an Google und wartet deshalb immer auf die Einwilligung.

## Wann nichts gefragt wird

Ohne Dienst zeigen deine Seiten keinen Hinweis und keinen Link **Datenschutz-Einstellungen**. Die Cookies, die ferrotta selbst setzt, sind für den Betrieb der Website nötig: Sie halten den Schutz eines Formulars vor gefälschten Anfragen am Laufen und merken sich, wer im Admin angemeldet ist. Cookies dieser Art brauchen keine Einwilligung, nur eine Erwähnung in deiner Datenschutzerklärung.

## In deinem eigenen Layout

Der Hinweis ist das Template `resources/views/site/_consent.html`, das `layout.html` direkt vor `</body>` einbindet:

```jinja
{% include "site._consent" %}
```

Behalte diese Zeile, wenn du ein eigenes Layout schreibst, sonst wird nie ein Dienst geladen. Der Link, der den Hinweis erneut öffnet, ist jeder Button mit dem Attribut `data-consent-open`:

```jinja
{% if trackers() and not preview %}
    <button type="button" data-consent-open hidden>{{ trans("site.consent.title", site.locale) }}</button>
{% endif %}
```

`trackers()` listet die eingerichteten Dienste auf, und `privacy_url(site.handle)` gibt die Adresse der Datenschutzerklärung der Website. Das Skript, das den Hinweis zeigt und die Dienste lädt, ist `resources/js/consent.ts`.

## Was noch nicht möglich ist

- Andere Dienste, etwa ein Tag-Manager oder Skripte für Werbung. Füge sie selbst in dein Layout ein; der Hinweis deckt sie nicht ab.
- Unterschiedliche Dienste oder IDs für jede Website.
- Die Texte des Hinweises im Admin ändern. Sie stehen in `resources/lang`.
- Ein Nachweis der Einwilligungen, die Besucher gegeben haben. Die Entscheidung wird nur im Browser des jeweiligen Besuchers gespeichert.
- Fragen, bevor ein Video von YouTube oder Vimeo gezeigt wird.
