# Zurück zu 0.4.9

Für den Fall, dass mit 0.5.0 etwas nicht stimmt. Beide Fassungen benutzen
dasselbe Datenformat. Zurück heißt deshalb: das Programm tauschen und den
Datenordner behalten. Eine alte Sicherung braucht es dafür nicht.

## Vor dem Umstieg auf 0.5.0

Lege die `Kaiserreich.exe` von 0.4.9 beiseite. Die vorige Datei neben der App
(`kaiserreich.exe.alt`) verschwindet beim nächsten Start, und die App stuft
sich nicht selbst zurück. Fehlt die Datei doch einmal, liegt sie auf GitHub
beim Release `v0.4.9`.

## Der gewöhnliche Weg: nur das Programm tauschen

1. Warte, bis kein KI-Auftrag mehr läuft und der Abgleich fertig ist.
2. Gehst du für immer zurück, entferne vorher in den Einstellungen den
   Schlüssel zu Claude von diesem PC. 0.4.9 kennt ihn nicht und kann ihn nicht
   entfernen.
3. Schließe die App.
4. Benenne die `kaiserreich.exe` von 0.5.0 um und lege die von 0.4.9 mit dem
   alten Namen an ihre Stelle. **Den Datenordner lässt du, wie er ist.**
5. Starte 0.4.9 und stelle unter Einstellungen › Updates „Beim Start nach
   Updates suchen“ aus. Sonst bietet die App dir 0.5.0 gleich wieder an, sobald
   es veröffentlicht ist.

Alles, was du mit 0.5.0 geschrieben hast, ist da, auch angenommene Vorschläge
der KI: Sie sind gewöhnlicher Text. Berichte, Entscheidungen und Verlauf
bleiben im Ordner `ki-verwaltung` liegen. 0.4.9 zeigt sie nicht, und mit 0.5.0
sind sie wieder da. Ein noch offener Tab der KI heißt „Unbekannte Seite“ und
lässt sich schließen. Am Server und bei den Spielern ändert
sich nichts. Leitest du von mehreren PCs aus, tausche das Programm auf allen.

## Solange 0.4.9 läuft

- **Keine Sicherung zurückspielen und nichts aus einer Datei einspielen.**
  0.4.9 löscht dabei alles, was die Datei nicht kennt, auch Berichte und
  Entscheidungen der KI. Mit dem nächsten Abgleich verschwinden sie auch auf
  den anderen PCs.
- Keinen Arbeitsbereich „ki-verwaltung“ nennen. Sonst bleibt die KI später aus.

Ist es doch passiert: Die App hat unmittelbar davor selbst gesichert („vor
einer Wiederherstellung“). Kopiere diese Datei sofort an einen anderen Ort und
spiele sie mit 0.5.0 zurück. Damit gilt wieder der ganze Stand von davor.

## Wenn die Welt beschädigt ist

Dann hilft ein Tausch des Programms nicht. Bleib bei 0.5.0 oder kehre dorthin
zurück:

1. Schließe die App auf allen anderen PCs.
2. Schließe sie auch hier und kopiere den jetzigen Datenordner an einen anderen
   Ort. Die Kopie ist nur zum Nachsehen da.
3. Starte 0.5.0 und spiele unter Einstellungen › Sicherung eine Sicherung von
   vor dem Schaden zurück. Die App sichert vorher den jetzigen Stand. Was die
   Sicherung von der KI nicht kennt, bleibt erhalten.
4. Sieh nach, ob alles stimmt, und öffne erst dann die App auf den anderen PCs.
   Der zurückgespielte Stand gilt nach dem Abgleich auf allen.

**Setze nie die Kopie eines Datenordners an die Stelle des jetzigen.** Darin
liegt auch, was dieser PC sich über den letzten Abgleich gemerkt hat. Ist das
veraltet, hält der Abgleich Altes für neu oder Neues für gelöscht. Beim
Zurückspielen in der App passiert das nicht, sie sagt dem Abgleich Bescheid.

## Der Server

Der Dienst auf dem Server bleibt, wie er ist, 0.4.9 kommt auch mit dem neueren
zurecht. Ein Snapshot des Servers wird nur nach Absprache zurückgespielt: Er
setzt auch Konten, Notizen und Stände der Spieler zurück, die seither
dazugekommen sind.
