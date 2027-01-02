# App-Bibel Kaiserreich

Stand: 02.01.2027, Version 0.6.29 (0.6.28 und 0.6.29 freigegeben, E-486). Mit 0.6.29 erscheint alles aus 0.6.28 und 0.6.29 gesammelt für alle; davor war 0.6.27 der letzte veröffentlichte Stand.

Die App-Bibel hält fest, was **jetzt gilt**. Wie es dazu kam, steht im
[Entscheidungsarchiv](entscheidungen.md): Dort hat jede Entscheidung eine
Kennung (E-001, E-002 …), ein Datum, einen Status und ihren Vorgänger.
Die App-Bibel verweist auf diese Kennungen.

Wer an der App arbeitet (Mensch oder KI), liest zuerst diese Seite, dann die
Kapitel, die der Auftrag berührt, dann die betroffenen Entscheidungen.

**Vorrang:** Was Linus im laufenden Gespräch sagt, gilt vor dieser Datei.
Eine Vorgabe wird erst durch Linus' Entscheidung verbindlich; ein Vorschlag
einer KI ist bis dahin „Offen“.

## Weitere Quellen

| Quelle | Inhalt |
|---|---|
| [Entscheidungsarchiv](entscheidungen.md) | alle Entscheidungen mit Kennung, Status und Vorgänger |
| [Datenformat](datenformat.md) | Dateien, Ordner und Felder im Datenordner |
| [Patch-Notes](patchnotes/) | was jede Version geändert hat |
| [Veröffentlichen](veroeffentlichen.md) | wie eine Version auf GitHub kommt |
| [Kanka-Prüfung](kanka-pruefung.md) | Prüflauf und Zuordnung des Kanka-Exports |
| [Server](server.md) | eigener Server: Dienst, Einrichtung, Sicherung |
| Fahrplan | Abschnitt 10 dieser Seite; Pläne und Abnahmekriterien der Schritte im Entscheidungsarchiv |
| Gesamtkonzept (Claude Doc) | das Ziel der App über alle Phasen |

## 1. Ziele

- Eine **lokale Wiki-App** für die Welt „World of Empire“, die Kanka ersetzt
  (E-001). Das Wiki liegt auf dem eigenen Rechner oder Stick und geht
  auch ganz ohne Internet. Spielerkonten, Cloud und Geräteabgleich laufen
  auf Linus' eigenem Server (Netcup); Wiki-Inhalte liegen dort nur
  verschlüsselt. Einen fremden Cloud-Dienst gibt es nicht.
- Es gibt **ein Wiki**. Novel und Nachschlagewerk sind getrennt. Pen & Paper
  ist ein eigener Arbeitsbereich, aber immer mit dem Wiki verbunden (E-020).
- Die App wächst in Phasen. Jede Phase hat Schritte; jeder Schritt braucht
  Linus' Go (E-002).

## 2. Arbeitsweise und Qualitätssicherung

Diese Regeln gelten für jeden Auftrag (E-002, E-003, E-040).

1. **Erst der Plan, dann das Go.** Vor jedem Schritt bekommt Linus den Plan:
   was gebaut wird, wie es sich bedient, die Abnahmekriterien und Fragen zur
   Ausgestaltung mit Vorschlag (E-049). Geändert wird nur, wenn Linus
   ausdrücklich Go gegeben hat. Eine Frage nach der Ursache ist kein Go zum
   Beheben.
2. **Abnahmekriterien vor dem Bau.** Vor jedem Schritt stehen die
   Abnahmekriterien fest: was am Ende nachweisbar gehen muss und welche Inhalte
   unverändert bleiben müssen. Sie stehen im Plan des Schritts und im
   Entscheidungsarchiv.
3. **Kriterien sind geschützt.** Wer baut, darf Prüfungen ergänzen, aber die
   vereinbarten Abnahmekriterien nicht abschwächen oder streichen. Eine
   Änderung daran wird begründet, alt und neu nebeneinander gezeigt und erst
   mit Linus' Freigabe wirksam.
4. **Prüfstand in jeder Meldung, getrennt angegeben:**
   - **geprüft**: mit Nachweis (Test, Probe an einer Kopie, Bild aus der
     Probeansicht);
   - **ungeprüft**: nicht ausgeführt oder nur angenommen, mit Grund;
   - **teilweise abgeschlossen**: wenn eine Anforderung offen ist; dann
     heißt der Gesamtstand nicht „fertig“;
   - **freigegeben**: erst nach Linus' Abnahme. „Geprüft“ ist noch keine
     Freigabe.
   Eine vermutete Ursache bleibt als Vermutung gekennzeichnet.
5. **Vier Prüfungen** vor der Meldung, soweit sie den Auftrag berühren:
   Vollständigkeit (jede erwartete Kennung abgeglichen, Fehlende, Doppelte
   und Unsichere getrennt), unveränderte Inhalte (Namen, Daten, Beziehungen,
   Regelwerte), tatsächliche Funktion (ganzer Ablauf, auch Rückgängig) und
   bestehende Funktionen (alle automatischen Prüfungen grün).
6. **Testdauer**: `npm run test:messen` misst sie bei jedem Lauf. Genannt
   wird sie nur, wenn sie auffällig steigt (E-147, ersetzt E-004).
7. **Ehrliche Schwächen** in jeder Schritt-Meldung: ein eigener Abschnitt
   mit Schwachstellen, fehlenden Funktionen und Grenzen des Gebauten, auch
   wenn alle Prüfungen grün sind. Jede Schwäche mit Vorschlag, ob und wann sie
   behoben wird (E-055).
8. **Echte Daten sind tabu.** Der echte Datenordner wird nie von einer KI
   beschrieben und die App nie mit ihm gestartet. Proben laufen an
   Wegwerf-Kopien; Weltdaten kommen nie ins Repo, Tests nutzen erfundene
   Daten (E-005). Der Ordner `C:\Users\linus\Desktop\Nachschlagewerk` wird nie
   bearbeitet.
