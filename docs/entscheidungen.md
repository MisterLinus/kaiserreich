# Entscheidungsarchiv

Hier steht, **wie** die Vorgaben der [App-Bibel](app-bibel.md) entstanden
sind. Einträge werden nie gelöscht. Ändert sich eine Vorgabe, bekommt sie
einen neuen Eintrag, der auf den alten verweist („ersetzt E-…“); der alte
bekommt den Status „Ersetzt durch E-…“.

| Status | Bedeutung |
|---|---|
| Bestätigt | Gilt im beschriebenen Umfang. |
| Offen | Optionen dürfen ausgearbeitet werden; die Entscheidung steht aus. |
| In Erprobung | Ein Versuch ist im vereinbarten Testbereich zulässig. |
| Abgelehnt | Bleibt dokumentiert und wird bei neuen Aufträgen ausgeschlossen, bis Linus sie wieder aufgreift. |
| Ersetzt | Ein neuerer Eintrag gilt. |

Entschieden hat jeweils Linus, wenn nicht anders vermerkt. Die Liste wurde am
17.12.2026 aus Fahrplan, Datenformat und Gesprächsverlauf nachgetragen;
Einträge vor diesem Tag tragen das Datum, an dem sie fielen, soweit bekannt.

## Grundlagen

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-001 | 14.12.2026 | Bestätigt | ganze App | Eine lokale Wiki-App ersetzt Kanka. Daten liegen auf dem eigenen Rechner oder Stick. | Unabhängigkeit von Kanka. |
| E-002 | 14.12.2026 | Bestätigt | Arbeitsweise | Änderungen nur nach ausdrücklichem Go. Nach jedem Schritt eine Meldung mit Änderungen und ehrlichen Einschränkungen. | |
| E-003 | 14.12.2026 | Bestätigt | Arbeitsweise | Linus lädt selbst in GitHub Desktop hoch; Repo öffentlich, vorerst ohne Lizenz. | |
| E-004 | 14.12.2026 | Bestätigt | Arbeitsweise | Jede Meldung nennt die Testdauer aus `npm run test:messen`. | |
| E-005 | 14.12.2026 | Bestätigt | Daten | Der echte Datenordner wird von keiner KI beschrieben; Weltdaten kommen nie ins Repo; Tests mit erfundenen Daten. Der Ordner „Nachschlagewerk“ auf Linus' Desktop wird nie bearbeitet. | Schutz der echten Daten. |
| E-006 | 14.12.2026 | Bestätigt | Technik | Tauri 2, Rust-Kern, Svelte 5 ohne SvelteKit. | SvelteKit brachte für eine Desktop-App nichts und hatte gemeldete Lücken. |

## Gestaltung

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-010 | 14.12.2026 | Bestätigt | Oberfläche | Ein Designsystem: Farben und Schriften nur in `design.css`. | |
| E-030 | 16.12.2026 | Bestätigt | Wiki | Festes Foliant-Aussehen in Braun und Gold, je nach Hell oder Dunkel, unabhängig von der Fensterfarbe; freie Buchschrift (Alegreya). | Die Artikel wirkten mit Fensterfarben unpassend. |
| E-031 | 16.12.2026 | Bestätigt | Gestaltung | Für Gestaltung bevorzugt DALL-E-Artworks; Vorschläge enthalten Prompts. | Linus' Wünsche lassen sich so genauer umsetzen. |
| E-033 | 16.12.2026 | Bestätigt | Wiki | „Wiki-Start“ heißt „Dashboard“. | |
| E-034 | 17.12.2026 | Bestätigt | Wiki | DALL-E-Bilder im Foliant: Holzleiste als Kopfleiste, Ornament unter dem Titel und über dem Steckbrief, bei Hell Pergament. | |

