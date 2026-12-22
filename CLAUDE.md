# Kaiserreich: Hinweise für Claude

Bevor du etwas änderst, lies:

1. `docs/app-bibel.md`: was jetzt gilt, vor allem Abschnitt 2 (Arbeitsweise)
   und Abschnitt 10 (Fahrplan).
2. `docs/entscheidungen.md`: alle Entscheidungen mit Kennung (E-…), Status
   und Linus' eigenen Worten. Die neueste steht oben.
3. Die Kapitel und Entscheidungen, die der Auftrag berührt.

Was Linus im laufenden Gespräch sagt, gilt vor diesen Dateien.

## Das Wichtigste in Kürze

- Erst der Plan mit Abnahmekriterien, dann Linus' Go. Ohne Go wird nichts
  geändert (E-002, Ausnahme für kleine Fehler: E-146).
- Der Ordner `C:\Users\linus\Desktop\Nachschlagewerk` wird nie angefasst:
  nur lesen, nichts anlegen, ändern oder starten.
- Linus' echter Datenordner wird nur gelesen; Proben laufen an Kopien,
  Tests mit erfundenen Daten (E-005).
- Kein Push, kein Pull Request, kein GitHub-Release: das macht Linus.
  Lokal committen ist erlaubt.
- Rust nie als Ganzes mit `cargo fmt` formatieren.
- Server-Updates nur, wenn kein Abgleich läuft, und nach einem
  automatischen Snapshot (App-Bibel, Abschnitt 2).
- Meldungen auf Deutsch, ohne Emojis, mit geprüft / ungeprüft und einem
  Abschnitt „Ehrliche Schwächen“.

## Zwei Code-Fassungen (E-196)

- `Wiki-App-Arbeit/kaiserreich` (Zweig `main`): 0.4.X, was die Spieler haben.
- `Wiki-App-Arbeit/kaiserreich-0.5` (Zweig `phase-5`): 0.5.0, nur als
  Testversion.
- Jede Korrektur entsteht zuerst auf `main` und kommt dann mit
  `git merge main` nach `phase-5`. Nie umgekehrt, bis 0.5.0 fertig ist.
- `npm run testversion` baut im Ordner `kaiserreich-0.5` und hält an, wenn
  eine Korrektur fehlt.

## Befehle

```
npm run test:messen                  alle Prüfungen mit Zeitmessung
npx svelte-check --threshold error   Typprüfung der Oberfläche
npm run tauri build -- --no-bundle   .exe bauen (target/release/kaiserreich.exe)
```

Die Version steht in `Cargo.toml` (`[workspace.package]`), `package.json`
und `package-lock.json`; für jede Version gehört eine Datei nach
`docs/patchnotes/`.