9. **Hochladen** macht Linus selbst in GitHub Desktop („Push origin“). Kein
   Pull Request.
10. **Prototypen** entstehen an Kopien oder Testdaten. Jeder Versuch hält die
   Frage, die getestete Fassung und Linus' Beobachtung fest; Linus übernimmt,
   überarbeitet, stellt zurück oder verwirft (E-043).
11. **Kleine Fehler im laufenden Schritt**: Tippfehler und eindeutige kleine
   Fehler dürfen mit behoben werden; die Meldung nennt sie. Für alles, was
   man in der App sieht, und alles an Linus' Daten bleibt das Go Pflicht
   (E-146).
12. **Kein Fenster ungefragt.** Claude startet die App auf Linus' PC nur nach
   Rückfrage; Prüfungen laufen sonst im Hintergrund (E-165).
13. **Server-Updates** nur, wenn gerade kein Abgleich läuft, und nur nach
   einem automatischen Snapshot (die letzten drei bleiben stehen).
14. **Versionen und Releases**: Jeder Schritt einer Phase kann eine eigene
   Version werden (Phase 4: 0.4.2 bis 0.4.7, E-144). Das GitHub-Release legt
   Linus an, aber nicht für jede Version (E-155); Claude bereitet .exe,
   Patch-Notes und Anleitung vor und prüft das Release danach.
15. **„Kaiserreich aktuell“** (E-175, E-176): Sobald ein Release-Paket fertig ist,
   ersetzt Claude die `Kaiserreich.exe` in diesem Ordner neben
   `Wiki-App-Arbeit`, auch vor Linus' Freigabe, und vergleicht die Prüfsumme.
   Frühe Testversionen (`…-probe`) kommen nie hinein. Ist die App offen, wird nichts ersetzt und nichts beendet, sondern
   Linus bekommt Bescheid.

## 3. Gestaltung

- **Designsystem:** Farben, Schriften und Abstände stehen nur in
  `src/design/design.css`; ein Test verbietet Farbwerte anderswo (E-010).
- **Foliant:** Das Wiki hat ein festes Foliant-Aussehen in Braun und Gold.
  Es richtet sich nur nach Hell oder Dunkel, nicht nach der Fensterfarbe.
  Ausnahme: Die Seite „Einstellungen“ nimmt eine gewählte Fensterfarbe an (E-235).
  Schrift Alegreya. Bei Hell Pergament, Kopfleiste aus Holz mit Goldrahmen,
  Ornament als Trenner (E-030, E-034).
- **Tiefenwald** (E-434, 0.6.23) ist das vierte Design für die ganze App, immer
  dunkel. Eigene Stile von Bögen und Kampagnen gehen vor.
- **Weitere Designs** (E-481 bis E-483, 0.6.29) stehen mit ihm in einer Liste
  (`FARBWELTEN`). Jedes ändert nur Farben und Bilder, jede Schrift hat
  mindestens 4,5:1, das prüft `tests/farbwelten.test.ts`. Purpurne See,
  Bibliothek des Historikers und Kaens Flammen gibt erst die Spielleitung
  frei. Rabenschwarz gibt es nur mit dem Admin-Konto, und nur dort haben auch
  Kacheln, Schalter, Regler, Listen und Tabs eine eigene Form.
- **Bildmaterial** für Gestaltung entsteht bevorzugt mit DALL-E; Vorschläge
  enthalten die Prompts (E-031).
- Richtlinien: Fokusrahmen sichtbar, Fließtext mindestens 16 px, Status immer
  mit Wort, nichts scrollt seitwärts, Knopftext einzeilig.

### Leitplanken für Anpassbarkeit (E-059)

Viel Anpassbarkeit, aber die Übersicht bleibt. Jede neue Einstellung hält
diese neun Regeln ein:

1. **Ein Ort je Einstellung.** Jede Einstellung gibt es genau einmal; andere
   Stellen verweisen dorthin statt sie zu wiederholen.
2. **Geltungsbereich nennen.** Neben jeder Einstellung steht, wofür sie gilt:
   dieses Gerät, dieses Konto, dieses Wiki oder alle Spieler.
3. **Wenige, gute Vorgaben.** Wer nichts einstellt, bekommt eine gute
   Ansicht. Neue Einstellungen gibt es nur, wenn ein echter Bedarf da ist.
4. **Vorschau.** Was sichtbar wirkt, zeigt seine Wirkung, bevor es gilt.
5. **Zurücksetzen.** Jeder Bereich der Einstellungen hat „Auf Standard
   zurücksetzen“.
6. **Vorgabe und Sperre getrennt.** Die Spielleitung kann eine Vorgabe für
   Spieler setzen und sie getrennt davon sperren.
7. **Eine Sache, ein Regler.** Keine Einstellung, die zugleich zwei Dinge
   ändert; Zusammenhänge werden erklärt, nicht versteckt.
8. **Erklärt in einem Satz.** Jede Einstellung hat einen kurzen Erklärtext in
   Alltagssprache.
9. **Profile statt Kopieren.** Wer Einstellungen mitnehmen will (Stick,
   Zweit-PC), nutzt Profile mit Auswahl einzelner Bereiche (C-26).

### Bewusst nicht anpassbar (E-059)

- keine Farbe, Schrift oder Formatierung je einzelnem Wort (etwa per
  Rechtsklick);
- kein Austausch des Foliant-Aussehens (E-030, E-034);
- keine Wahl für Spieler bei Weltregeln, Kalendern und Sichtrechten; das
  entscheidet die Spielleitung;
- keine abschaltbaren Sicherheitsprüfungen: Sicherungen, Prüfungen beim
  Speichern, Admin-Schutz und Spielerfilter bleiben immer an.

## 4. Wiki-Daten

- Artikel sind Markdown mit YAML-Kopf, eine Datei je Artikel; Kennungen aus
  Kanka heißen `kanka<entity-id>` (E-011). Einzelheiten:
  [Datenformat](datenformat.md).
- Kategorien und Felder legt Linus in der App fest (`aufbau.toml`); ein
  späterer Kanka-Import ändert diesen Aufbau nicht (E-012).