## Wiki-Daten

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-011 | 14.12.2026 | Bestätigt | Daten | Artikel als Markdown mit YAML-Kopf; Kanka-Artikel heißen `kanka<entity-id>`. | Ein erneuter Import trifft dieselben Artikel. |
| E-012 | 15.12.2026 | Bestätigt | Kategorien | Eigene Kategorien statt der Kanka-Kategorien; der App-Aufbau gilt auch für spätere Kanka-Importe. | |
| E-013 | 16.12.2026 | Bestätigt | Schreiben | Neue Artikel starten „Nur Spielleitung“. | |
| E-014 | 15.12.2026 | Bestätigt | Kanka-Import | Wiederholbarer Import: Neues kommt dazu, jede Änderung und Entfernung erscheint einzeln zur Prüfung. | Linus schreibt weiter in Kanka. |
| E-015 | 16.12.2026 | Bestätigt | Datenübernahme | Daten von außen (Schlagworte, Weltdaten, Familien) nur mit Vorschau, Übernehmen per Klick, Strg+Z nimmt zurück. | |
| E-035 | 17.12.2026 | Bestätigt | Stammbäume | Stammbäume sind eine Unter-Kategorie der Familien mit Liste aller Bäume; die Kachel zeigt das Familienwappen. Alte Bäume löscht Linus selbst; die Familien-Datei legt Bäume fertig an. | |
| E-036 | 17.12.2026 | Bestätigt | Stammbäume | Wappen je Person oben links wie ein Siegel; Eingeheiratete tragen das Wappen des Geburtshauses; großes Wappen über dem Baum; Schalter zum Ausblenden. | |
| E-037 | 16.12.2026 | Bestätigt | Weltdaten | Weltdaten aus der ChatGPT-Auswertung einmalig einlesen: Stand je Artikel, Schlagwort „abgeschlossen“, unsichere in die Lese-Ecke „Weltdaten prüfen“. | |
| E-038 | 16.12.2026 | Bestätigt | Kürzlich geändert | Jeder Artikel erscheint nur einmal, mit seiner letzten Änderung. | |
| E-047 | 17.12.2026 | Bestätigt | Familien | Welche Fassung von Leandro (6933389 oder 9607246) gilt, entscheidet Linus von Hand. | Die Familien-Datei nennt beide. |

## Welt und Rechte

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-016 | 15.12.2026 | Bestätigt | Kalender | „Kalender der Menschheit“ heißt „Augustiuskalender“ und ist Standard. | |
| E-020 | 16.12.2026 | Bestätigt | Arbeitsbereiche | Es gibt ein Wiki. Novel und Nachschlagewerk sind getrennt; Pen & Paper ist eigen, aber mit dem Wiki verbunden. | |
| E-021 | 14.12.2026 | Bestätigt | Rechte | Bis Phase 3 nur die Spielleitung. | |
| E-022 | 16.12.2026 | Bestätigt | Rechte | Freigaben überall „Für alle“, „Nur Spielleitung“ und in Phase 3 für einzelne Spieler, mit einem Schalter. | |
| E-023 | 16.12.2026 | Bestätigt | Präsentationen | PPTX und PDF im Arbeitsbereich; Bearbeiten in DeckCraft; Verweise auch auf Textstücke. | |
| E-032 | 17.12.2026 | Bestätigt | Medien | Verkleinerte Bilder für Bäume, Kacheln und Listen mit der Rust-Bildbibliothek `image`; nur im Arbeitsspeicher. | Der Algavia-Baum hing an 88 großen Bildern. |

