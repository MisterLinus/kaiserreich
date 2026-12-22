# Abnahme 0.4.7: Fehler beheben vor Phase 5

Go von Linus am 22.12.2026 (E-188). Die Nummern in Klammern stammen aus dem
Prüfbericht zu 0.4.6.

## A. Nichts geht verloren, nichts wird offen

| Nr. | Kriterium | Stand |
|---|---|---|
| A1 | Geheime Absätze bleiben im Quelltext geheim, auch wenn man sie verschiebt, ausschneidet und später einfügt oder den Absatz davor löscht. Der Quelltext zeigt, wie viele Absätze geheim sind. (1) | gebaut, getestet |
| A2 | Wird ein Artikel hier gespeichert, während der Geräteabgleich läuft, bleibt die eigene Fassung; die andere erscheint als Konflikt. (2) | gebaut, getestet |
| A3 | Wer den Editor verlässt, den Tab schließt oder die App beendet, verliert nichts: Die Änderung ist gespeichert. (3) | gebaut, getestet |
| A4 | Ungespeicherte Folien gehen nicht ohne Rückfrage verloren, weder beim Seitenwechsel noch beim Schließen von Tab oder App. (24) | gebaut, getestet |
| A5 | „Nicht als Rätsel verwenden“ bleibt beim Abgleich zweier Geräte und beim Zusammenführen erhalten. (4, 5) | gebaut, getestet |
| A6 | Eine Änderung während des Hochladens geht mit dem nächsten Senden hinaus, ohne zehn Minuten Wartezeit. (6) | gebaut, getestet |

## B. Präsentationen

| Nr. | Kriterium | Stand |
|---|---|---|
| B1 | Ein Link in der Vorführung öffnet den Artikel, das Vollbild endet und alles bleibt bedienbar. (23) | gebaut, getestet |
| B2 | „Vorführen“ startet immer im Vollbild. (25) | gebaut, getestet |
| B3 | Der Bildschirmschoner startet nicht, während man an Folien arbeitet oder vorführt. (26) | gebaut, getestet |

## C. Spieler

| Nr. | Kriterium | Stand |
|---|---|---|
| C1 | Das aktuelle Weltdatum kommt ohne Eintrag von Hand bei den Spielern an; „Heute“ und das Alter lebender Figuren sind da. (22) | gebaut, getestet |
| C2 | Der Kalender öffnet in der aktuellen Monatsansicht (ersetzt die Jahresansicht aus E-056). | gebaut, getestet |
| C3 | Hintergründe und Menümusik kommen mit dem Abgleich und erscheinen ohne Neustart (E-184, E-185). | gebaut, getestet |
| C4 | Spieler sehen keine gemerkten Suchen der Spielleitung und bekommen sie auch nicht geschickt. (8) | gebaut, getestet |

## D. Kaiserle und Seitenleiste

| Nr. | Kriterium | Stand |
|---|---|---|
| D1 | Das Spiel heißt überall „Kaiserle“; Serien und Ergebnisse bleiben erhalten. | gebaut, getestet |
| D2 | Nur der neueste Tipp ist ausgeklappt und steht oben; ältere sind eine Zeile mit Zeichen und lassen sich aufklappen (E-186). | gebaut, getestet |
| D3 | Linus erscheint bei den anderen als „Linus“. (14) | gebaut, getestet |
| D4 | Ohne Admin-Passwort erscheint das Spiel nicht als Sperrmeldung. (17) | gebaut, getestet |
| D5 | „Spiele“ steht unter der Lese-Ecke (E-183). | gebaut, getestet |

## E. Kleine Punkte im Aussehen

| Nr. | Kriterium | Stand |
|---|---|---|
| E1 | Editor: „Fertig“ springt nicht mehr in eine zweite Zeile. (9) | gebaut, im Browser angesehen |
| E2 | Die Trefferliste der Seitenleiste ist nicht mehr abgeschnitten. (10) | gebaut, im Browser angesehen |
| E3 | Das Inhaltsverzeichnis schneidet keine Zeile mehr durch. (11) | gebaut, im Browser angesehen |
| E4 | In schmalen Fenstern bleibt das Bild so klein, dass Titel und Text zu sehen sind. (12) | gebaut, im Browser angesehen |
| E5 | Kästchen, Schloss und Text stehen in den Angaben nebeneinander. (13) | gebaut, im Browser angesehen |
| E6 | „Titel, Text und Notizen“ lässt sich in der Suche mit Filtern wählen. (16) | gebaut, getestet |
| E7 | Der Kalender-Tab trägt den Namen des Kalenders, das Datumsfeld sieht aus wie die anderen. (18) | gebaut, im Browser angesehen |
| E8 | „Organisationen“ ist in der Seitenleiste ganz zu lesen. (19) | gebaut, im Browser angesehen |
| E9 | App-Bibel und README sind auf dem Stand. (15) | erledigt |

## Nicht in 0.4.7

- Phase 5: „Bearbeiten“ im Stammbaum, Ordner in Ordnern, Ordner-Ansicht mit
  Kacheln und Filtern, Protokoll und Bestätigung für KI-Änderungen.
- Später: 7 (Absturz beim Zusammenführen), 21 (beschädigte Einstellungsdatei).

## Allgemein

- Alle automatischen Prüfungen bestehen, jeder behobene Fehler aus A bis C
  hat einen eigenen Test.
- Die Daten aus 0.4.6 bleiben lesbar und unverändert.
