# Prüflauf über einen Kanka-Export

Phase 2, Schritt 1. Ein Leseprogramm geht den ganzen entpackten Kanka-Export
durch und schreibt einen Bericht. Der Export wird dabei nur gelesen.

```
cargo run -p kaiserreich-kern --release --example kanka_pruefung -- <Export> <Bericht.md> [Zuordnung.toml]
```

- **Export:** der entpackte Ordner mit `campaign.json`, `characters/`, `gallery/` …
- **Bericht.md:** wohin der Bericht geschrieben wird. Er darf nicht im
  Exportordner liegen und gehört nicht ins Repository, weil er Namen aus der
  Welt enthält.
- **Zuordnung.toml:** Vorschlag, welcher Kanka-Typ in welche Kategorie
  wandert. Auch sie bleibt außerhalb des Repositorys. Form:

```toml
[[regel]]
modul = "characters"        # Kanka-Ordner
typen = ["NPC"]             # Kanka-Typen; ohne „typen“: alle übrigen des Ordners
kategorie = "Lebewesen"
unter = "NPC"
pruefen = false             # true: unsicherer Vorschlag
```

Der Bericht enthält: Einträge je Ordner, Typen und Statuswerte, den
Zuordnungsvorschlag, HTML-Stellen, die beim Umwandeln Schwierigkeiten machen,
Verweise und Bezüge ohne Ziel, fehlende und ungenutzte Bilder, die
vorkommenden Sichtbarkeiten, Daten und Zeiten, gleiche Namen und die
gefüllten Felder je Ordner.

Der Code liegt in `kern/src/kanka/`. Der Import (Schritt 3) baut auf dem
Leser dort auf.
