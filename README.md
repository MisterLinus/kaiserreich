# Kaiserreich

Lokale Wiki-App für Pen-&-Paper-Welten. Läuft als einzelne Windows-Anwendung
auf dem PC oder vom USB-Stick und geht ohne Internet. Spielerkonten, Cloud und
Geräteabgleich laufen auf Wunsch über einen eigenen Server (`dienst/`).

Stand: Version 0.4.7. Phase 4 (Aufräumen und Grafik) ist gebaut, als Nächstes kommt Phase 5 (KI-Verwaltung). Was gilt, steht in `docs/app-bibel.md`. Den genauen Stand jedes Schritts nennt `docs/entscheidungen.md`, die Neuerungen stehen in `docs/patchnotes/`.

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `kern/` | Rust-Kern mit der gesamten Fachlogik. Weiß nichts von Fenstern, ist voll testbar. |
| `src-tauri/` | Dünne Fensterhülle (Tauri 2). Reicht Anfragen der Oberfläche an den Kern weiter. |
| `dienst/` | Der Server-Dienst für Konten, Einladungen, Spieler-Wiki, Cloud und Geräteabgleich (`docs/server.md`). |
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
npm run test:messen  Alle Prüfungen mit Zeitmessung (docs/testdauer.csv)
npm run veroeffentlichen   Prüfen, testen und die fertige .exe bauen (target/release/kaiserreich.exe)
```

Die Versionsnummer steht an zwei Stellen und muss gleich sein: `package.json`
und `[workspace.package]` in `Cargo.toml`. Ein Test wacht darüber.
