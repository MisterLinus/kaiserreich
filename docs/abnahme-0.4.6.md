# Abnahmekriterien für 0.4.6 (Kaiserreich-dle und KI-Export)

**Freigegeben zum Bau von Linus am 22.12.2026** (E-177 bis E-180). Nur er ändert oder
schwächt sie ab.
Reihenfolge: 1. KI-Export; 2. Spiel ohne Server, Testversion; 3. Ergebnisse über den
Server; 4. Statistik und Jahresrückblick; 5. Abschluss.

## Rätsel

- S1: Jeden Tag gibt es ein Rätsel „Ort“ und eines „Charakter“, je 5 Versuche. Ein ungültiger oder doppelter Tipp kostet keinen Versuch.
- S2: Zwei Spieler mit verschiedenen Freigaben und verschieden altem Abgleich bekommen am selben Tag dieselbe Lösung und dieselben Hinweise, auch offline, solange ihr Vorrat reicht.
- S3: Der Tag wechselt um Mitternacht deutscher Zeit, auch bei Sommerzeit und in anderen Zeitzonen.
- S4: Der Vorrat reicht mindestens 90 Tage. Ist er leer, sagt die App das, und keine Serie reißt dadurch.
- S5: Eine Lösung wiederholt sich erst, wenn alle geeigneten Artikel ihrer Art dran waren.
- S6: Wortzahl und Verlinkungen stehen von Anfang an da. Jeder Fehler schaltet den nächsten Hinweis frei: Status, Typ, Volk oder Land, Anfangsbuchstabe. Nach jedem Tipp zeigt die App Hinweis und Vergleich. Der Vergleich stimmt mit den Artikeln überein, geprüft an Beispielen für jede Angabe.
- S7: Ein angefangenes Rätsel geht nach einem Neustart weiter. Ein beendetes lässt sich nicht noch einmal spielen, auch nicht auf einem zweiten Gerät mit Verbindung.

## Nichts Geheimes

- S8: Als Lösung kommen nur Artikel vor, die für alle freigegeben sind, mindestens 50 Wörter im Haupttext haben und in mindestens drei anderen Artikeln offen erwähnt sind: NPC, Spieler-Charaktere, Gottheiten, Tiefenwesen und Drachen, dazu Länder, Orte und Mystisches. Geheime, einzeln freigegebene, ausgeschlossene und gelöschte Artikel kommen nie vor.
- S9: Wortzahl, Verlinkungen, Status, Typ, Volk, Land und Vergleich beruhen nur auf dem, was alle sehen dürfen. Geheime Absätze und Angaben ändern keine Zahl.
- S10: Die Vorschläge bei der Eingabe enthalten nur Artikel, die der Spieler selbst sehen darf.
- S11: Die Oberfläche erfährt die Lösung erst, wenn das Rätsel beendet ist. Das gilt auch für die Spielleitung.
- S12: Wird der Artikel des Tages geheim oder gelöscht, entfällt das Rätsel nach dem nächsten Abgleich, ohne den Namen zu nennen. Keine Serie reißt dadurch.

## Ergebnisse der anderen

- S13: Wer fertig ist, sieht von allen, die auch fertig sind: Spielername, gelöst oder nicht, Zahl der Versuche.
- S14: Vorher gibt schon der Server die Ergebnisse der anderen nicht heraus, nicht nur die Oberfläche.
- S15: Der Server kann weder Lösung noch Ergebnisse lesen.
- S16: Ein offline gespieltes Ergebnis kommt nach, sobald wieder Verbindung besteht, und zählt für seinen Tag. Nichts wird doppelt gezählt.

## Statistik

- S17: Die Spielseite zeigt gespielt, gelöst, Verteilung der Versuche, laufende und längste Serie, getrennt für Ort und Charakter.
- S18: Der Jahresrückblick der Spielleitung zeigt je Person gelöste Rätsel, durchschnittliche Versuche und längste Serie. Bestehende Zähler bleiben unverändert.

