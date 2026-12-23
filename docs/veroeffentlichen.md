# Eine neue Version veröffentlichen

Die App sucht ihre Updates unter den „Releases“ des Repositorys
`MisterLinus/kaiserreich` auf GitHub. Damit sie eine Version findet und
einspielt, muss das Release so aussehen:

1. **Versionsnummer erhöhen**, überall gleich: `version` in `package.json` und
   `package-lock.json` (dort zweimal) und `version` unter `[workspace.package]`
   in `Cargo.toml`.
   Die Nummer hat drei Teile, etwa `0.2.0`. Dazu muss
   `docs/patchnotes/<Version>.md` bestehen: Die App trägt ihre eigenen
   Patch-Notes fest in sich und baut ohne die Datei nicht (seit 0.4.0).
   Die vorige Version kommt in `updatebefehle.rs` in die Liste
   `FRUEHERE_NOTIZEN`, ein Test achtet darauf.
2. **Bauen:** erst alles eintragen (committen), dann `npm run veroeffentlichen`.
   Das prüft, testet, baut und durchsucht die fertige Datei (siehe „Was beim
   Bauen geprüft wird“). Hochgeladen wird dabei nichts. Die Datei liegt danach
   unter `target/release/kaiserreich.exe`, ihre Prüfsumme steht am Ende da.
   Hat sich der Dienst geändert, kommt er zuerst auf den Server (siehe
   `server.md`).
3. **Release anlegen** auf GitHub (Releases › „Draft a new release“):
   - Tag: `v` und die Versionsnummer, etwa `v0.2.0`.
   - Titel nach Wunsch. In die Beschreibung kommen die **Patch-Notes**
     (siehe unten). Die App zeigt sie vor dem Update als „Was sich ändert“
     und danach unter Einstellungen › Updates als „Neu in Version …“.
   - Als Datei die .exe anhängen. Ihr Name muss mit `Kaiserreich` beginnen und
     auf `.exe` enden, etwa `Kaiserreich.exe`.
   - Weder „pre-release“ noch Entwurf: Beides übersieht die App.
4. **Veröffentlichen.** GitHub berechnet zu der Datei selbst eine Prüfsumme
   (SHA-256). Die App vergleicht sie nach dem Laden. Sie muss dieselbe sein,
   die das Bauen genannt hat.

Ein gewöhnliches Release bietet die App sofort allen Spielern an. Soll eine
Version erst auf den eigenen PCs laufen, wird die Datei von Hand verteilt und
das Release später angelegt. Ändert sich danach noch etwas, braucht es eine neue
Nummer: Eine Datei mit derselben Nummer bietet die App nicht noch einmal an.

## Was beim Bauen geprüft wird

Die Testversion (`npm run testversion`) und die gewöhnliche App (`npm run
veroeffentlichen`) laufen durch dieselben Prüfungen (`skripte/pruefungen.ts`).
Findet eine etwas, hält der Bau an und nennt die Datei. Mit `-- --pruefen`
läuft nur der erste Teil.

Vorher:

- Die Version ist überall dieselbe, und ihre Patch-Notes sind da. Ein
  Zwischenstand („-test“) wird nur als Testversion gebaut.
- Alles ist eingetragen, und keine Korrektur vom Zweig `main` fehlt.
- Im Repository steht nichts, das wie ein Schlüssel zu Claude aussieht.
- Dort liegt nichts aus der KI-Verwaltung, dem Kostenbuch, einer Messung oder
  der Testwelt und keine Schlüsseldatei. Dieselben Namen stehen in `.gitignore`.
- Die Tests sind grün.

Nachher:

- In der `.exe` und der gebauten Oberfläche steht kein vollständiger Schlüssel.
- In der gewöhnlichen App fehlen die Testseiten, die Prüfpunkte und die
  erfundene Welt der Messung. In der Testversion sind sie alle da.

Welche Seiten nur zur Testversion gehören, steht in `skripte/testseiten.ts`.
Die Messwelt hängt am Schalter `messwelt` des Kerns. Ein Bau an den Skripten
vorbei hält mit einer Meldung an (`src-tauri/build.rs`).

## Patch-Notes schreiben

Die Vorlage liegt unter `docs/patchnotes/vorlage.md`. Für jede Version
entsteht daraus eine Datei `docs/patchnotes/<Version>.md`; ihr Inhalt kommt
unverändert in die Beschreibung des Release.

- Gliederung: `## Neu`, `## Geändert`, `## Behoben`, bei Bedarf
  `## Hinweise`. Abschnitte ohne Inhalt entfallen.
- Je Punkt eine Zeile, die mit `- ` beginnt. Der Name einer Neuerung steht
  fett vorn: `- **Name**: Was man jetzt tun kann.`
- Geschrieben wird für Nutzer, nicht für Entwickler: was man sieht und tun
  kann, keine Dateinamen und keine Fachwörter.
- Die App versteht Überschriften (`#` bis `###`), Listen (`-`, `*`,
  `1.`), **fett**, *kursiv* und `Code`. Links zeigt sie als Text mit der
  Adresse dahinter. Bilder, Tabellen und HTML zeigt sie nicht; HTML erscheint
  als gewöhnlicher Text.

## Was die App daraus macht

- Sie fragt `https://api.github.com/repos/MisterLinus/kaiserreich/releases/latest`
  ab und schickt dabei nur ihren Namen und ihre Versionsnummer mit.
- Ist die Version dort höher als die eigene, bietet sie das Update an.
- Vom Release-Text liest sie bis zu 100.000 Zeichen (bis 0.3.1 nur 6.000;
  darum steht oben in 0.4.0 eine kurze Zusammenfassung). Nach dem Update
  zeigt sie ihre eigenen, fest eingebauten Patch-Notes.
- Spieler suchen und spielen Updates genauso ein (seit 0.4.0). Der Server
  verlangt von ihnen mindestens die Version der Spielleitung, aber nie mehr
  als die neueste auf GitHub veröffentlichte.
- Vor dem Austausch merkt sie sich die Patch-Notes im Datenordner
  (`.app/neuigkeiten.json`), damit sie sie nach dem Neustart ohne Internet
  zeigen kann.
- Beim Einspielen sichert sie zuerst die Daten, lädt die .exe neben die
  laufende, prüft Größe, Prüfsumme und Dateiart, tauscht die Dateien aus und
  startet neu. Die vorherige .exe bleibt bis zum nächsten Start als
  `kaiserreich.exe.alt` liegen und wird dann entfernt.
- Geladen wird nur von Adressen unter
  `https://github.com/MisterLinus/kaiserreich/releases/download/`.

## Grenzen

- Die .exe ist nicht signiert. Windows kann beim ersten Start einer neuen
  Version nachfragen („Der Computer wurde durch Windows geschützt“).
- Liegt die App in einem Ordner, in den sie nicht schreiben darf, etwa unter
  `C:\Programme`, klappt der Austausch nicht. Die App sagt das und ändert nichts.
- Ein Release ohne Prüfsumme oder ohne passende .exe bietet die App nicht an.
