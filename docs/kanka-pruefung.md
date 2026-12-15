# Prüflauf über einen Kanka-Export

Phase 2, Schritt 1. Ein Leseprogramm geht den ganzen entpackten Kanka-Export
durch und schreibt einen Bericht. Der Export wird dabei nur gelesen.

```
cargo run -p kaiserreich-kern --release --example kanka_pruefung -- <Export> <Bericht.md> [Zuordnung.toml] [Aufbau.toml]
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

[[regel]]
modul = "races"
namen = ["Zwerge"]           # Namen gehen vor Typen
kategorie = "Völker"
unter = "Sterbliche Völker"

[[feld]]
modul = "characters"
kanka = "character_races[].race_id"   # Pfad im Kanka-Eintrag
feld = "volk"                         # Feld im Aufbau

[[status]]
modul = "locations"
nummer = 6                            # Kanka-Statusnummer
unter = "Länder"                      # wahlweise: gilt nur für diese Unter-Kategorie
wert = "Vergangenheit"                 # Wert im Feld status

[[umleitung]]
modul = "characters"
von = "Bert"                           # Verweise auf diesen Eintrag …
nach = "Bert der Zweite"               # … zeigen beim Import auf diesen

[[umbenennung]]
modul = "calendars"
von = "Alter Kalender"                 # dieser Eintrag …
nach = "Neuer Kalender"                # … heißt in der App so
```

- **Aufbau.toml:** der Aufbau des Arbeitsbereichs (siehe `datenformat.md`).
  Mit ihm prüft der Bericht, ob jede Kategorie, Unter-Kategorie und jedes
  Feld der Zuordnung dort steht. Ein Feld muss nur in Kategorien stehen, in
  denen ein Eintrag es wirklich mitbringt.

Der Bericht enthält: Einträge je Ordner, Typen und Statuswerte, den
Zuordnungsvorschlag, HTML-Stellen, die beim Umwandeln Schwierigkeiten machen,
Verweise und Bezüge ohne Ziel, fehlende und ungenutzte Bilder, die
vorkommenden Sichtbarkeiten, Daten und Zeiten, gleiche Namen und die
gefüllten Felder je Ordner.

Der Code liegt in `kern/src/kanka/`. Der Import (Schritt 3) baut auf dem
Leser dort auf.

## Probelauf des Imports

Der Import selbst läuft in der App (Seite des Arbeitsbereichs, „Aus Kanka einlesen“). Zum Ausprobieren ohne App gibt es einen Probelauf in einen leeren Testordner:

```
cargo run -p kaiserreich-kern --release --example kanka_import -- <Export> <Testordner> <aufbau.toml> <zuordnung.toml>
```

Er liest den Export zweimal ein. Der zweite Lauf muss alles als unverändert melden.