- Neue Artikel starten „Nur Spielleitung“ (E-013).
- **Kanka-Import** ist wiederholbar: Neues kommt dazu, jede Änderung und
  Entfernung erscheint einzeln im Kanka-Abgleich, beide Fassungen
  nebeneinander. Je Artikel gilt eine ganze Fassung, ohne Mehrfachauswahl;
  1:1 gleiche bleiben still in der App-Fassung. Eigene Angaben der App
  überleben jede Übernahme (E-014, E-075).
- **Stammbäume** sind Artikel unter Familien › Stammbäume. Linien stehen als
  Beziehungen bei den Charakteren. Jede Person trägt das Wappen ihres Hauses,
  Eingeheiratete das ihres Geburtshauses (E-035, E-036). Personen rasten beim
  Ziehen ein; Verweis-Pfeile führen in den Baum, in dem eine Linie weitergeht
  (E-082).
- **Historikbäume** sind Artikel unter Welt-Zeit › Historikbäume: Balken auf
  einem Zeitstrahl in durchgezählten Tagen, auf den Seiten eines Buchs. Erst
  „Bearbeiten“ macht sie beweglich. Jeder Balken hat höchstens einen
  Hauptartikel aus einer beliebigen Kategorie; dessen Zeit ändert nur der Knopf
  „Artikel anpassen“ (E-163, ersetzt dazu E-082).
- **Daten von außen** (Schlagworte, Weltdaten, Familien) kommen als Datei mit
  Vorschau; erst ein Klick übernimmt, Strg+Z nimmt zurück (E-015).
- **Rückgängig** nimmt genau den eigenen Schritt zurück und lässt alles
  stehen, was danach geändert wurde. Wer einen Schritt baut, vergleicht beim
  Zurücknehmen mit dem Stand direkt nach dem Schritt, nie blind „alles wie
  vorher“ (E-071).
  Auch die Änderung selbst beginnt mit dem Stand der Datei und nicht mit der
  Anzeige. Änderungen am selben Baum oder an derselben Lese-Ecke laufen
  nacheinander (`src/lib/reihe.ts`). Aus der Anzeige kommt nur, was der Befehl
  ändert, nie die ganze Person oder der ganze Balken. Ließ sich nichts
  zurücknehmen, wirft der Schritt einen Fehler (`UNVERAENDERT`): „Rückgängig
  gemacht“ steht nur da, wenn es stimmt. Dasselbe gilt für Wiederholen.
- **Eine Anmeldung, ein Stand:** Nach Sperren, Anmelden, einer anderen Ansicht
  oder einem anderen Datenordner beginnt das Fenster leer. Was nach einer
  Anfrage in den gemeinsamen Stand schreibt, fragt vorher `dieseAnmeldung()`
  (`src/lib/anmelderunde.ts`), ob die Antwort noch gilt.
- **Kaiserle** (0.4.6): täglich ein Ort und ein Charakter mit je 5 Versuchen, für alle dasselbe, Tageswechsel um Mitternacht deutscher Zeit. Lösung wird nur, was alle sehen dürfen, 50 Wörter im Haupttext hat und in mindestens drei anderen Artikeln offen erwähnt ist; ein Haken am Artikel schließt aus. Lösung und Ergebnisse der anderen gibt es erst, wenn das eigene Rätsel beendet ist, auch für die Spielleitung (E-178, E-179). Nur der neueste Tipp ist aufgeklappt und steht oben; die Spielleitung erscheint mit ihrem Anzeigenamen (E-189).
  Seit 0.5.5 (E-250) kommen die Hinweise als vier Tipps aus dem Artikel; die
  Spielleitung liest sie ein und sieht nur Anzahlen. Tipps sind Weltdaten und
  stehen nie im Quelltext.
- **Spiele** (E-437 bis E-439, E-441, 0.6.24): Neben Kaiserle gibt es täglich
  Höher oder Tiefer und Charakterraten, jederzeit Zeitstrahl und Blindranking.
  Alle nehmen nur, was alle sehen dürfen, auch bei Länge, Erwähnungen, Jahren
  und Bildern. Lösungen gibt es erst nach dem eigenen Ende.
- **Neue Tagesspiele** (E-444 bis E-449, 0.6.25): Wiki-Wettlauf, Jahr schätzen
  und Vierergruppen, jedes mit Rangliste. Auch sie rechnen nur mit dem, was
  alle sehen dürfen. Die beiden letzten brauchen eine Rätseldatei, die die
  Spielleitung unter Einstellungen > Wiki einliest. Das Viertel bei „Schwer“
  im Charakterraten ist frei ausgelost.
- **Kampagnen und Charaktere** (E-453 bis E-456, E-462, 0.6.26): Eine Kampagne
  wird in drei Schritten abgeschlossen, auf Wunsch mit Friedhof, und lässt sich
  wieder öffnen. Ein Charakter hat eine aktive Kampagne, frühere bleiben zum
  Nachlesen. Eingefrorene Bögen rechnen nie neu; eine Kopie davon liegt im
  Baukasten. Der Lebenslauf rät nie ein Datum.
- **Profil** (E-457, 0.6.26): Siegel, Kampagnen und Spielertyp, alles
  ausblendbar. Ein vergebenes Volk steht für andere nur da, wenn sie es ohnehin
  sehen dürfen.
- **PDF** (E-458, E-459, 0.6.26): Jeder Bogen lässt sich am PC als A4-Fassung
  sichern. An einen Charakter passen fünf PDFs, Mitspieler sehen sie erst nach
  Freigabe.
- **Wunsch-Grundwerte, täglicher Wurf, Sterne** (E-460, E-461, E-463, 0.6.26).
- **Aussehen** (E-465 bis E-467, 0.6.27): Vier Arten des Hintergrunds im
  Hauptmenü, App-Design und Bogenstil an einem Ort mit Vorschau. Die
  Spielleitung gibt Hintergründe, Designs und Bogenstile je Spieler frei.
