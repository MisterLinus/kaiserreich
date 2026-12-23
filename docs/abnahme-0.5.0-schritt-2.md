# Abnahme 0.5.0, Schritt 2: Zugang zu Claude und Kosten

Go von Linus am 22.12.2026 (E-198). Freigegeben am 22.12.2026 (E-201).

Nachbesserung in 0.5.0-test.3: test.2 nahm nur Schlüssel mit dem Anfang
`sk-ant-api` an. Persönliche Schlüssel beginnen anders. Jetzt zählt nur der
gemeinsame Anfang `sk-ant-`, und genau danach schwärzen und suchen alle
Stellen.

| Nr. | Kriterium | Stand |
|---|---|---|
| Z1 | Der Schlüssel steht in keiner Datei lesbar. | getestet mit erfundenem Schlüssel: Testwelt, Anfang, Kosten und Protokolle durchsucht. Sicherung, Abgleich, Export und Spielerpaket lesen nur die Testwelt, dort liegt er nicht; einzeln erzeugt wurden sie im Test nicht |
| Z2 | Er überlebt Zurücksetzen und Auffrischen, Entfernen löscht ihn wirklich. | getestet mit erfundener Welt |
| Z3 | Spieler können keinen KI-Befehl ausführen. | getestet für jeden Befehl `ki_*` |
| Z4 | Nur `api.anthropic.com` ist erreichbar, auch Umleitungen führen nirgendwohin. | getestet: fremde Adressen scheitern vor dem Verbinden |
| Z5 | Ist ein Limit erreicht, startet kein Auftrag. | getestet, auch bei voller Platte und unlesbarem Kostenbuch |
| Z6 | Gleichzeitige Aufträge überschreiten das Limit nie, auch nach einem Absturz. | getestet mit acht zugleich und nachgestelltem Absturz |
| Z7 | Ein nachgestellter Anbieter ersetzt Claude, ohne dass sich der Auftrag ändert. | getestet |
| Z8 | Ohne Internet, Schlüssel oder Guthaben erscheint der richtige Grund, das Wiki läuft weiter. | Gründe getestet; in der fertigen App ungeprüft |
| Z9 | Verbindung und Testfrage gehen mit dem echten Schlüssel, der Preis passt zur Claude Console. | von Linus am 22.12.2026 abgehakt (Sonnet 5.6, zweimal 0,0003 $) |
| Z10 | Das Protokoll zeigt jeden Lauf, auch abgebrochene. | getestet |
| Z11 | Eine Änderung in der echten Welt ist nach dem Auffrischen da (T8 aus Schritt 1). | von Linus am 22.12.2026 ausgeführt; drei Dateien in beiden Welten gleich, echte Welt bis auf Linus' eigene Änderung und acht Verwaltungsdateien unverändert |

## So ist es gebaut

- `kern/src/ki/`: Preise, Kostenbuch, Ablauf, Übersetzung für Claude und der
  nachgestellte Anbieter. Beträge sind ganze Milliardstel Dollar.
- `src-tauri/src/verbindung.rs` lässt genau einen Rechner zu,
  `kiverbindung.rs` spricht mit ihm, `kibefehle.rs` hält Schlüssel und Befehle.
- Der Schlüssel liegt in `Anmeldung/ki-schluessel.bin`, von Windows für dieses
  Benutzerkonto verschlossen. Gesendet wird er als `Authorization: Bearer`. Die Kosten liegen in `KI-Kosten`.
- Reißt die Antwort nach dem Senden ab, zählt der Höchstpreis.
- `npm run testversion` sucht vor dem Bauen im Code nach Schlüsseln.

## Für später

- Preise stehen fest im Code (`preise.rs`, mit Datum) und müssen bei einer
  Preisänderung angepasst werden.
- Lehnt Claude eine Anfrage ab, könnte ein anderes Modell einspringen
  (`fallbacks`). Für die feste Testfrage ist das nicht eingebaut.
- Das gemeinsame Limit für beide Geräte kommt mit Schritt 8.
