# Abnahme 0.5.0, Schritt 1: Testversion und Testwelt

Freigegeben von Linus am 22.12.2026 (E-197). T8 an der echten Welt wird beim
Test von Schritt 2 mitgeprüft.

Go von Linus am 22.12.2026 (E-195, E-196). Noch ohne Künstliche Intelligenz.

| Nr. | Kriterium | Stand |
|---|---|---|
| T1 | Alle kopierten Dateien gleichen dem Original. Geändert sind nur die Kennung des Datenordners und die Einstellungen zu Sicherung und Update-Suche; dazu kommt `.app/testwelt.json` mit Datum und Prüfsummen. | geprüft an der echten Kopie: alle anderen Dateien sind gleich |
| T2 | Die echte Welt ist nach Anlegen, Arbeiten, Zurücksetzen und Auffrischen Datei für Datei unverändert. | geprüft: 8 von 4.707 Dateien anders, alles Verwaltungsdateien der normalen App, die nebenher lief; kein Artikel, kein Bild, kein Konto |
| T3 | Schreiben außerhalb des eigenen Ordners scheitert, auch über Export, Sicherung, Windows-Verknüpfungen und „..“. | getestet (`kern/tests/schreibsperre.rs`) |
| T4 | Beim Start und bei Server, Spielern, Geräteabgleich und Update geht nichts hinaus, auch mit einem hineinkopierten Zugang. | getestet: ein Zählserver sah keine Anfrage |
| T5 | Keine Zugangsdatei liegt in `Testwelt` oder `Anfang`. | geprüft an der echten Kopie |
| T6 | Zurücksetzen stellt den Anfang genau her. | getestet mit erfundener Welt; von Linus erprobt (geht) |
| T7 | Abbruch oder volle Platte hinterlassen nie eine halbe Testwelt. | Abbruch getestet |
| T8 | Eine Änderung in der echten Welt ist nach dem Auffrischen da; eine Änderung während des Kopierens fällt auf. | getestet mit erfundener Welt; an der echten Welt lief noch kein Auffrischen |
| T9 | Die Kennzeichnung ist in jeder Ansicht da, auch bei der Anmeldung und im Vollbild. | von Linus erprobt (geht) |
| T10 | Beide Apps laufen gleichzeitig, ohne sich zu stören. | von Linus erprobt (geht) |
| T11 | Eine Korrektur aus 0.4.X landet in beiden Fassungen. Fehlt sie in 0.5.0, wird keine Testversion gebaut. | erprobt mit einer echten Korrektur an `CLAUDE.md` |

## So ist es gebaut

- Schreiben geht nur über `kern/src/platte.rs`, Verbindungen nur über
  `src-tauri/src/verbindung.rs`. Je ein Test sucht im Quelltext nach Wegen
  daran vorbei.
- Kopiert wird in `kern/src/testwelt.rs`, immer vor dem Öffnen der Welt. Die
  neue Fassung entsteht daneben und ersetzt die alte erst, wenn jede Datei
  verglichen ist.
- Die Sperren stecken im Bau-Schalter `testversion` und lassen sich in der
  fertigen App nicht umschalten. Ein Zwischenstand von 0.5.0 ohne diesen
  Schalter startet nicht.