- **Profilbild und Profilseite** (E-469 bis E-472, 0.6.27): Ausschnitt und
  Rahmen gelten überall, wo das Bild steht. Auch die Spielleitung hat ein
  Profil. Sie steht nie unter den Spielern, und ihr Profil nennt nur, was sie
  ausdrücklich aussucht: Jede neue Funktion mit Spielern muss das bedenken.
- **Spieltermine** (E-468, 0.6.27): Monatsübersicht und Serien. Spieler
  bekommen fertige Abende, nie die Regel.
- **Tagebuch** (E-474, E-475, 0.6.28): Ein Buch zum Blättern mit Bänden und
  Suche. Es gehört dem Spieler, die Spielleitung liest mit, sonst bekommt es
  niemand.
- **Gesprächsfiguren** (E-476, 0.6.28) kennen auf Wunsch nur Gespieltes. Jede
  neue Quelle für Figuren muss das bedenken.
- **Präsentationen am Artikel, Sternenregen, Spieler ohne Konto löschen**
  (E-477, E-478, 0.6.28).
- **Besondere Charaktere der Spielleitung** (E-484, 0.6.29): Sie wählt jede
  Figur, auch geheime, nach einer Warnung. Zu Spielern reisen nur Name und Bild.
- **Patch-Notes** (E-485, 0.6.29) stehen vollständig im Hauptmenü, für alle.
  Darum gehört in keine etwas, das Spieler nicht wissen sollen.
- **Ranglisten** (E-440, 0.6.24) rechnet die App der Spielleitung bis gestern,
  für den Monat und gesamt. Zeit zählt nie, Blindranking hat keine.
- **Wiki-Texte** (E-251, ab 0.5.5, nur Spielleitung): Ordner neben dem
  Datenordner mit jedem Artikel als Markdown, auch Geheimes, unverschlüsselt
  und markiert. Ab Werk aus, je PC. Geheimes daraus darf nie in etwas, das
  Spieler sehen, auch nicht in Tipps für Kaiserle.
- **Einstellungen** (E-252, ab 0.5.6): neun Kategorien, vier für Spieler. Eine
  neue Karte braucht einen Eintrag in `src/lib/einstellungskarten.ts`.
- **Figuren der KI** (E-254, E-255, ab 0.5.6): eigene Figuren, Bilder und
  Sprüche sind Weltdaten und stehen nie im Quelltext, in Tests oder in einem
  Release. Tests nehmen erfundene Figuren und nie den echten Anbieter.
- **Lese-Ecke** (E-256, E-257, ab 0.5.7): Bausteine, die jeder für sich
  anordnet, auch auf der Startseite des Wikis. Die Anordnung und die
  Leseeinstellungen gehören zur Lese-Ecke und wandern mit der persönlichen
  Cloud. Ein neues Feld dort muss jedes Speichern überstehen (`weitere`).
- **Artikelsuche für KIs** (E-261, ab 0.5.8, nur Spielleitung): `suche.py` in
  „Wiki-Texte“ und „Für KI zusammenstellen“ am Artikel folgen denselben
  Regeln (`kern/src/wikitexte/`). Wer eine Seite oder das Format der Texte
  ändert, ändert beide; ein Test vergleicht sie.
- **Blickwinkel** (E-263, ab 0.5.9, nur Spielleitung): im Menü eines
  Artikels. Vier Profile sagen ihre Meinung, jedes zu seinem Gebiet. Kern:
  `kern/src/ki/blickwinkel.rs`, Probe: `src-tauri/src/kiblickwinkelprobe_tests.rs`.
- **Truhe** (E-259, ab 0.5.8): steht neben Artikeln, die kein Spieler sieht,
  und nur bei der Spielleitung.
- **KI-Export** (nur Spielleitung): Hauptartikel und Beiträge getrennt, dazu Stammbäume. Geheimes nur mit Haken und markiert (E-174, E-177).
- **Tastenkürzel:** Was einen Inhalt ändert (Speichern, Rückgängig auf einer
  Seite, Ersetzen), wirkt nur im Tab, der vorn ist, und in der geteilten
  Ansicht nur in der aktiven Hälfte (`istVorn`). Kürzel für das ganze Fenster
  wie F11 oder das Debug-Menü gelten überall (E-073).
- **Daten** stehen überall im Kalender, auch in Feldern und Kacheln, und ohne
  eigenen Kalender im Standardkalender der Wiki-Einstellungen (E-073).
- **Freie Breite zeigt mehr** (E-334, 0.6.11): Breite Seiten haben keine
  Obergrenze. Jede Seite regelt selbst, wie breit Text und Formulare werden,
  und füllt den Rest mit Spalten. Neue Seiten halten sich daran.
- **„Artikel leeren“ gilt erst mit „Fertig“** (E-339, 0.6.11), von überall.
  Der frühere Haupttext kommt beim Speichern in den Papierkorb.
- **Ein Artikel ändert sich erst mit „Fertig“** (E-330, 0.6.10): Der Editor
  sichert laufend in den Entwurf, nie in den Artikel. `wiki_entwurf_proben`
  rechnet aus, was entstünde, ohne zu schreiben.
- **Nichts wird still überschrieben**: Gespeichert wird gegen den Inhalt der
  Datei, nicht gegen ihre Uhrzeit. Ungespeichertes liegt als Rettungsentwurf
  im Datenordner, verschlüsselt wie die Welt, und verschwindet erst nach
  erfolgreichem Speichern (E-071) oder wenn du ihn verwirfst. Beim Verlassen des
  Editors und beim Schließen sichert die App den Entwurf; ungespeicherte Folien gehen
  nur nach einer Rückfrage verloren (0.4.7). Angefangene Notizen speichert sie
  ebenso still, nur „Abbrechen“ verwirft sie. Ein Rettungsentwurf, nach dem die
  App noch fragt, wird durch neue Arbeit nicht verdrängt. Der Editor schaut
  nach ihm, bevor man schreiben kann. Lässt sich seine Datei gerade nicht
  lesen, bleibt sie unberührt, und der Editor sagt es. Ist sie beschädigt,
  lässt sie sich dort beiseitelegen; gelöscht wird sie nicht.
