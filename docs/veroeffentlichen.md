# Eine neue Version veröffentlichen

Die App sucht ihre Updates unter den „Releases“ des Repositorys
`MisterLinus/kaiserreich` auf GitHub. Damit sie eine Version findet und
einspielt, muss das Release so aussehen:

1. **Versionsnummer erhöhen**, an zwei Stellen gleich: `version` in
   `package.json` und `version` unter `[workspace.package]` in `Cargo.toml`.
   Die Nummer hat drei Teile, etwa `0.2.0`.
2. **Bauen:** `npm run tauri build -- --no-bundle`. Die fertige Datei liegt
   danach unter `target/release/kaiserreich.exe`.
3. **Release anlegen** auf GitHub (Releases › „Draft a new release“):
   - Tag: `v` und die Versionsnummer, etwa `v0.2.0`.
   - Titel und Beschreibung nach Wunsch. Die Beschreibung zeigt die App als
     „Was sich ändert“.
   - Als Datei die .exe anhängen. Ihr Name muss mit `Kaiserreich` beginnen und
     auf `.exe` enden, etwa `Kaiserreich.exe`.
   - Weder „pre-release“ noch Entwurf: Beides übersieht die App.
4. **Veröffentlichen.** GitHub berechnet zu der Datei selbst eine Prüfsumme
   (SHA-256). Die App vergleicht sie nach dem Laden.

## Was die App daraus macht

- Sie fragt `https://api.github.com/repos/MisterLinus/kaiserreich/releases/latest`
  ab und schickt dabei nur ihren Namen und ihre Versionsnummer mit.
- Ist die Version dort höher als die eigene, bietet sie das Update an.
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
