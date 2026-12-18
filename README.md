# Kaiserreich

Lokale Wiki-App für Pen-&-Paper-Welten. Läuft als einzelne Windows-Anwendung
vom USB-Stick, ohne Konto und ohne Internetzwang.

Stand: Phase 3, Fehlerblock A (Version 0.4.0 in Arbeit). Das Wiki mit Editor, Stammbäumen, Kalendern, Sicherungen, Verschlüsselung und Debug-Menü ist fertig. Den genauen Stand jedes Schritts nennt `docs/entscheidungen.md`, die Neuerungen stehen in `docs/patchnotes/`.

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `kern/` | Rust-Kern mit der gesamten Fachlogik. Weiß nichts von Fenstern, ist voll testbar. |
| `src-tauri/` | Dünne Fensterhülle (Tauri 2). Reicht Anfragen der Oberfläche an den Kern weiter. |
| `src/` | Oberfläche (Svelte 5, TypeScript). Spricht nur über `src/lib/kern.ts` mit dem Kern. |
| `src/design/` | Designsystem: `design.css` ist die eine Stelle für Farben, Schriften und Abstände; daneben die Grundbausteine. |
| `src/rahmen/` | Rahmen der App: eigene Fensterleiste, Seitenleiste, Tabs und der Teiler der geteilten Ansicht. |
| `src/seiten/` | Die Seiten, die in einem Tab stehen können (Start, Einstellungen, Arbeitsbereich). |
| `tests/` | Übergreifende Prüfungen, z. B. einheitliche Versionsnummer. |
| `docs/datenformat.md` | Beschreibung des Datenformats: Ordneraufbau, Kennungen, Artikelformat. |
| `assets/logo/` | Quelle des App-Symbols. |

Weltdaten liegen nie in diesem Repository.

## Befehle

```
npm install          Abhängigkeiten holen
npm run tauri dev    App im Entwicklungsmodus starten
npm run test:alles   Alle Prüfungen (Typen, Oberfläche, Rust-Kern)
npm run tauri build -- --no-bundle   Fertige .exe bauen (target/release/kaiserreich.exe)
```

Die Versionsnummer steht an zwei Stellen und muss gleich sein: `package.json`
und `[workspace.package]` in `Cargo.toml`. Ein Test wacht darüber.