- **Doppeltes wird gemeldet, nicht ersetzt** (0.4.9): Eine Linie im Stammbaum,
  die es schon gibt, bleibt, wie sie ist (`knuepfe_neu`); ebenso ein Ordner der
  Präsentationen und ein Jahr mit eigenem Namen im Kalender. Wer eine
  bestehende Linie nur umstellt oder löst und zurückholt, behält ihren
  Zeitraum. Einen Monat nimmt der Kalender erst nach einer Rückfrage heraus, die
  seine Feste und Jahreszeiten nennt; was dahinter liegt, rückt einen Monat vor.
- **Fenster über der Seite** nutzen `use:dialogfokus`
  (`src/design/dialogfokus.ts`): Der Fokus kommt hinein, Tab bleibt darin, und
  Esc schließt nur das oberste. Ist schon etwas eingegeben, fragt das Fenster
  vor dem Schließen nach. Eine aufgeklappte Liste darin schließt sich zuerst
  (`data-esc-selbst`).
- **Endet eine Anmeldung von außen** (Konto gesperrt, Gerät abgemeldet,
  Mindestversion), speichert die App Angefangenes still und zeigt sofort die
  Anmeldung mit dem Grund; bei der Mindestversion samt „Aktualisieren“ (0.4.9).
- **Offene Seiten zeigen den heutigen Stand.** Nach Speichern, Löschen und
  Zurückholen ruft der Code `stosseLesenAn(bereich)`; Artikel- und
  Kategorieseiten laden dann neu. Ein offener Editor hört nicht darauf, nur auf
  `stosseTextAn`, wenn sich sein eigener Text von außen ändert.
- **„Kürzlich geändert“** zählt nur Titel, Text und Beiträge (E-071).

## 5. Weltdaten

- Eigene Kalender mit 41-Tage-Monaten; Standardkalender ist der
  Augustiuskalender (E-016).