## Spielleitung und Aussehen

- S19: Ein Haken am Artikel schließt ihn als Lösung aus, eine Liste zeigt alle ausgeschlossenen. Der Haken ändert den Artikel nicht und gilt auf allen Geräten der Spielleitung.
- S20: Das Spiel lässt sich je Arbeitsbereich abschalten. Dann fehlt die Kategorie „Spiele“ bei allen.
- S21: Die Seitenleiste hat eine Kategorie „Spiele“ mit „Kaiserreich-dle“, für Spieler und Spielleitung.
- S22: Das Spiel ist hell und dunkel lesbar (4,5 zu 1), ganz mit der Tastatur bedienbar, und der Vergleich ist auch ohne Farben zu verstehen.

## KI-Export

- S23: „KI-Export“ enthält Titel, Kategorie, Status, Steckbrief, Beziehungen und Haupttext, aber keinen Beitrag.
- S24: „KI-Export Beiträge“ enthält alle Beiträge mit Überschriften und dem Titel des Artikels, sonst nichts. Ohne Beiträge fehlt der Knopf.
- S25: Bei Stammbaum-Artikeln gibt es den KI-Export mit Personen, Lebensdaten und Verbindungen als lesbarem Text.
- S26: Für alle drei gelten D29 bis D33 aus 0.4.5 weiter: Geheimes nur mit Haken und markiert, nur für die Spielleitung, keine Datei ändert sich.

## Alles zusammen

- S27: Eine App mit 0.4.5 oder älter arbeitet mit dem neuen Server und dem neuen Stand weiter wie bisher.
- S28: Alle bisherigen automatischen Prüfungen bestehen, keine wird abgeschwächt.
- S29: Das Update ändert an Artikeln, Bildern und Einstellungen einer Testwelt nichts.

## Stand der Prüfung am 22.12.2026

Die Testversion aus Schritt 2 entfiel: Die Ergebnisse über den Server waren fertig, bevor sie gebaut war. Linus prüft gleich 0.4.6.

| Kriterien | Stand | Womit |
|---|---|---|
| S1 bis S5, S7 | geprüft | automatische Prüfungen des Kerns, zweites Gerät mit echtem Dienst auf diesem PC |
| S6 | teilweise geprüft | Hinweise und Vergleich an erfundenen Beispielen, nicht an Artikeln der echten Welt |
| S8 bis S12 | geprüft | automatische Prüfungen, dazu Zählung an einer Kopie |
| S13 bis S16 | geprüft | Prüfung mit echtem Dienst: zwei Spieler und die Spielleitung, einer an zwei Geräten |
| S17, S18, S20, S21 | teilweise geprüft | Rechnung automatisch, Aussehen im unsichtbaren Browser mit Beispieldaten |
| S19 | teilweise geprüft | Haken und Liste automatisch; dass der Plan mit auf die anderen Geräte reist, folgt aus den Regeln des Abgleichs, ist aber nicht eigens geprüft |
| S22 | geprüft | Kontrast hell und dunkel gemessen, Bedienung mit der Tastatur automatisch |
| S23 bis S26 | geprüft | automatische Prüfungen und Probelauf an einer Kopie mit 1.525 Artikeln: nichts Geheimes ohne Haken im Text |
| S27 | teilweise geprüft | Die Wege für alte Apps sind unverändert und bestehen ihre Prüfungen; eine echte App mit 0.4.5 lief nicht gegen den neuen Server |
| S28 | geprüft | 587 Prüfungen der Oberfläche, 521 von Kern und Hülle |
| S29 | teilweise geprüft | Probelauf an einer Kopie: Alle Artikel byte-gleich, neu ist nur eine Einstellungsdatei, die der Probelauf selbst schreibt. Bilder waren nicht dabei, und die App selbst lief nicht |

Ungeprüft bleibt, was nur die laufende App zeigt: Sie wurde nicht im Vordergrund gestartet (E-165).
