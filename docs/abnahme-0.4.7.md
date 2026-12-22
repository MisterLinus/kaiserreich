# Abnahme 0.4.7: Fehler beheben vor Phase 5

Go von Linus am 22.12.2026 (E-188). Die Nummern in Klammern stammen aus dem
Prüfbericht zu 0.4.6.

## A. Nichts geht verloren, nichts wird offen

| Nr. | Kriterium | Stand |
|---|---|---|
| A1 | Geheime Absätze bleiben im Quelltext geheim, auch wenn man sie verschiebt, ausschneidet und später einfügt oder den Absatz davor löscht. Der Quelltext zeigt, wie viele Absätze geheim sind. (1) | offen |
| A2 | Wird ein Artikel hier gespeichert, während der Geräteabgleich läuft, bleibt die eigene Fassung; die andere erscheint als Konflikt. (2) | offen |
| A3 | Wer den Editor verlässt, den Tab schließt oder die App beendet, verliert nichts: Die Änderung ist gespeichert. (3) | offen |
| A4 | Ungespeicherte Folien gehen nicht ohne Rückfrage verloren, weder beim Seitenwechsel noch beim Schließen von Tab oder App. (24) | offen |
| A5 | „Nicht als Rätsel verwenden“ bleibt beim Abgleich zweier Geräte und beim Zusammenführen erhalten. (4, 5) | offen |
| A6 | Eine Änderung während des Hochladens geht mit dem nächsten Senden hinaus, ohne zehn Minuten Wartezeit. (6) | offen |

## B. Präsentationen

| Nr. | Kriterium | Stand |
|---|---|---|
| B1 | Ein Link in der Vorführung öffnet den Artikel, das Vollbild endet und alles bleibt bedienbar. (23) | offen |
| B2 | „Vorführen“ startet immer im Vollbild. (25) | offen |
| B3 | Der Bildschirmschoner startet nicht, während man an Folien arbeitet oder vorführt. (26) | offen |

## C. Spieler

| Nr. | Kriterium | Stand |
|---|---|---|
| C1 | Das aktuelle Weltdatum kommt ohne Eintrag von Hand bei den Spielern an; „Heute“ und das Alter lebender Figuren sind da. (22) | offen |
| C2 | Der Kalender öffnet in der aktuellen Monatsansicht (ersetzt die Jahresansicht aus E-056). | offen |
| C3 | Hintergründe und Menümusik kommen mit dem Abgleich und erscheinen ohne Neustart (E-184, E-185). | offen |
| C4 | Spieler sehen keine gemerkten Suchen der Spielleitung und bekommen sie auch nicht geschickt. (8) | offen |

## D. Kaiserle und Seitenleiste

| Nr. | Kriterium | Stand |
|---|---|---|
| D1 | Das Spiel heißt überall „Kaiserle“; Serien und Ergebnisse bleiben erhalten. | offen |
| D2 | Nur der neueste Tipp ist ausgeklappt und steht oben; ältere sind eine Zeile mit Zeichen und lassen sich aufklappen (E-186). | offen |
| D3 | Linus erscheint bei den anderen als „Linus“. (14) | offen |
| D4 | Ohne Admin-Passwort erscheint das Spiel nicht als Sperrmeldung. (17) | offen |
| D5 | „Spiele“ steht unter der Lese-Ecke (E-183). | offen |

## E. Kleine Punkte im Aussehen

| Nr. | Kriterium | Stand |
|---|---|---|
| E1 | Editor: „Fertig“ springt nicht mehr in eine zweite Zeile. (9) | offen |
| E2 | Die Trefferliste der Seitenleiste ist nicht mehr abgeschnitten. (10) | offen |
| E3 | Das Inhaltsverzeichnis schneidet keine Zeile mehr durch. (11) | offen |
| E4 | In schmalen Fenstern bleibt das Bild so klein, dass Titel und Text zu sehen sind. (12) | offen |
| E5 | Kästchen, Schloss und Text stehen in den Angaben nebeneinander. (13) | offen |
| E6 | „Titel, Text und Notizen“ lässt sich in der Suche mit Filtern wählen. (16) | offen |
| E7 | Der Kalender-Tab trägt den Namen des Kalenders, das Datumsfeld sieht aus wie die anderen. (18) | offen |
| E8 | „Organisationen“ ist in der Seitenleiste ganz zu lesen. (19) | offen |
| E9 | App-Bibel und README sind auf dem Stand. (15) | offen |

## Nicht in 0.4.7

- Phase 5: „Bearbeiten“ im Stammbaum, Ordner in Ordnern, Ordner-Ansicht mit
  Kacheln und Filtern, Protokoll und Bestätigung für KI-Änderungen.
- Später: 7 (Absturz beim Zusammenführen), 21 (beschädigte Einstellungsdatei).

## Allgemein

- Alle automatischen Prüfungen bestehen, jeder behobene Fehler aus A bis C
  hat einen eigenen Test.
- Die Daten aus 0.4.6 bleiben lesbar und unverändert.