- Drei Kalender rechnen über einen gemeinsamen Tageszähler ineinander um:
  Augustiuskalender, Kalender des Makal Amenor (Epochen zu 3000 Jahren, „425
  3E“) und Kalender des Tam Tam (nach Linus' Artikel). Jedes Datum bleibt in
  seinem Kalender gespeichert; Kalender ändern nie Daten in Artikeln. Die
  Regeln der Weltkalender stehen nicht im Code, sondern in den
  Kalender-Artikeln (E-054).
- Sieben Monde, alle gemeinsam voll am 1. Xanuar 1 n.d.g.K; Radorm und Shika
  nur für die Spielleitung. Die Kalenderansicht (Jahres- und Monatsansicht)
  zeigt Vollmonde, Feste und Ereignisse, ändert aber nie eine Datei (E-056)
  und öffnet im aktuellen Monat (E-190).
  Fünf Monate je Reihe, Daten ohne Tag unter ihrem Jahr, eigene Bilder je
  Kalender und je Mond (E-058).
- Jeder Artikel trägt einen Stand (Weltjahr), etwa „1252“; abgeschlossene
  Artikel tragen das Schlagwort „abgeschlossen“ (E-037).
- **Zeitfilter vorerst abgeschaltet** (E-080): `ZEITFILTER_AN` steht im
  Kern und in der Oberfläche auf aus; der Code bleibt gepflegt.
- **Weltjahr und Stand sind zweierlei** (E-079): Der Stand sagt, wie
  aktuell ein Artikel bearbeitet ist; das Weltjahr oben ist ein Blick in
  ein Jahr der Welt. Der Zeitfilter rechnet in Tagesspannen, gilt für die
  ganze App, ändert keine Datei und lässt alles ohne Zeitangabe stehen.
  „Gegenwart“ heißt: Filter aus. `zeitlos: true` nimmt einen Artikel aus.
  Spieler wählen nur Jahre bis zur Gegenwart, ihre Sicht schneidet aber
  nichts nach Datum ab: Freigegeben ist freigegeben.
- Was Kanon ist, entscheidet Linus.

## 6. Benutzerrechte

- Bis Phase 3 gab es nur die Spielleitung (Admin) (E-021). Seit Schritt 8
  gibt es **Spielerkonten** (E-087). Seit Schritt 12 laufen Konten,
  Einladungslink, Anmeldung, das Wiki der Spieler und ihre Cloud über
  Linus' eigenen Server (E-111 ff.); das Spielerpaket bleibt der Weg ohne
  Server.
- **Begriffe** (E-086): Ein **Spieler** ist ein Konto in der Kaiserreich-App
  und regelt Freigaben und Persönliches. Ein **Spieler-Charakter** ist eine
  Kategorie im Wiki. Ein **freier Charakter** ist ein unbelegter Platz in
  einer Kampagne. Jeder Spieler hat genau ein Konto für die ganze App.
- **Hinter den Kulissen** (E-404 bis E-406, 0.6.19): Machtapparat, Tag der
  Handlung, Fälligliste, Gegner und „Meine Notizen“ einer Kampagne sieht nur
  die Spielleitung; davon reist nichts zu Spielern. Vertreter einer Fraktion
  werden einzeln nach Name, Rolle und Bild aufgedeckt. „Auf Null“ am Bogen
  drückt nur die Spielleitung.
- **Landkarte** (E-414, E-415, 0.6.20): Eine Kampagne hat höchstens eine Karte
  mit Provinzen, Besitzern, Orten und Figuren. Spieler mit Platz sehen sie im
  Reiter „Karte“ und können nichts ändern. Zu ihnen reist nur, was einzeln
  aufgedeckt ist; ein unbekannter Besitzer ist ein Fragezeichen. Grenzen kommen
  aus einer Lieferung (`karte.yaml`), dieselbe Datei steht in den
  Kampagnen-Texten.
- **Reisen** (E-418, 0.6.21): Auf der Karte rechnet die Spielleitung
  Entfernung, Reisetage und Ankunft aus. Wege, Reisearten und Zuschläge kommen
  aus einer Lieferung (`reisen.yaml`) oder werden in der App gepflegt. Spieler
  bekommen davon nichts.
- **Schutz und bedingte Wirkungen** (E-419, 0.6.21) kommen aus der Regeldatei
  und stehen am Bogen mit Herkunft. Handeinträge bleiben daneben bestehen.
- **Skills** (E-420, E-421, 0.6.21): Zu viele einer Art sind gesperrt.
  Besonderheiten dürfen Skills geben, auch durch Spieler, und zählen nicht mit.
- **Alte Zahlen und neue Wirkungen** (E-423 bis E-425, 0.6.22): An jeder
  Wirkung steht, ob sie in einer eingelesenen Zahl schon steckt. Beim
  Auffrischen aus Excel ist immer der Stand der App vorausgewählt.
- **Waffenlose Angriffe** (E-426, 0.6.22) legt jeder frei an, auch an
  Gegenständen und mit mehreren Schadensarten.
- **Spieltermine** (E-428, 0.6.22) sehen nur die beteiligten Spieler und die
  Spielleitung. Mit dem Kalender der Welt haben sie nichts zu tun.
- **Dateiordner** (E-431, 0.6.23): Ein freigegebener Ordner gibt alles darin
  frei, einzelne Dateien lassen sich zurückhalten. Spieler erfahren von
  Verborgenem auch den Namen nicht.
- **Neu in deiner Kampagne** (E-432, 0.6.23) nennt Spielern neue Quests,
  Dateien und Zusammenfassungen. Gesehenes merkt sich das Gerät.
- **Beute** (E-433, 0.6.23) verteilt die Spielleitung an die Bögen der
  Kampagne, jede Verteilung zählt genau einmal. Wer was bekam, sieht nur sie.
- **Resistenz zur Wahl** (E-430, 0.6.23) kommt aus der Regeldatei und lässt
  sich nachholen und ändern. Sind es mehrere, wird jeder Platz einzeln
  ausgesucht, und jede Möglichkeit gibt es insgesamt nur einmal.
- **Profilbild** (E-416, 0.6.20): Eigene Charaktere von Tafel und Friedhof
  stehen ohne Freigabe zur Wahl.
- **Nicht frei wählbare Völker** nennt die App Spielern in einer Kampagne nur,
  wenn sie freigegeben sind oder am eigenen Platz stehen (E-413).
- **Kampagnen sind keine Wikis.** Das Wiki „Kaiserreich“ ist die ganze Welt.
  Der **Kampagnenmanager** wird ein eigener Punkt im Hauptmenü: Er liest die
  Lore aus dem Wiki, öffnet Wikiartikel und legt Kampagnendinge in die
  Lese-Ecke. Gruppen von Spielern sind nur Namen für Freigaben und gehören
  weder zu einem Wiki noch zu einer Kampagne; die App legt keine von selbst an.
- **Spielerkonten** (E-087): Startkennwort (7 Tage, einmal), eigenes Passwort,
  Zwei-Faktor mit Rückhol-Codes, E-Mail (Reset-Mail über den Server seit Schritt 12).
  Die Spielleitung kann jedes Konto zwangsweise zurücksetzen. Der Spieler kommt
  dann mit einer neuen Einladung in denselben Ordner; mit dem alten Passwort
  bleiben Notizen und Favoriten lesbar, ohne es liegen sie verschlossen bereit
  (0.4.9). Am Konto ändern lässt sich nur etwas mit einer Anmeldung beim Server.
  War er beim Anmelden nicht erreichbar, sagt die App, wann er wieder da ist. In
  `konten.toml` stehen nie Passwörter oder Codes. Auf dem Server verschwindet
  ein Konto nur, wenn die Spielleitung es ausdrücklich löscht (0.4.9).
- **Mehrere Geräte der Spielleitung**: Ein PC, der noch nicht abgeglichen ist,
  schickt den Spielern von selbst nichts. Vor jedem Senden bekommen erst die
  eigenen Geräte, was neu ist, dann die Spieler. Nach dem Zurückspielen einer
  Sicherung gilt deren Stand auf allen Geräten (0.4.9).
- **Spielerpaket** (E-096 bis E-099): Ein Spieler bekommt nie die Welt der
  Spielleitung, sondern ein Paket mit seiner Fassung, verschlüsselt mit seinem
  Konto. Geheimes ist herausgeschnitten. Noch nicht freigegebene Bilder liegen
  je Bild verschlossen bei, eine Freigabe schickt nur den Schlüssel. Beim
  Spieler liegt alles in „Kaiserreich-Daten“ an einem Ort seiner Wahl; die App
  ist vor allem für den PC, ein Stick ist nur eine Möglichkeit. Ein neues
  Paket ersetzt das Wiki, nie seine Lese-Ecke, Notizen, Favoriten oder
  Einstellungen. Notizen sind ab Werk „Nur für mich“ und verlassen dann nie
  seinen PC.
- **Postfach und Kommentare** (E-237, E-239, E-240, ab 0.5.3): Die Spielleitung
  findet Feedback, freigegebene Notizen und Kommentare im Postfach. Einen
  Kommentar sehen andere Spieler erst nach ihrer Freigabe, und nur, wer den
  Artikel sieht. Notizen „Nur für mich“ kommen nie dorthin.
- **Videos im Hauptmenü** (E-242, E-247, ab 0.5.3): 4K, 1080p und Standbild sind
  ein Eintrag, jeder PC wählt für sich. Spieler bekommen ein Video nur, wenn die
  Spielleitung es freischaltet, und nie in 4K.
- **Lange Fassung eines Videos** (E-248, ab 0.5.4): eigener Ordner mit Film,
  Musik und Szene. Ab Werk läuft die kurze Fassung; jeder PC wählt für sich.
  Spieler laden die lange erst auf Wunsch. Der Aufbau von `szene.json` steht
  in `src/lib/szene/ablauf.ts`.
- **Anmelde-Szene** (E-088): Hinter der Anmeldung steht das Tor von
  Graugraben; es öffnet sich nach der Anmeldung. Esc überspringt, Ton ab Werk
  an und abschaltbar, Sparmodus mit Standbild. Weitere Töne kommen später.
- Freigaben: „Für alle“, „Nur Spielleitung“, und ab Schritt 9 „Nur
  Spielleitung, aber freigegeben für“ bestimmte Spieler und Gruppen (E-022,
  E-093). Eine Freigabe ändert keinen Text. Neue Artikel beginnen „Nur
  Spielleitung“. Bilder folgen ihrem Artikel.
- **Das Konto der Spielleitung** (E-090): Der Admin-Zugang hat einen
  Spielernamen und steht in der Kontenübersicht. Nur er hat Spielleitung.
- **Spieleransicht** (E-091, E-372): Die Spielleitung schaltet ihre Rechte aus
  oder sieht die App als ein Spieler oder eine Gruppe, ab 0.6.13 auch „Pen &
  Paper“. Dafür baut der Kern nach, was zu diesem Spieler reist
  (`src-tauri/src/ansicht.rs`). Das Band „Spieleransicht“
  führt mit einem Klick zurück. Solange es steht, lehnt der Kern jedes
  Schreiben ab.
- **Anmeldung zuerst** (E-092): Bei jedem Start kommt zuerst die Anmeldung,
  ein Formular für alle. Mit „Angemeldet bleiben“ genügt ein Klick; ein
  Passwort wird nie gespeichert.
- Verweise von Öffentlichem auf Geheimes zeigen Spielern Klartext ohne Link.
- **Ein Sichtfilter für alles** (E-077): Jedes Lesen eines Spielers geht
  über seine Sicht der Welt, die der Kern bildet. Was sie nicht enthält,
  verlässt den Kern nicht, gleich welche Ansicht fragt. Eine geheime Person
  fehlt im Stammbaum ganz, samt ihren Linien.
- **Pforte für Befehle** (E-077): Spieler dürfen nur die Befehle aus
  `src-tauri/src/rollen.rs` aufrufen. Jeder neue Befehl ist zuerst nur für
  die Spielleitung, bis er dort steht und über die Sicht liest.
- **Kein Hinweis auf Fehlendes:** Spieler sehen keinen Verweis auf Artikel,
  die es für sie nicht gibt, gleich ob geheim, gelöscht oder nie angelegt.
  Unter-Kategorien ohne sichtbaren Artikel nennt ihnen weder die Statistik
  noch die Startseite. Die Spielleitung sieht weiter „Artikel fehlt“.
- Das **Debug-Menü** ist nur für den Admin: Spieler sehen es weder in den
  Einstellungen noch in der Seitenleiste, und Strg+Umschalt+D tut für sie
  nichts. Gesperrt ist es auch für den Admin zu (E-051).

## 7. Medien

- Bilder liegen im Arbeitsbereich unter `medien/`, verschlüsselt, wenn die
  Verschlüsselung an ist. Die App liefert sie über ihr eigenes Protokoll und
  verkleinert sie für Listen, Kacheln und Bäume im Arbeitsspeicher (E-032).
- Präsentationen (PPTX, PDF) liegen im Arbeitsbereich; PPTX öffnen in
  DeckCraft (E-023).

## 8. KI

- KI-Arbeit ist ein Werkzeug; den Kanon entscheidet Linus.
- Vor jeder Weitergabe zeigt die App, was das Gerät verlässt.
- Eine KI-Verwaltung mit Profilen und Begrenzung gleichzeitiger Aufträge
  kommt in einer eigenen Phase (E-041). Die Reihenfolge nach Phase 3 steht
  in Abschnitt 10 (E-107).
- **Gesprächsfigur** (E-429, E-443, 0.6.22, seit 0.6.25 eine je Kampagne): Die Spielleitung liest eine eigene Figur
  aus einer Datei ein und stellt ihr in einer Kampagne Fragen. Sie liest nur
  deren Unterlagen, ins Wiki sieht sie nur auf Wunsch, und sie ändert nichts.
  Spieler sehen davon nichts. Mit der App kommt keine solche Figur.

## 9. Technische Architektur

- Tauri 2; Fachlogik im Rust-Kern `kern/`, dünne Hülle `src-tauri/`,
  Oberfläche Svelte 5 ohne SvelteKit (E-006).
- Die Oberfläche spricht nur über `src/lib/kern.ts` mit Rust.
- Version steht in `package.json` und der obersten `Cargo.toml`.
- Geschrieben wird nur über `kern/src/platte.rs`, verbunden nur über
  `src-tauri/src/verbindung.rs`. Dort sitzen die Sperren der Testversion
  (E-195); Tests achten darauf, dass niemand daran vorbeigeht. Ausnahmen sind
  der Weg zu `api.anthropic.com` (E-198) und, nur mit der erfundenen
  Probewelt, der zum Testserver (E-266).
- **Live** (E-331): `src-tauri/src/wecker.rs` hält eine Anfrage an
  `/spieler/warte/` oder `/admin/warte/` offen; beim Dienst beantwortet sie
  `dienst/src/melder.rs`. Schläft eine Schleife, dann über den Wecker.
- **Blogs direkt** (E-333): `kern/src/blogreise.rs`, beim Dienst
  `dienst/src/blogs.rs`.
- **KI** (E-198): Alles rund um Claude liegt in `kern/src/ki/`. Jeder Auftrag
  geht durch `ablauf::fuehre_aus`: zählen, Höchstpreis reservieren, senden,
  abrechnen. Der Anbieter steckt hinter `Anbieter` und lässt sich nachstellen.
  Befehle `ki_*` sind für Spieler gesperrt.
- Rust-Code ist von Hand formatiert; `cargo fmt` läuft nie über das Ganze.
- **Fehler und Diagnose** (E-051): Fehler aus Oberfläche, Kern und Abstürzen
  landen im Fehlerbericht unter `.app/`. Das Debug-Menü zeigt sie, packt einen
  Bericht als Zip ohne Geheimnisse (Schlüssel mit Passwort, Hash, Schlüssel,
  Token, Code und Ähnlichem werden entfernt; Artikeltexte kommen nie hinein)
  und prüft die Daten nur lesend (`kern/src/wiki/pruefung.rs`).

## 10. Fahrplan in Kürze

| Phase | Inhalt | Stand |
|---|---|---|
| 1 | Grundgerüst, Fenster, Sicherheit, Updates | abgenommen (0.2.0) |
| 2 | Wiki aus Kanka | abgeschlossen (0.3.0) |
| 2.5 | Nachbesserungen, Foliant, Familien | abgeschlossen (0.3.1) |
| 3 | Zeit und Geheimnisse: Weltjahr, Kalender, Stammbäume, Spielerkonten, Freigaben, Spielerpaket, Server und Cloud, Wiki-Statistiken, neuer Einrichtungsassistent | abgeschlossen, Version 0.4.0 veröffentlicht (21.12.2026); 0.4.1 Spieler-Feinschliff veröffentlicht (21.12.2026) |
| 4 | Großes Aufräumen und große Grafik-Verbesserung (Knöpfe per DALL-E, Hauptmenü-Hintergründe überarbeiten, von Linus am 20.12. bestätigt; dazu Hintergrund-Pakete für das Hauptmenü, vorgemerkt 20.12.), schrittweise Prototypen-Testansicht und Gestaltungsmenü | läuft in vier Schritten (E-144): A Bedienung 0.4.2 (freigegeben 22.12.2026), B Technik und Doppelartikel 0.4.3 (freigegeben 22.12.2026), C Grafik und neue Historikbäume 0.4.4 (freigegeben, `abnahme-0.4.4.md`), D 0.4.5 (freigegeben 22.12.2026, `abnahme-0.4.5.md`): Gestaltungsmenü, Testansicht, aufgeräumte Einstellungen, Namen kurzer Balken und Standard-Zoom je Baum, KI-Export (E-164 bis E-174); dazu 0.4.6 (freigegeben 22.12.2026, `abnahme-0.4.6.md`): Kaiserle und getrennter KI-Export (E-177 bis E-182); 0.4.7 (freigegeben 22.12.2026, `abnahme-0.4.7.md`): Fehler aus dem Prüfbericht vor Phase 5 (E-183 bis E-193) |
| 5 | KI-Verwaltung (ersetzt den Agenten-Chat, nur für den Admin) | läuft in acht Schritten, Version 0.5.0. Schritt 1 (Testversion und Testwelt, E-195) freigegeben 22.12.2026 (E-197): `abnahme-0.5.0-schritt-1.md`. Schritt 2 (Zugang zu Claude und Kosten, E-198) freigegeben 22.12.2026 (E-201): `abnahme-0.5.0-schritt-2.md`. Schritte 3 bis 7 (E-199, E-200, E-208) freigegeben 23.12.2026 (E-221): `abnahme-0.5.0-schritt-3.md` bis `-7.md`. Von Schritt 8 (Umstieg auf die echte Welt) sind die Teile A und B freigegeben, Umstieg und Veröffentlichung haben das Go (E-226). Teil D entfällt, Linus testet im laufenden Betrieb. Bauplan: `ki-bauplan.md` |
| 6 | Charakterbögen mit Spielercharakter-Friedhof und Docs/Sheets wie ArtCraft, danach das Balancing | läuft als 0.6: 0.6.0 bis 0.6.7 veröffentlicht (26.12.2026), 0.6.8 Kampagnen, 0.6.9 Sitzungen und 0.6.10 Live-Abgleich freigegeben, 0.6.11 (Platz, Aufstieg, Formeln, Runden, Korrekturen) freigegeben, 0.6.12 (Korrekturen, Level-System, Werkzeuge mit Sternkarte, Urkunde und Lederrolle) freigegeben am 27.12.2026, 0.6.13 (Friedhof, Archiv, Profile) 0.6.14 (Unterschriften, Startseite, Grenzen je Platz, Kampagne als Datei) und 0.6.15 (Profil, Freigabeseite, Korrekturen) freigegeben am 28.12.2026, 0.6.16 (Vergleiche, Absicherungen), 0.6.17 (besondere Gräber, Sternkarte, Blätter) und 0.6.18 (Abschluss) freigegeben am 28.12.2026, 0.6.19 (Machtapparat, Gegner, Vertreter, Auf Null, Regeln am Bogen, Notiz in eigenem Tab) 0.6.20 (Landkarte) und 0.6.21 (Reisen, Schutz, Korrekturen, Skills als Besonderheit) freigegeben am 30.12.2026, 0.6.22 (Kingmaker), 0.6.23 (Kampagnen, Beute, Tiefenwald) und 0.6.24 (Spiele, Ranglisten) freigegeben am 31.12.2026, 0.6.25 (neue Tagesspiele, Gesprächsfiguren), 0.6.26 (Abschluss, Lebenslauf, PDF) und 0.6.27 (Gestaltung, Profile, Terminserien) freigegeben am 01.01.2027, 0.6.28 (Tagebuch, Sternenregen, Präsentationen am Artikel) und 0.6.29 (Designs, Patch-Notes, jeder Charakter im Profil) freigegeben am 02.01.2027 |
| 7 | Pets: Rabe-Helfer, Accessoires, Skins, Erfolge, Emoji-Reaktionen | geplant |
| 8 | Öffentliche Kategorien und Spielleitung neben TTS mit SL-Assistent | geplant |
| 9 | Große Bugfix-Phase | geplant |
| 1.0.0 | Version 1.0.0 | geplant |

Danach als Updates, noch ohne Reihenfolge und teils in Phasen teilbar:
Karte und Beziehungsnetz (E-148), astronomischer Kalender mit 3D-Animationen (E-151), Handy-App, Nachschlagewerk, Novel, Bildwerkstatt,
Online-Spieltisch, Cinematic, Musik, Druck/PDF und Discord-Bot (E-107).
