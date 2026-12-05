# Weiterleitungen

Eine Weiterleitung schickt Besucher, die eine Adresse aufrufen, an eine andere weiter. Nutze sie, wenn eine Seite umgezogen ist, wenn du eine Seite entfernt hast und ihre Besucher an einem sinnvollen Ort landen sollen, oder um einer langen Adresse eine kurze zu geben. Auch Suchmaschinen folgen Weiterleitungen, eine umgezogene Seite behält also, was sie sich verdient hat.

Öffne **Weiterleitungen** in der Seitenleiste, um die Weiterleitungen der [Website](websites.md) zu sehen, an der du gerade arbeitest. Du brauchst das Recht **Weiterleitungen verwalten**; siehe [Benutzer](users.md#was-eine-rolle-erlauben-kann). Die Rolle Redakteur, die ferrotta mitbringt, hat es nicht.

## Eine Weiterleitung anlegen

1. Wähle in der Seitenleiste **Weiterleitungen** und dann **Neue Weiterleitung**.
2. Trage unter **Von** die Adresse ein, die Besucher aufrufen, zum Beispiel `/alte-seite`. Sie beginnt mit `/` und ist eine Adresse der Website, an der du arbeitest.
3. Trage unter **Nach** ein, wo sie landen sollen: eine Adresse derselben Website, zum Beispiel `/neue-seite`, oder eine ganze URL, zum Beispiel `https://example.com/shop`.
4. Wähle die **Art**; siehe [Dauerhaft oder vorübergehend](#dauerhaft-oder-vorübergehend).
5. Wähle **Weiterleitung anlegen**.

Die Weiterleitung gilt sofort. Ein Schrägstrich am Ende macht keinen Unterschied: `/alte-seite` gilt auch für `/alte-seite/`.

Was in der aufgerufenen Adresse auf ein `?` folgt, geht an die neue Adresse mit, `/alte-seite?ref=mail` führt also zu `/neue-seite?ref=mail`. Hat **Nach** ein eigenes `?`, zählt nur dieses.

### Alles unter einer Adresse weiterleiten

Beende **Von** mit `/*`, damit die Weiterleitung für jede Adresse darunter gilt. `/blog/*` steht für `/blog/erster`, `/blog/2026/zweiter` und so weiter, aber nicht für `/blog` selbst; gib dieser Adresse bei Bedarf eine eigene Weiterleitung.

Ein `*` in **Nach** steht für das, wofür der `*` in **Von** stand:

| Von | Nach | Ein Besucher von | landet auf |
| --- | --- | --- | --- |
| `/blog/*` | `/artikel/*` | `/blog/erster` | `/artikel/erster` |
| `/shop/*` | `https://shop.example.com/*` | `/shop/schuhe/rot` | `https://shop.example.com/schuhe/rot` |
| `/termine/*` | `/kalender` | `/termine/2025/messe` | `/kalender` |

Passen mehrere Weiterleitungen zu einer Adresse, gewinnt die für genau diese Adresse, danach die mit dem längsten **Von**.

### Dauerhaft oder vorübergehend

- **Dauerhaft (301)** sagt, dass es die alte Adresse nicht mehr gibt. Suchmaschinen ersetzen sie durch die neue, und Browser merken sich die Weiterleitung. Das ist die richtige Art für eine umgezogene Seite.
- **Vorübergehend (302)** sagt, dass die alte Adresse wiederkommt, etwa während einer Kampagne. Suchmaschinen behalten die alte Adresse.

Weil Browser sich dauerhafte Weiterleitungen merken, landet ein Besucher, der einer gefolgt ist, womöglich noch eine Weile auf der neuen Adresse, nachdem du sie geändert oder gelöscht hast.

## Eine Seite gewinnt gegen eine Weiterleitung

Eine Weiterleitung gilt nur dort, wo deine Website nichts zu zeigen hat. Hat ein Eintrag, eine Liste, ein Begriff, ein Feed oder die Suche eine Seite an der Adresse, sehen Besucher diese Seite, und die Weiterleitung wartet. Nimm die Seite herunter oder ändere ihre Adresse, dann übernimmt die Weiterleitung.

Adressen unter `/admin` lassen sich nicht weiterleiten.

## Weiterleitungen, die ferrotta für dich anlegt

Wenn du den Slug eines veröffentlichten Eintrags änderst, ändert sich seine Adresse mit. ferrotta legt dann eine dauerhafte Weiterleitung von der alten zur neuen Adresse an, in der Liste mit **Automatisch** markiert, damit Links und Lesezeichen weiter funktionieren. Das setzt eine Sammlung mit einer [Adresse auf der Website](site.md#einer-sammlung-eine-adresse-geben) voraus.

- Weiterleitungen, die zur alten Adresse führten, führen jetzt direkt zur neuen.
- Eine Weiterleitung weg von der neuen Adresse wird entfernt, weil dort jetzt die Seite des Eintrags liegt.
- Mit [Versionen](versions.md) entsteht die Weiterleitung, wenn der geänderte Slug live geht, nicht solange er ein Entwurf ist.

Eine automatische Weiterleitung ist eine Weiterleitung wie jede andere: Ändere oder lösche sie, wann du willst. Sobald du sie speicherst, verliert sie die Markierung **Automatisch**.

Ändert sich der Slug eines Entwurfs, entsteht nichts, denn dessen Seite konnte niemand besuchen.

In einem [Seitenbaum](tree.md) geschieht dasselbe mit jeder veröffentlichten Seite, deren Adresse sich ändert: wenn du sie im Baum verschiebst, wenn sich der Slug einer Seite über ihr ändert, wenn eine Seite über ihr gelöscht wird und wenn der Baum ein- oder ausgeschaltet wird.

## Sehen, wie Weiterleitungen genutzt werden

Die Liste zeigt zu jeder Weiterleitung unter **Aufrufe**, wie oft Besucher ihr gefolgt sind, und unter **Letzter Aufruf**, wann das zuletzt jemand getan hat. Eine Weiterleitung, der lange niemand gefolgt ist, wird vielleicht nicht mehr gebraucht.

Um eine Weiterleitung zu finden, tippe einen Teil einer der beiden Adressen in **Suchen** über der Liste.

## Adressen, die ins Leere führen

ferrotta merkt sich jede Adresse, die Besucher aufgerufen haben und für die es weder eine Seite noch eine Weiterleitung gibt. So eine Adresse stammt oft von einem alten Link auf einer anderen Website, einem Lesezeichen oder einer Seite, die du gelöscht hast.

1. Wähle **Weiterleitungen** und dann **Nicht gefundene Seiten**. Die Zahl auf der Schaltfläche sagt, wie viele Adressen es sind.
2. Die Liste zeigt zu jeder Adresse unter **Aufrufe**, wie oft sie aufgerufen wurde, und unter **Letzter Aufruf**, wann zuletzt. Die am häufigsten aufgerufene Adresse steht oben.
3. Wähle **Weiterleitung anlegen** neben einer Adresse, die wichtig ist. Das Formular öffnet sich mit der eingetragenen Adresse; gib ein, wohin sie führen soll, und wähle **Weiterleitung anlegen**.

Eine Adresse mit Weiterleitung verschwindet aus der Liste. **Entfernen** streicht eine Adresse, die dir nicht wichtig ist, und **Liste leeren** streicht alle. Eine Adresse, die erneut aufgerufen wird, kommt wieder.

Viele Adressen in der Liste waren nie deine: Programme, die nach Schwachstellen suchen, fragen jede Website nach Adressen wie `/wp-login.php`. Die kannst du übergehen.

Die Liste gehört zur [Website](websites.md), die oben im Admin gewählt ist. Sie behält die 500 zuletzt aufgerufenen Adressen und keine, die länger als 255 Zeichen ist.

## Eine Weiterleitung ändern oder löschen

Wähle eine Weiterleitung in der Liste, ändere ihre Werte und wähle **Speichern**. Um sie zu entfernen, wähle auf derselben Seite **Weiterleitung löschen**. Besucher ihrer Adresse sehen dann wieder **Seite nicht gefunden**, sofern dort keine Seite liegt.

## Was noch nicht möglich ist

- Sehen, woher die Besucher einer Adresse kamen, die ins Leere führt.
- Eine Weiterleitung, wenn sich die Adresse einer Sammlung oder der Slug eines Begriffs ändert oder wenn ein Eintrag zurückgezogen oder gelöscht wird. Lege diese von Hand an.
- Andere Muster als `/*` am Ende einer Adresse, etwa ein `*` in der Mitte oder reguläre Ausdrücke.
- Weiterleitungen, die von der Domain, der Sprache des Besuchers oder dem abhängen, was auf das `?` folgt.
- Weiterleitungen als Datei importieren und exportieren.