## Entwicklungsmanagement (Konzept vom 17.12.2026)

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-039 | 17.12.2026 | Bestätigt | Dokumentation | App-Bibel und Entscheidungsarchiv im Repo (`docs/app-bibel.md`, `docs/entscheidungen.md`), sofort. | Neue Sitzungen sollen ohne Rückfragen wissen, was gilt. |
| E-040 | 17.12.2026 | Bestätigt | Arbeitsweise | Qualitätssicherung als Regel: Abnahmekriterien vor dem Bau, für den bauenden Agenten nicht ohne Begründung und Freigabe änderbar; Meldungen trennen geprüft, ungeprüft, teilweise abgeschlossen und freigegeben. | |
| E-041 | 17.12.2026 | Bestätigt | KI | Agentenbegrenzung gehört zur KI-Verwaltung in der KI-Phase nach Phase 4. | |
| E-042 | 17.12.2026 | Bestätigt | Phase 3 | Debug-Menü als eigener Schritt in Phase 3, mit „Fehlerbericht erstellen“. Pet-Teile kommen in Phase 6. | Fehler wie der Garvius-Fall wären schneller gefunden. |
| E-043 | 17.12.2026 | Bestätigt | nach Phase 3 | Prototypen-Testansicht und Gestaltungsmenü kommen nach Phase 3 in den Fahrplan und wachsen schrittweise. | |
| E-049 | 17.12.2026 | Bestätigt | Arbeitsweise | Vor jedem Schritt wird Linus der Plan vorgestellt: was gebaut wird, wie es sich bedient, die Abnahmekriterien und Fragen zur Ausgestaltung mit Vorschlag. Gebaut wird erst nach dem Go. | „Ich möchte, dass du mir immer vor einem Schritt den aktuellen Plan für den Schritt vorstellst.“ |
| E-050 | 17.12.2026 | Bestätigt | Wiki-Daten | „Die Tiefen“ (die Dimension der Tiefenwesen) wird nie automatisch verlinkt, nur von Hand mit @. Umgesetzt über die vorhandenen Ausnahmen der Verlinkung (Seitenleiste › Verlinkung › Ausnahmen, je Schreibweise); kein Bau nötig. Bestehende Verweise prüft ein Auftrag an ChatGPT. | „Die Tiefen“ meint im Text oft Tiefsee oder Höhlen. |
| E-052 | 17.12.2026 | Bestätigt | Phase 3 | Schritt 1b „Fehler beheben“ vor Schritt 2: die drei Fehler aus Linus' Fehlerbericht (Artikel öffnen im Personenfenster, doppelte Zeichen im Stammbaum, Tastendruck ohne Taste), jeder mit einem Test, der ihn nachstellt. Der Garvius-Nachtrag ist damit aus Phase 4 vorgezogen; ersetzt E-044. Debug-Menü (E-051) von Linus freigegeben. Schritt 1b am 17.12.2026 von Linus freigegeben („Passt“). | Ganze Bäume fielen aus. |
| E-056 | 17.12.2026 | Offen | Phase 3 | Schritt 4 „Monde und Kalenderansicht“: Die Monde stehen beim Grundkalender (Augustius) und gelten für alle Kalender; alle sind am 1. Xanuar 1 n.d.g.K gemeinsam voll (Manifest damit 1248 und 1258 voll, die Angabe 1253 aus dem Tam-Tam-Artikel entfällt). Nur der Vollmond wird gezeigt, als gezeichnetes Zeichen in der Mondfarbe (keine DALL-E-Bilder). Radorm und Shika und geheime Feste und Artikel sieht nur die Spielleitung. Kalenderansicht mit Jahresansicht (Standard, je 10 Jahre nachladen) und Monatsansicht; Ereignisse (Beginn oder Ende am Tag, Daten ohne Tag unter „In diesem Monat“) lassen sich abschalten. Monatsfarben gedämpft, Augustius und Makal nach Linus' Liste, Tam Tam Rosé, Blassgrün, Sandgelb, Graublau, Gold. Feste je Kalender, Nacht des sechsten Mondes = 47. Tag des Monats des Regens (6. Geeri). Eingaben verstehen Monatsnamen; Datumsauswahl im Editor. Die Ansicht ändert keine Datei. | Linus' Antworten auf den Plan, 17.12.2026: „1. Streiche den Tam-Tam Artikel bzw 1248 &1258 gilt 2. Vollmond reicht 3. Ja (ebenso die Jahresansicht), ist aber deaktivierbar 4. Ja, ohne Geheimes und ohne Radorm und Shika 5. Ok 6. Ja … Go für 4“ |
| E-058 | 18.12.2026 | Offen | Phase 3 | Schritt 4b „Kalenderansicht nachbessern“: fünf Monate je Reihe; Mondzeichen nie größer als ihr Tagesfeld, mehrere teilen es; Artikel mit nur einem Jahr unter „In diesem Jahr“ (zehn, Rest aufklappbar), Daten ohne Tag als Zahl am kleinen Monat; „Zur Jahresansicht“ zeigt das Jahr des offenen Monats und hebt ihn hervor. Eigene Bilder je Kalender für Jahres- und Monatsseite (ohne eigenes das des Standardkalenders) und je Mond; die App schneidet Mondbilder rund aus. Die DALL-E-Bilder legt Linus selbst über „Kalender bearbeiten“ an. Die Ansicht ändert weiter keine Datei. Ersetzt in E-056 „keine DALL-E-Bilder“. | Linus' Antworten auf den Plan, 18.12.2026: „1. Je Kalender 2. Ja 3. Ok Go“ |
| E-059 | 18.12.2026 | Bestätigt | Alle | Neun Leitplanken für Anpassbarkeit und eine Liste „bewusst nicht anpassbar“ gelten ab sofort (App-Bibel, Kapitel 3). | Linus, 18.12.2026, zum ChatGPT-Prüfbericht: „Beides sofort“ |
| E-060 | 18.12.2026 | Bestätigt | Phase 3 | Vor Schritt 5 kommen drei Fehlerblöcke, jeder erst nach Plan und Go: **A** Sichern, Speichern, Rückgängig mit P-08 (Klick „Artikel öffnen“ im Stammbaum, zurück zum Ausschnitt), P-10 („inhaltlich geändert“ getrennt vom Speicherzeitpunkt), P-65 (Bildverwendungen), Z-02 (Proberücksicherung mit Vergleich) und dem Plan gegen Ruckler beim Start; **B** Kalender (mit C-27, U-05, U-10, U-12, U-15); **C** Kanka-Import mit Z-01 (Umzugsnachweis). Danach P-14: zentraler Spielerfilter im Kern. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-061 | 18.12.2026 | Bestätigt | Phase 3 | Angenommen für die geplanten Schritte: P-03 Zeitfilter mit Tagesspannen (Schritt 5), C-03 gespeicherte Suchen und C-11 Zukünftiges ausblenden oder verblassen (Schritt 5), C-04 Steckbriefgruppen je Kategorie (Schritt 7), C-12 Stammbaum-Schalter (Schritt 6), P-54 Plattformtrennung für das Handy (Schritte 8 bis 10), C-06 Vorgabe „neue Felder geheim“ (Schritt 9), C-02 Startleiste, ohne eigene Belegung die meistbesuchten Seiten (Schritt 10), P-63 einfache Druckansicht (Schritt 10 oder 11), C-08 Ordnerreihenfolge (Schritt 11), C-17 Benachrichtigungen (Schritt 12), C-14 persönliche Statistik mit Klärung, welche Statistiken Spieler nie sehen (Schritt 13), C-09 und C-10 Anzeigekalender und Kalenderdichte, C-15 Farbsehschwäche (Schritte 4 bis 13). | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-062 | 18.12.2026 | Bestätigt | später | Angenommen für spätere Phasen: C-01, C-26, C-28 und U-11 mit dem Gestaltungsmenü; Z-05 Zusammenführen von Doppelartikeln nach Phase 3, nie automatisch; Z-03 Spielerfragen, Z-04 Herkunft von Weltfakten und Z-07 offene Zusagen (nur Spielleitung) in Phase 4; C-18 KI-Profile mit Kostenlimit in der KI-Verwaltung; Z-08, Z-10, C-20, C-21 in Phase 5; Z-13 lesbare Langzeitkopie mit Druck und PDF; Z-06 über eigene Felder. C-05 und der Atlas werden bei Schritt 7 grundsätzlich besprochen. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-063 | 18.12.2026 | Bestätigt | Karte/Netz | Die 3D-Karte ist gestrichen. Stattdessen kommt eine detaillierte 2D-Weltkarte nach Art großer Strategiespiele. Reisezeiten (Z-09) kommen mit ihr. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-064 | 18.12.2026 | Bestätigt | Phase 6 | Töne im ganzen Wiki (Seitenwechsel, Klick auf Links und mehr), steuerbar per Regler oder per Häkchen je Ton, mit getrennten Lautstärken (C-23). Kommt mit den Pets. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-065 | 18.12.2026 | Bestätigt | Handy | Statt Z-12 wählt man am Handy, wie viel gespeichert wird: Alles, Alles ohne Bilder, „die 200“ (200 ausgewählte Artikel), nur ausgewählte Kategorien, nur ausgewählte Artikel oder Nichts (liest aus der Cloud, braucht Verbindung). „Die 200“ legt der Spieler einmal selbst fest. Statt eines WLAN-Schalters warnt die App, wenn ohne WLAN heruntergeladen wird. Mit C-25 in der Handy-Phase. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-066 | 18.12.2026 | Bestätigt | Spieltisch | Der Online-Spieltisch (mit C-22) kommt ganz hinten, zusammen mit Cinematic. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-067 | 18.12.2026 | Abgelehnt | – | Z-11 (Figurenwechsel): Ein Spielercharakter gehört genau einem Spieler; alles Weitere läuft von Hand in Tabletop Simulator. C-07 (Vorlagen für Notizen) wird nicht übernommen. | Linus, 18.12.2026, zum ChatGPT-Prüfbericht |
| E-068 | 18.12.2026 | Gebaut | Phase 3, Block A1 | Sicherungen halten: frühere Bildfassungen je Sicherung, Rettungskopie und Nebenordner vor jedem Zurück- und Einspielen, Fingerabdruck der Vorschau, Verschlüsselung passt sich an, Lesefehler sind Fehler, Schreibsperre beim Sichern (B-10 bis B-16, B-24, B-39, B-40). Dazu Probe-Rücksicherung (Z-02), Bildverwendungen (P-65), ruhigerer Start mit Ladebalken. | Linus, 18.12.2026, Go für Block A |
| E-069 | 18.12.2026 | Gebaut | Phase 3, Block A1 | Der Ordner der Sicherungen ist in Windows versteckt, mit Schalter, Vorgabe an. Kein Schutz, nur Ordnung. | Linus, 18.12.2026 („Ja“) |
| E-075 | 18.12.2026 | Gebaut | Phase 3, Block C | Kanka-Import abgesichert: eigene Angaben bleiben bei der Übernahme (B-05), in Kanka geheime Beziehungen werden geheim (B-06), unklare Sicht wird Spielleitung (B-37), Entscheidung über die Kennung (B-08), abgebrochener Import lässt die Liste stehen (B-36), neues Bild gleichen Namens (B-46), Ende aus anderem Kalender wird in den Kalender des Beginns umgerechnet, das Original bleibt unter herkunft (B-32), Kalenderregeln bleiben. Seite „Kanka-Abgleich“ statt Prüfliste: je Artikel eine ganze Fassung, keine Mehrfachauswahl, 1:1 gleiche Artikel bleiben still in der App-Fassung, Strg+Z nimmt die letzte Wahl zurück. Umzugsnachweis (Z-01) im Debug-Menü, als Markdown speicherbar. Unvollständiger Tausch wird beim Start gemeldet, die App fragt und tut nie selbst etwas. Kanka-Probe meldet ohne Export „übersprungen“ (U-14). | Linus, 18.12.2026 („1. Eine ganze Fassung 2. Unberührte Artikel … automatisch in der APP-Fassung bleiben. Ansonsten keine Mehrfach auswahl / Go“) |
| E-074 | 18.12.2026 | Freigegeben | Phase 3, Block B | Linus hat Block B (Kalender nachbessern) abgenommen. | Linus, 18.12.2026 („Passt soweit und freigegeben“) |
| E-073 | 18.12.2026 | Gebaut | Phase 3, Block B | Kalender nachgebessert: ein Standardkalender für alles, Kreis im Bezugstag abgelehnt, Folgenwarnung über alle Daten, Gegenwart und Feld-Zeiten geprüft statt still verworfen, Sortierung über den Tageszähler, alle Kurzanzeigen im Kalender, eigene Epochenzeichen, Würfel mit Obergrenze, Tasten nur im Tab vorn, Schriftgröße 50 bis 200 %. Antworten: Standardkalender aus den Wiki-Einstellungen; nur ein Jahr steht am Anfang des Jahres; unlesbare Feld-Zeit: nicht speichern, Zeile rot; Fensterkürzel (F11, Debug) überall, inhaltsändernde nur im Tab vorn. | Linus, 18.12.2026 („1. Ok 2. Ok 3. Ok 4. Ja / Go“) |
| E-072 | 18.12.2026 | Freigegeben | Phase 3, Schritt 4, 4b und Block A2 | Linus nimmt Schritt 4 (Monde und Kalenderansicht), 4b (Kalenderansicht nachgebessert) und Block A2 ab. Die fünf Schwächen von A2 bleiben wie vorgeschlagen. | Linus, 18.12.2026: „Wenn ja alles drei freigegeben, nun Block B“ |
| E-071 | 18.12.2026 | Gebaut | Phase 3, Block A2 | Speichern und Rückgängig ohne Verlust: Inhalt statt Uhrzeit gegen Überschreiben, eigene Inhaltszeit `inhalt_geaendert` (nur Titel, Text, Beiträge), Rettungsentwürfe verschlüsselt im Datenordner mit Vergleich, Rückgängig nimmt nur den eigenen Schritt zurück (Stammbaum, Ersetzen, Lese-Ecke, Weltdaten), Lese-Ecke speichert nacheinander, Mehrfach-Papierkorb ganz oder gar nicht, Fehlerbericht bereinigt. Rückgängig merkt sich weiter 20 Schritte je Editor. | Linus, 18.12.2026 („1. Text, Titel, Beiträge zählen 2. Ok 3. Ok 4. Ok / Go“) |
| E-070 | 18.12.2026 | Freigegeben | Phase 3, Block A1 | Linus nimmt A1 ab. Alle fünf Schwächen so hingenommen; den halben Tausch nach Absturz klärt Block C. Nach Phase 4 wird einmal komplett aufgeräumt (alte Sicherungen, Bilder, Reste). | Linus, 18.12.2026, „Freigegeben“ |
| E-057 | 17.12.2026 | Bestätigt | Phase 4 | Die App läuft in Phase 4 nur neben Tabletop Simulator und tauscht keine Daten mit ihm aus. | Linus, 17.12.2026: „Nur nebenbei laufen, Es soll nicht direkt mit TTS interagieren“ |
| E-055 | 17.12.2026 | Bestätigt | alle | Jede Schritt-Meldung hat einen Abschnitt „Ehrliche Schwächen“: Schwachstellen, fehlende Funktionen und Grenzen des Gebauten, jeweils mit Vorschlag, ob und wann sie behoben werden. Wie in Phase 2. | Linus, 17.12.2026: „In Phase 2 hattest du immer nach Schwachstellen, fehlenden Funktionen usw gesucht … Kannst du das weiter machen?“ |
| E-054 | 17.12.2026 | Bestätigt | Phase 3 | Schritt 3 „Kalender und Umrechnung“ und Schritt 3b „Lebensdaten“: Alle Kalender rechnen über einen gemeinsamen Tageszähler um; jedes Datum bleibt in seinem Kalender gespeichert und erscheint im Kalender des Artikels, sonst im Standardkalender, wahlweise in einem gewählten („Daten zeigen in“). Ein Klick auf ein Datum zeigt es in allen Kalendern mit Wochentag, Jahreszeit, Jahresname und Rhythmen. „Dritte Epoche“ wird „Kalender des Makal Amenor“ mit Epochen zu 3000 Jahren, die Epoche steht immer dabei („425 3E“), alte Daten ohne Epoche gelten als 3E. Tam Tam folgt Linus' Artikel (403 Tage, Beginn 5. Zilust, Tam Tam-N ab N+934, Tam Tam-0 = 2. bis 4. Zilust 935, 5. Zilust 935 = Tag des ersten Tam Tam), nicht dem Kanka-Export. 1. Xanuar 1 n.d.g.K = Dämontag. Makal Amenor und Tam Tam zählen nur vorwärts. Jahresrhythmen beliebig viele je Kalender; der markierte steht unter dem Namen. Alter im Steckbrief unter Volk (bei Toten beim Tod) ab einer Gegenwart in den Wiki-Einstellungen (voller Tag, anfangs das Kanka-Datum 22. Mew 1252). Tot = Status „tot“ oder Todesdatum; tote Charaktere sind in Kacheln grau. Ändert eine Kalender-Änderung die Gültigkeit von Daten, nennt die App die Artikel vorher und ändert ihre Dateien nie. Neue Kalender stehen bei den übrigen. Die Weltkalender kommen nicht in den Code, sondern per „Aus Datei übernehmen“ aus einer Kalender-Datei. Nacht des sechsten Mondes = 6. Geeri (für Schritt 4). Am 17.12.2026 von Linus freigegeben. | Linus' Antworten auf den Plan, 17.12.2026, und sein Artikel „Kalender des Tam Tam“. |
| E-053 | 17.12.2026 | Bestätigt | Phase 3 | Schritt 2 „Kleine Werkzeuge“ (Umsetzung von E-045): „In den Papierkorb“ in der Mehrfachauswahl und in Suchergebnissen, in der Lese-Ecke „Aus Ordner entfernen“; Rückfrage nennt Zahl und die ersten 10 Titel; eine Person im Papierkorb steht im Stammbaum blass mit „im Papierkorb“, nach endgültigem Löschen als Platzhalter mit Namen, Linien und Rahmen. „Artikel leeren“ im Artikelmenü und oben im Editor als kleiner Knopf, dazu „Leeren und aus Zwischenablage einfügen“. Strg+F auf der Seite: mehrere Wörter = Absätze mit allen, Anführungszeichen = genaue Wortgruppe, Wortanfang reicht, Groß/Klein egal, beim Filtern bleiben die Überschriften der Abschnitte mit Treffern. Strg+H im Editor mit Vorschau und „Alle ersetzen“, ein Strg+Z nimmt alles zurück. Nur für den Admin. Am 17.12.2026 von Linus freigegeben („passt soweit“). | Linus' Antworten auf den Plan, 17.12.2026 („Ok“ zu 1 bis 9, zu 3 der Platzhalter). |
| E-051 | 17.12.2026 | Bestätigt | Phase 3 | Debug-Menü (Umsetzung von E-042): nur für den Admin; erreichbar über Einstellungen › Debug, ganz unten in der Seitenleiste und Strg+Umschalt+D, nicht über das Esc-Menü. Fehlerbericht als Zip mit „Speichern unter“ (Desktop), Hinweis auf neue Fehler unten rechts (abschaltbar), Datenprüfung nur auf Knopfdruck und ohne Reparieren, ausführliches Protokoll je Sitzung, schlicht wie die Einstellungen. „Andocken“ wandert ab Werk auf Strg+Umschalt+A. | Linus' Antworten auf den Plan, 17.12.2026. |

## Vorgemerkt

| Kennung | Datum | Status | Geltung | Entscheidung | Begründung, Vorgänger |
|---|---|---|---|---|---|
| E-044 | 17.12.2026 | Ersetzt durch E-052 | Phase 4 | Garvius-Nachtrag: gleiche Zeichen an einer Person im Stammbaum nur einmal zeigen. | Doppelte Mitgliedschaft ließ den Algavia-Baum ausfallen. |
| E-045 | 17.12.2026 | Bestätigt | Phase 3 | Papierkorb-Knopf in der Mehrfachauswahl. | |
| E-046 | 17.12.2026 | Bestätigt | Phase 5 | Docs und Sheets wie ArtCraft (Backstory als Doc, Charakterbogen als Sheet) kommen zu den Charakterbögen. | |
| E-048 | 16.12.2026 | Ersetzt durch E-061 | nach Phase 2.5 | Wiki-Statistiken als eigener Schritt direkt nach Phase 2.5. Der Bau wartet auf Go. Stand 18.12.2026: Die Statistik ist jetzt Schritt 13 von Phase 3 (siehe E-061). | |
