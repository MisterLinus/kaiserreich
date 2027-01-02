# Datenformat (Formatversion 1)

Alle Daten von Kaiserreich liegen als normale Dateien in einem offenen Ordner.
Sie bleiben auch ohne die App lesbar. Dieses Dokument beschreibt, was wo liegt.
Die verbindliche Umsetzung samt Prüfungen steht im Ordner `kern/`.

## Wo der Datenordner liegt

1. **Stick-Modus:** Liegt neben `kaiserreich.exe` ein Ordner `Kaiserreich-Daten`,
   bleiben alle Daten dort, auch der Zwischenspeicher des Fensters. Auf dem
   fremden PC wird nichts abgelegt.
2. Ein selbst gewählter Ordner, falls einer gemerkt ist.
3. Sonst `Dokumente/Kaiserreich`.

## Aufbau

```
<Datenordner>/
  kaiserreich.toml            Erkennungsdatei des Datenordners
  einstellungen.toml          allgemeine Einstellungen: Allgemeines, Aussehen,
                              Fenster, Hauptmenü, Sicherung, Bildschirmschoner,
                              eigene Tastenkürzel
  einstellungsprofile/        bis zu fünf Speicherplätze für Einstellungen
                              (platz-1.toml bis platz-5.toml)
  schutz.toml                 Admin-Schutz, nur vorhanden, wenn ein Admin-Passwort
                              eingerichtet ist (siehe „Admin-Schutz“)
  konten.toml                 Spielerkonten und Gruppen, nur vorhanden, wenn es
                              welche gibt (siehe „Spielerkonten“); verschlüsselt,
                              wenn die Welt verschlüsselt ist
  spielerpakete/              nur bei der Spielleitung: je Konto, was sein letztes
                              Spielerpaket enthielt (siehe „Spielerpaket“)
  spielerkonto.toml           nur beim Spieler: sein eigenes Konto aus dem Paket
  spielerstand.toml           nur beim Spieler: welches Paket zuletzt kam
  neu-fuer-dich.toml          nur beim Spieler: was das letzte Paket brachte
  gesperrt/                   nur beim Spieler: noch nicht freigegebene Bilder,
                              jedes mit eigenem Schlüssel verschlossen
  sitzung.toml                zuletzt offene Tabs des Hauptfensters und die
                              gelösten Fenster mit Tabs und Platz
  hintergruende/              eigene Hintergrundbilder der App
  schriften/                  hochgeladene Schriften (TTF, OTF, WOFF, WOFF2);
                              die gewählte steht in [aussehen] eigene_schrift
  hauptmenue/                 Bilder und Videos, die das Hauptmenü zeigt, samt
                              Effektdateien (siehe „Hintergründe des Hauptmenüs“)
    hintergruende.toml        Reihenfolge, an oder aus, Markierung
  musik/hauptmenue/           Musik für das Hauptmenü; reist seit 0.4.7 mit zu
                              den Spielern
  bildschirmschoner/          eigene Bilder und Videos des Bildschirmschoners
  entwuerfe/                  ungespeicherte Stände des Editors, je Arbeitsbereich
                              und Artikel (<Bereich>/<Kennung>.json; siehe
                              „Rettungsentwürfe“)
  papierkorb/                 Gelöschtes, das zu keinem Arbeitsbereich gehört:
                              ganze Arbeitsbereiche, Hintergründe des Hauptmenüs,
                              Bilder des Bildschirmschoners
  ki-verwaltung/              Berichte, Entscheidungen und Profile der KI, nur
                              bei der Spielleitung (siehe „KI-Verwaltung“)
  World of Empire/            ein Arbeitsbereich (Welt, Kampagne, Schreibprojekt)
    arbeitsbereich.toml       Name, Art, Kennung, Formatversion und die
                              eigenen Einstellungen des Bereichs
    aufbau.toml               Kategorien, Unter-Kategorien, Felder, Stände und
                              Beziehungsarten (siehe „Aufbau eines Arbeitsbereichs“)
    artikel/                  alle Artikel als Markdown-Dateien, Unterordner frei
    medien/                   Bilder, Musik, Videos; Bilder aus Kanka unter medien/kanka/
    kanka/                    Kanka-Import (siehe „Kanka-Import“): zuordnung.toml,
                              stand.json, pruefliste.json, neu/, importbericht.md
    speicherplaetze/          bis zu fünf Speicherplätze des Arbeitsbereichs
                              (platz-1.zip bis platz-5.zip)
    papierkorb/               Gelöschtes aus diesem Arbeitsbereich
```

Ordner- und Dateinamen dienen nur dem Menschen. Die App findet alles über
Kennungen. Umbenennen und Verschieben im Explorer bricht deshalb keinen Link.
Benennt man einen Arbeitsbereich in der App um, zieht sein Ordner mit. Klappt
das einmal nicht, etwa weil Windows eine Datei darin festhält, bleibt der alte
Ordnername stehen und die App weist darauf hin.

## Hintergründe des Hauptmenüs

Die Hintergründe gehören keinem Arbeitsbereich, sondern dem ganzen
Datenordner. Sie liegen im Ordner `hauptmenue` und werden unter
Einstellungen > Hauptmenü verwaltet. Die Liste `hintergruende.toml` hält
Reihenfolge, an oder aus und eine frei gewählte Markierung fest:

```toml
formatversion = 1

[[hintergrund]]
datei = "Born to be a Hero.png"
an = true
markierung = "Born to be a Hero"
```

Dateien, die jemand von Hand in den Ordner legt, stehen hinten und sind an.
Einträge, deren Datei fehlt, werden übergangen. Der Abschnitt `[hauptmenue]`
der Einstellungen kann mit `markierung = "…"` festlegen, dass das Menü nur
Hintergründe mit dieser Markierung zeigt; leer heißt alle eingeschalteten.
Mit `zufaellig = true` mischt die App die Hintergründe einmal beim Start
und behält diese Reihenfolge bis zum nächsten Start; sonst gilt die
Reihenfolge der Liste. Das gilt auch für den Bildschirmschoner, wenn er die
Bilder des Hauptmenüs zeigt. Seit 0.5.1 sagt `musik_wiki`, ob die Musik auch
im Wiki läuft.

Heißt ein Arbeitsbereich ausgerechnet „hauptmenue“ und belegt den Ordner,
weicht die App auf `hauptmenue-hintergruende` aus.

Bis Ende 2026 lagen Hintergründe je Arbeitsbereich in
`<Arbeitsbereich>/hauptmenue/`. Findet die App dort noch Bilder oder Videos,
zieht sie sie samt Effektdatei in den gemeinsamen Ordner um. Der Name des
Bereichs wird ihre Markierung; hatte der Bereich seine Hintergründe
abgeschaltet (`menue_hintergruende = false` in `arbeitsbereich.toml`), sind sie
danach aus. Andere Dateien in dem alten Ordner bleiben liegen.

Ab 0.4.4 kann ein Video ein Standbild haben. Es liegt unter
`hauptmenue/standbilder/` und heißt wie das Video mit angehängter Bild-Endung,
etwa `Sturm.webm.png`. Der Sparmodus zeigt nur dieses Bild. Spieler bekommen es
anstelle des Videos als gewöhnliches Hintergrundbild; Videos ohne Standbild
stehen bei ihnen nicht in der Liste.

## Effekte über einem Hintergrundbild

Zu jedem Bild im Ordner `hauptmenue` des Datenordners und im Ordner
`bildschirmschoner` kann eine Effektdatei gehören. Sie liegt neben dem Bild
und heißt wie das Bild mit dem Zusatz `.effekte.toml`, zum Beispiel
`Nachtlager.png.effekte.toml`. Die App legt die Effekte live über das Bild;
das Bild selbst bleibt unverändert. Videos bekommen keine Effekte.

```toml
formatversion = 1

[[effekt]]
name = "Bodennebel"
art = "nebel"
x = 0.0          # linke obere Ecke des Feldes, in Prozent des Bildes
y = 62.0
breite = 45.0    # Größe des Feldes, in Prozent des Bildes
hoehe = 38.0
staerke = 0.18   # 0 bis 1
dauer = 60.0     # Sekunden für einen Durchlauf
alle = 0.0       # Sekunden zwischen zwei Ereignissen, 0 = läuft dauernd
streuung = 0.0   # so viele Sekunden früher oder später darf es kommen
anzahl = 0       # Teilchen, Funken, Lichter; 0 = die App wählt
farbe = "#7fb8b0"
an = true
```

Alle Orte stehen in Prozent des Bildes und passen deshalb bei jeder
Auflösung. Die Arten:

| `art` | Was man sieht |
| --- | --- |
| `nebel` | Schwaden ziehen (Richtung wählbar) oder pendeln |
| `staub` | feine Teilchen treiben, steigen oder fallen |
| `puls` | ein Licht wird heller und dunkler, mit `alle` nur ab und zu |
| `glut` | Glimmen, dazu alle `alle` Sekunden `anzahl` Funken |
| `flamme` | eine züngelnde Flamme |
| `rauch` | Rauch steigt auf (Richtung wählbar) |
| `magie` | eine Lichtkugel baut sich auf und vergeht |
| `schatten` | dunkle Schatten treiben im Feld |
| `ranken` | Schattenranken winden sich |
| `schimmer` | ein Glanz läuft eine Strecke entlang |
| `lichter` | kleine Lichter blinzeln einzeln, alle `alle` Sekunden gemeinsam |
| `lauflicht` | Punkte leuchten der Reihe nach auf |
| `blitz` | Blitz mit Nachglühen |
| `baender` | helle Bänder fließen durchs Feld |
| `wellen` | Lichter auf dem Wasser, alle `alle` Sekunden ein Ring |
| `ring` | eine Druckwelle breitet sich aus |
| `bahn` | ein einzelnes Ding treibt durchs Bild, etwa eine Feder |
| `flug` | eine Figur (Fledermaus, Vogel oder Ebenen-Bild) fliegt eine Strecke |
| `kreisflug` | eine Figur kreist im Feld |
| `glanz` | kurzes Aufblitzen, bei `anzahl = 1` genau in der Mitte des Feldes |
| `sternschnuppen` | eine Sternschnuppe oder ein Schauer aus `anzahl` |
| `kegel` | ein Lichtkegel schwenkt hin und her |
| `daemmerung` | das Feld dunkelt langsam nach |
| `windstoss` | ein Windstoß; andere Effekte können sich an ihn koppeln |
| `beben` | ein Bildteil ruckelt kurz |
| `verzerrung` | ein Bildteil wabert oder atmet |
| `wehen` | ein Bildteil weht wie Stoff, Haar oder Pflanzen im Wind |
| `schweben` | ein Bildteil hebt und senkt sich |
| `drehen` | ein Bildteil dreht sich kurz und zurück |
| `lidschlag` | ein Auge schließt sich kurz |
| `silhouette` | eine Gestalt formt sich und zerfällt |
| `ebene` | ein eigenes Bild liegt über dem Hintergrund |
| `ruhe` | ruhige Zone: Effekte im Feld laufen gedämpft |

`schimmer`, `bahn`, `flug` und `kegel` haben statt eines Feldes eine
Strecke: Sie beginnt bei `x`, `y` und endet bei `zu_x`, `zu_y`; `breite`
ist dann die Größe des Dings. Eine Bahn darf knapp außerhalb des Bildes
beginnen und enden (-20 bis 120). Beim Kegel ist der Anfang die Lichtquelle.

Alle weiteren Angaben sind freiwillig; fehlen sie, gilt das Übliche der Art:

| Feld | Bedeutung |
| --- | --- |
| `richtung` | Grad: 0 rechts, 90 abwärts, 180 links, 270 aufwärts |
| `pendeln` | `true`: Nebel pendelt statt durchzuziehen |
| `ausduennen`, `duenn_richtung` | Teilchen werden zu einer Seite hin weniger (0 bis 1, Grad) |
| `form` | `herzschlag`, `wabern`, `atmen`, `fledermaus`, `vogel`, `welle`, `bleibt` |
| `farbe2` | zweite Farbe, zu der der Effekt wechselt |
| `auf`, `halten`, `ab` | Sekunden zum Aufblenden, Halten und Abblenden eines Ereignisses |
| `wiederholen` | so oft blinkt es je Ereignis (1 bis 20) |
| `mischung` | `aufhellen`, `bildschirm`, `abdunkeln` oder `normal` |
| `ausloeser`, `kopplung` | Name eines anderen Effekts und wie dieser wirkt: `folgen` (so hell wie er), `ausloesen` (kommt nach ihm) oder `verstaerken` (wird mit ihm stärker) |
| `verzoegerung`, `verstaerkung` | Sekunden Abstand zum anderen, Stärke der Verstärkung (0 bis 5) |
| `ruhezone` | `false`: die ruhige Zone dämpft diesen Effekt nicht |
| `winkel`, `oeffnung` | Drehwinkel bei `drehen` und `kegel`, Öffnung des Kegels |
| `weite` | wie weit sich etwas bewegt, in Prozent der Bildhöhe |
| `punkte` | feste Punkte `[[x, y], …]` für `lichter` und `lauflicht`, höchstens 200 |
| `anker` | wo ein wehender oder drehender Bildteil festhängt: `links`, `rechts`, `oben`, `unten` |
| `bild` | Dateiname eines Ebenen-Bildes |

Ebenen-Bilder liegen in einem Ordner neben dem Hintergrund, der wie das Bild
mit dem Zusatz `.ebenen` heißt, zum Beispiel `Phönix.png.ebenen/Kopf.png`.
In `bild` steht nur der Dateiname. Beim Hinzufügen eines Bildes kommt dieser
Ordner mit, wenn er neben der Ursprungsdatei liegt (`Bild.png.ebenen` oder
`Bild.ebenen`).

Je Bild sind höchstens 40 Effekte möglich. Werte außerhalb ihrer Grenzen
rückt die App beim Lesen zurecht. Ist die Datei nicht lesbar oder kennt sie
eine Art nicht, zeigt die App das Bild ohne Effekte. Beim Hinzufügen eines
Bildes kommt eine Effektdatei mit, die neben der Ursprungsdatei liegt
(`Bild.png.effekte.toml` oder `Bild.effekte.toml`). Wird ein Bild
gelöscht, bleibt seine Effektdatei liegen, damit es beim Zurückholen aus dem
Papierkorb seine Effekte wieder hat.

In den Einstellungen gibt es je einen Schalter für das Hauptmenü
(`[hauptmenue] effekte`) und den Bildschirmschoner
(`[bildschirmschoner] effekte`). Im Sparmodus ruhen die Effekte immer.

## Papierkorb

Löschen verschiebt nur. Jeder Papierkorb sieht so aus:

```
papierkorb/
  <Kennung des Eintrags>/
    eintrag.toml              was es war, wie es hieß, wo es lag, wann gelöscht
    inhalt/<Name>             das Gelöschte selbst, unverändert
```

Der Papierkorb leert sich nie von selbst. Wiederherstellen legt den Inhalt an
seinen alten Platz zurück; ist der Name dort inzwischen vergeben, bekommt er
einen Zusatz wie „ (2)“. Von Hand geht es genauso: den Inhalt aus `inhalt/`
zurück an seinen Platz schieben.

- Bei Artikeln steht in `eintrag.toml` zusätzlich `artikel = "<Kennung>"`.
  So zeigen Verweise auf ihn einen Hinweis, und Stammbäume zeigen ihn blass.
  Ältere Einträge ohne diese Angabe liest die App aus der Datei selbst.
- `art = "text"` ist der frühere Text eines Artikels („Artikel leeren“):
  `inhalt/<Kennung>.md` ist die ganze Artikeldatei, wie sie vor dem Leeren
  war, `artikel` nennt den Artikel. Wiederherstellen schreibt den Haupttext
  samt Absatz-Kennungen in den Artikel zurück; Beiträge bleiben, wie sie
  jetzt sind. Steht inzwischen neuer Haupttext da, wandert der seinerseits als
  früherer Text in den Papierkorb.
- `art = "bilder"` (ab 0.4.3) sind mehrere Bilder des Medienordners in einem
  Eintrag („Doppelte Bilder“): `inhalt/bilder/<Pfad im Medienordner>`,
  `herkunft` nennt den Medienordner. Wiederherstellen legt jedes an seinen
  alten Platz und überschreibt dabei nichts.
- Wird ein Arbeitsbereich endgültig gelöscht, auch durch das Leeren des
  Papierkorbs, verschwindet in derselben Handlung `ki-verwaltung/bereiche/<Kennung>`
  (ab 0.5.0, Schritt 8). Die Rückfrage sagt es vorher. Der Ordner wandert dafür
  erst als `ki/` zum Eintrag. Er bleibt stehen, wenn sich die Kennung des
  Arbeitsbereichs nicht lesen lässt oder es ihn noch einmal gibt oder geben
  könnte, auch im Papierkorb. Ein Ordner unter `bereiche/`, zu dem es hier keinen
  Arbeitsbereich gibt, wird nie von selbst gelöscht.
- Wird ein Artikel endgültig gelöscht, der in Stammbäumen steht, wird er dort
  zum Platzhalter (`platz-<Kennung>`) mit seinem Namen, seinem Rahmen und
  seinen Linien.

## Sicherungen

Sicherungen liegen bewusst **außerhalb** des Datenordners, in einem zweiten
Ordner. Ohne eigene Wahl ist das `Dokumente/Kaiserreich-Sicherungen`, im
Stick-Modus `Kaiserreich-Sicherungen` neben der `kaiserreich.exe`.

```
<Sicherungsordner>/
  daten-<Kennung des Datenordners>/
    sicherung-20261214-150322-start.zip   Anlass: start, ende, hand oder vorher
    medien/                               Spiegel aller Bilder, Musik, Videos
    medien.toml                           Fassung (Größe und Zeit) jeder Datei in medien/
    fassungen/<Fassung>/…                 frühere Fassungen geänderter oder gelöschter Bilder
```

- Jedes Archiv enthält alle Textdateien des Datenordners (Einstellungen,
  Arbeitsbereiche, Artikel, Papierkorb-Einträge) und einen Beleg
  `sicherung.toml` mit Zeitpunkt, Anlass, Prüfsumme und der Liste der Medien.
- Bilder, Musik und Videos liegen im Unterordner `medien` nur einmal. Der
  Beleg nennt zu jedem Medium seine Fassung (`stand`, aus Größe und
  Änderungszeit). Ändert sich ein Bild oder verschwindet es, wandert die alte
  Kopie nach `fassungen/<Fassung>/`, damit ältere Sicherungen ihr eigenes Bild
  behalten. Unveränderte Bilder teilen sich alle Sicherungen weiter. Belege
  von früher ohne Fassung werden über die Größe zugeordnet. Was
  in keiner verbliebenen Sicherung mehr vorkommt, räumt die App dort von selbst
  weg, ebenso halbe Kopien einer abgebrochenen Sicherung. Ist eine Sicherung
  nicht lesbar, bleibt vorsichtshalber alles liegen.
- Nach dem Schreiben liest die App das Archiv vollständig zurück und prüft es
  (Selbsttest). Erst dann gilt die Sicherung als gelungen.
- Beim Start und beim Schließen entsteht nur dann eine neue Sicherung, wenn
  sich seit der letzten etwas geändert hat.
- Es bleiben 30 Archive (einstellbar, 5 bis 200), ältere räumt die App weg.
- Vor dem Zurückspielen und vor dem Einspielen einer Datei sichert die App
  den jetzigen Stand mit dem Anlass `vorher`, sobald im Datenordner etwas
  liegt. Die gewählte Sicherung wird dabei nie weggeräumt.
- Zurückgespielt und eingespielt wird erst in einen Nebenordner
  `.app/tausch-<Kennung>`; erst wenn alles dort liegt, werden die Dateien
  getauscht. Scheitert ein Schritt, etwa weil der Datenträger voll ist, bleibt
  der vorige Stand ganz erhalten. Vor dem ersten Schritt legt der Tausch dort
  `plan.json` ab (`neu`: was an seinen Platz kommt, `entfernen`: was
  verschwindet, seit 0.4.9 auch `vorher`: was es davon schon gab). Bricht die App mittendrin ab, liegen in `alt/` die
  verdrängten Dateien und in `neu/` die noch nicht getauschten. Beim nächsten
  Start fragt die App, ob sie zurückholen oder (nur mit Plan) zu Ende führen
  soll. Beides verschiebt nur zwischen `neu/` und `alt/` und lässt sich nach
  einem Fehler wiederholen. Beim Zurückholen verschwindet nur, was es laut
  `vorher` noch nicht gab; fehlt die Angabe, bleibt eine Datei ohne Gegenstück
  in `alt/` stehen. Nach einem gelungenen Tausch heißt der Nebenordner zuerst
  in einem Schritt `.app/erledigt-<Kennung>` und wird dann gelöscht. Geht das
  Umbenennen nicht, zeigt eine Datei `fertig` darin, dass er erledigt ist.
  Reste löscht die App später.
- Passt die Verschlüsselung einer Sicherung nicht zum Datenordner, gleicht
  die App beim Zurückspielen an: In einer verschlüsselten Welt landet nichts
  offen, ohne Verschlüsselung kommt alles offen zurück. Wird der Admin-Schutz
  entfernt, entschlüsselt die App vorher alles, was noch verschlüsselt ist.
- Lässt sich beim Sichern eine Datei nicht lesen, gilt die Sicherung als
  gescheitert.
- `versteckt = true` (Vorgabe) unter `[sicherung]` markiert den Ordner der
  Sicherungen in Windows als versteckt. `letzte_probe` hält fest, wann zuletzt
  eine Probe-Rücksicherung lief. Die Probe spielt in einen Ordner
  `.probe-<Kennung>` neben den Archiven und löscht ihn danach.
- Mit `videos = false` unter `[sicherung]` bleiben Videos draußen.
- `schutz.toml` wird mitgesichert, beim Zurückspielen aber nie überschrieben
  oder gelöscht. Nur wenn der Datenordner keinen Admin-Schutz hat, kommt sie
  aus der Sicherung zurück.
- Gesichert wird, was auf der Platte liegt. Verschlüsselte Dateien bleiben in
  der Sicherung verschlüsselt.
- Aus `ki-verwaltung/` geht beim Zurückspielen und Einspielen nichts verloren
  (ab 0.5.0, Schritt 8). Was die Sicherung nicht kennt, bleibt stehen: Berichte,
  Verlauf, Profile, Vorlagen, Bildangaben und Entscheidungen. Kennt sie eine
  Datei, gilt die der Sicherung, außer bei Entscheidungen.
- Für Entscheidungen gilt (ab 0.5.0, Schritt 5): Ist eine hier lesbar und in der
  Sicherung nicht dabei oder dort unlesbar, bleibt die hiesige. Sind beide lesbar, gilt die mit dem
  neueren `geaendert`. Ist sie hier beschädigt oder fehlt sie, kommt die aus der
  Sicherung. Fehlt hier nur der Schlüssel, bleibt die hiesige.

Ein Archiv ist eine gewöhnliche ZIP-Datei und lässt sich auch ohne die App
öffnen.

## Komplett-Export

Auf Knopfdruck packt die App den ganzen Datenordner in eine Datei
`Kaiserreich-Export-JJJJMMTT-HHMMSS.zip` in einem Ordner nach Wahl. Enthalten
ist alles außer `.app` (Zwischenspeicher der Fenster), früheren Exporten und
dem Sicherungsordner, falls dieser im Datenordner liegt. Die Dateien stehen im
Archiv so, wie sie auf der Platte liegen: verschlüsselte bleiben verschlüsselt,
`schutz.toml` ist dabei. Entpackt ergibt das Archiv wieder einen vollständigen
Datenordner. Zielordner, Zeitpunkt, Dauer und Umfang des letzten Exports stehen
unter `[export]` in `einstellungen.toml`.

Ist die Verschlüsselung an, lässt sich wahlweise **unverschlüsselt** exportieren.
Das verlangt das Admin-Passwort. Die Datei heißt dann
`Kaiserreich-Export-JJJJMMTT-HHMMSS-unverschluesselt.zip`, alle Inhalte stehen
im Klartext darin und `schutz.toml` fehlt. Auch die Archive der Speicherplätze
packt die App dafür neu, ohne Verschlüsselung. Entpackt ergibt sie einen
Datenordner ohne Admin-Schutz. Im Datenordner selbst ändert der Export nichts.
Die letzte Wahl steht als `klartext` unter `[export]`.

## Aus einer Datei einspielen

Unter „Gesichertes“ und im Einrichtungsassistenten lässt sich eine
.zip-Datei einspielen. Die App erkennt selbst, was sie vor sich hat:

- Ein **Komplett-Export** enthält `kaiserreich.toml` in der obersten Ebene
  und sonst den ganzen Datenordner.
- Eine **Sicherung** enthält zusätzlich `sicherung.toml`. Ihre Bilder, Musik
  und Videos stecken nicht in der .zip-Datei, sondern im Ordner `medien`
  daneben. Wer eine Sicherung auf ein anderes Gerät mitnimmt, nimmt deshalb
  den ganzen Ordner `daten-…` mit. Fehlt `medien`, kommen nur die Texte an,
  und die App sagt vorher und nachher, wie viele Dateien fehlen.
- Alles andere lehnt sie ab, ebenso Dateien mit einer neueren Formatversion.

Der Ablauf:

1. Die Datei wird einmal ganz gelesen und geprüft. Bis hierhin lässt sich
   abbrechen, und es wurde nichts verändert.
2. Liegen im Datenordner schon Daten, entsteht davon eine Sicherung mit dem
   Anlass „vorher“. Sie liegt im Sicherungsordner unter der **bisherigen**
   Kennung des Datenordners; die App nennt nach dem Einspielen ihren Ort.
3. Texte und Einstellungen, die es in der Datei nicht gibt, werden entfernt,
   dann wird ausgepackt. Bilder, Musik und Videos aus der Datei kommen dazu
   oder ersetzen gleichnamige; andere bleiben liegen.

Der Ordner `geraete/` und `cloud/basis.json` gehören zu diesem Gerät: Sie
sagen, was es zuletzt mit anderen gemeinsam hatte. Einspielen und Zurückspielen
packen sie nicht aus und entfernen sie auch nicht (ab 0.4.9). Siehe „Geräte der
Spielleitung“.

Danach trägt der Datenordner die Kennung aus der Datei: Es ist derselbe
Datenordner wie auf dem anderen Gerät. Was zum Gerät gehört, kommt nicht aus
der Datei: Sicherungsordner, Exportordner und die Maße des Fensters.

Der Admin-Schutz:

- Hat dieser Datenordner keinen und die Datei bringt `schutz.toml` mit, gilt
  danach der Schutz der Datei. Die App sperrt sich und verlangt das Passwort
  von dort (und die Authenticator-App von dort, falls eingerichtet).
- Hat dieser Datenordner schon einen, bleibt er. Offene Dateien werden beim
  Auspacken mit dem hiesigen Schlüssel verschlüsselt, wenn hier die
  Verschlüsselung eingeschaltet ist.
- Ist die Datei mit einem anderen Schlüssel verschlüsselt als dem hiesigen,
  wird sie abgelehnt. Dann hier zuerst Verschlüsselung und Admin-Schutz
  entfernen oder am anderen Gerät unverschlüsselt exportieren.

## Admin-Schutz

`schutz.toml` enthält, was zur Anmeldung nötig ist, aber kein Passwort und
keinen Schlüssel im Klartext:

- `formatversion`, `schluessel_id`, `verschluesselung` (an oder aus) und
  `umstellung` (wahr, solange ein Umstellen noch nicht fertig ist),
- die Kosten der Schlüsselableitung (Argon2id: Speicher, Durchläufe),
- `[passwort]`: ein zufälliges Salz und der „Tresor“. Der Tresor ist der
  Hauptschlüssel der Daten, verschlüsselt mit einem Schlüssel, der aus Passwort
  und Salz abgeleitet wird. Ein falsches Passwort öffnet den Tresor nicht.
- `[zweifaktor]` (nur mit Authenticator-App): das Geheimnis der App,
  verschlüsselt mit dem Hauptschlüssel, und der zuletzt benutzte Zeitschritt,
  damit derselbe Code nicht zweimal gilt. Verfahren: TOTP nach RFC 6238,
  SHA-1, 6 Ziffern, 30 Sekunden.
- `[[notfall]]`, zehnmal: je ein Salz und ein eigener Tresor mit demselben
  Hauptschlüssel. Ein verbrauchter Code wird aus der Datei entfernt.

- `[merken]` (nur während „Angemeldet bleiben“ läuft): eine zufällige
  `kennung` und ein `siegel`, das sie an den Hauptschlüssel bindet.

Ohne diese Datei lassen sich verschlüsselte Daten nicht mehr öffnen.

### Angemeldet bleiben

Wer bei der Anmeldung „30 Tage angemeldet bleiben“ wählt, bekommt auf diesem
PC einen Merkzettel: Hauptschlüssel, Kennung aus `[merken]` und Ablaufdatum.
Der Merkzettel liegt **nicht** im Datenordner, sondern beim Windows-Konto unter
`%APPDATA%\Kaiserreich\angemeldet\<Kennung des Datenordners>.bin`, verschlossen
mit dem Datenschutz von Windows (DPAPI). Nur dasselbe Windows-Konto auf
demselben PC kann ihn öffnen. Ein kopierter Stick oder Datenordner enthält ihn
nicht. Beim Start gilt er nur, wenn das Datum nicht abgelaufen ist und die
Kennung zu `schutz.toml` passt. Sperren von Hand löscht den Merkzettel dieses
PCs. Ein neues Passwort, eine neue Authenticator-App, das Zurücksetzen mit
Notfall-Code und der Knopf „Angemeldet bleiben beenden“ entfernen `[merken]`
aus der `schutz.toml` dieses Datenordners und machen damit seine Merkzettel
ungültig. Die Datei geht nicht mit dem Abgleich der Geräte mit: Der Knopf gilt
nur für dieses Gerät. Andere PCs mit eigenem Datenordner bleiben angemeldet, und
nur ein Stick an mehreren PCs fragt danach auch an den anderen.

### Sicherungen und Exporte eines früheren Schutzes

Verschlüsselte Sicherungen und Exporte tragen die `schluessel_id` des Schutzes,
unter dem sie entstanden sind, samt der `schutz.toml` von damals. Wird der
Schutz entfernt und später neu eingerichtet, entsteht ein neuer Hauptschlüssel.
Ältere verschlüsselte Sicherungen passen dann nicht mehr dazu. Die App
kennzeichnet sie in der Liste und spielt sie nicht zurück, solange ein anderer
Schutz eingerichtet ist. Ohne eingerichteten Schutz lassen sie sich
zurückspielen. Danach gilt wieder das Passwort von damals.

### Verschlüsselte Dateien

Ist die Verschlüsselung an, liegt jede Datei des Datenordners verschlüsselt
vor. Ausgenommen sind `kaiserreich.toml`, `schutz.toml`,
`einstellungen.toml`, `sitzung.toml`, `nutzung.toml`, `einstellungsprofile/` und
`.app/`.
Datei- und Ordnernamen bleiben lesbar. Eine verschlüsselte Datei beginnt mit
einem Kopf von 32 Byte:

```
KRVS 0x01     5 Byte   Erkennung und Version des Verfahrens
Schlüssel-ID  8 Byte   zu welchem Hauptschlüssel die Datei gehört
Nonce-Anfang 19 Byte   zufällig, je Datei neu
```

Danach folgt der Inhalt in Blöcken von 64 KiB, jeder für sich verschlüsselt
und mit einer Prüfmarke von 16 Byte versehen (XChaCha20-Poly1305). Die Nonce
eines Blocks besteht aus dem Nonce-Anfang, der Blocknummer und einer Marke für
den letzten Block. So fällt auf, wenn Blöcke vertauscht, verändert oder am Ende
abgeschnitten wurden, und Videos lassen sich ab einer beliebigen Stelle
abspielen, ohne die ganze Datei zu entschlüsseln.

## Nutzungszeit

`nutzung.toml` im Datenordner hält fest, wie lange die App geöffnet war. Alle
Zeiten sind Sekunden, Leerlauf wird nicht abgezogen.

```toml
formatversion = 1
gesamt_sekunden = 11525

[tage]
"2026-12-14" = 2700

[bereiche]
abcdefgh12345 = 7200

[[sitzungen]]
beginn = "2026-12-14T17:00:00Z"
sekunden = 1800
```

`tage` zählt nach der Uhr des Geräts, `bereiche` nach der Kennung des
Arbeitsbereichs, der gerade vorn war. Eine Sitzung reicht vom Start der App bis
zu ihrem Ende. Aufbewahrt werden die letzten 200 Sitzungen. Die App schreibt
etwa einmal je Minute. Die Datei wird nie verschlüsselt, weil die App auch
gesperrt weiterzählt. Sie ist in jeder Sicherung enthalten, löst aber allein
keine neue Sicherung aus. Wird eine Sicherung zurückgespielt, gilt auch der
Zählerstand von damals.

## Rettungsentwürfe

Was im Editor noch nicht gespeichert ist, hält die App wenige Augenblicke nach
jeder Änderung in `entwuerfe/<Bereich-Kennung>/<Artikel-Kennung>.json` fest:
den ganzen Stand des Editors als JSON, samt dem Fingerabdruck der Datei, auf
die er sich bezieht (`basis`). Ist die Verschlüsselung an, ist auch diese
Datei verschlüsselt. Sie verschwindet erst, wenn das Speichern geklappt hat
oder du den Entwurf verwirfst; scheitert das Speichern, bleibt sie. Steht
beim Öffnen noch die Frage nach einem früheren Entwurf offen, bleibt er, bis du
entschieden hast (0.4.9): Was du inzwischen schreibst, kommt in derselben Datei
unter `weitere` dazu, einer Liste von Entwürfen. Der älteste steht immer vorn,
so wie sonst der einzelne, und nach ihm wird zuerst gefragt. Von selbst räumt
die App keinen Entwurf weg, auch keinen alten. Lässt sich eine Rettungsdatei
nicht lesen oder steht darin kein Entwurf, sagt der Editor das und bietet
„Beiseitelegen“ an: Die Datei bleibt unverändert unter
`<Artikel-Kennung>.beschaedigt-<Sekunden seit 1970>.json` im selben Ordner, und
die App hält wieder neue Entwürfe fest. Passt ein
Entwurf nicht mehr zur Datei, weil sie inzwischen geändert wurde, zeigt der
Editor beide nebeneinander: „Datei behalten“, „Entwurf übernehmen“ oder „Beide
behalten“ (der Entwurf wird ein eigener Artikel mit „(Entwurf)“ im Titel).
Frühere Fassungen hielten den Entwurf im Fenster selbst fest; er zieht beim
ersten Öffnen in den Datenordner um.

## Fehlerbericht

`.app/fehlerbericht.jsonl` enthält je Zeile einen Fehler als JSON:

```json
{"zeit":"2026-12-14T17:30:00Z","version":"0.1.0","quelle":"kern","meldung":"Die Sicherung hat nicht geklappt.","details":"…","anzahl":1}
```

`quelle` ist `oberflaeche`, `kern` oder `absturz`. Tritt derselbe Fehler direkt
noch einmal auf, steigt nur `anzahl`. Aufbewahrt werden die letzten 300
Einträge. Der Bericht bleibt auf dem Gerät und wird nie von selbst übertragen.
Er ist nicht verschlüsselt und enthält Meldungen und Dateipfade, aber keine
Inhalte von Artikeln. Stürzt ein Auftrag an die KI ab, steht deshalb nur die
Stelle im Programm darin, nicht der Text des Absturzes. Gespeichert oder als Zip weitergegeben wird er bereinigt:
Was in Anführungszeichen steht (Titel, Textstücke), fällt weg; der Datenordner
heißt `<Datenordner>`, der Benutzerordner `<Benutzerordner>`, und von übrigen
vollen Pfaden bleibt nur der Dateiname. `.app/fehlerbericht-gesehen.txt` merkt sich, bis wohin
der Bericht angesehen wurde. Weil er in `.app` liegt, ist er in keiner
Sicherung und keinem Export.

## Startseite und Tastenkürzel

Unter `[allgemein]` steht außerdem `fehlerhinweis` (ab Werk `true`): ob die
App unten rechts auf neue Fehler hinweist. Der Schalter für das ausführliche
Protokoll des Debug-Menüs gilt nur für die laufende Sitzung: Nach einem
Neustart ist er wieder aus. Was das Protokoll bis dahin aufgeschrieben hat,
bleibt im Fehlerbericht stehen, mit der Quelle `protokoll`.

Unter `[allgemein]` in `einstellungen.toml` steht `startseite`: womit die
App beginnt. Möglich sind `hauptmenue` (ab Werk), `wiki`, `leseecke` und
`tabs` (die Tabs vom letzten Mal). Unter `[tastenkuerzel]` stehen nur eigene
Tasten, nach Befehl. Seiten heißen `seite:<Seite>`, etwa
`seite:suche:<Welt>`, `seite:leseecke:<Welt>`, `seite:praesentationen:<Welt>`
und `seite:stammbaeume:<Welt>`; die Stammbäume öffnen dort, wo die
Unter-Kategorie „Stammbäume“ gerade steht.

Unter `[aussehen.gestaltung]` steht das Gestaltungsmenü (0.4.5), und nur, wenn
etwas von der Vorgabe abweicht: `schriftfarbe` (`#rrggbb`), `textbreite` (rem,
0 = ganze Breite), `zeilenabstand` und `erklaertexte` (Prozent), `kontrast`,
`titelschrift_aus`, `holz_aus`, `buch_aus`, `baummuster` (0 bis 100) und
`bewegung` (`normal`, `ruhig`, `aus`).

## Spielerkonten

`konten.toml` im Datenordner hält die Spielerkonten und Gruppen (Schritt 8).
Ist die Welt verschlüsselt, ist es diese Datei auch; sie reist wie jede andere
Datei in Sicherungen und Exporte mit. Darin steht nie ein Passwort und nie ein
Code, nur verschlossene Fächer wie beim Admin-Schutz:

```toml
formatversion = 1
kosten = { ... }            # Argon2id für Passwörter
kosten_codes = { ... }      # Argon2id für Startkennwörter und Rückhol-Codes
geloeschte = ["…"]          # ab 0.4.9: endgültig gelöschte Konten, für den Server

[[gruppen]]
kennung = "…"
name = "Runde Dienstag"

[[konten]]
kennung = "…"
name = "bena"               # Spielername zum Anmelden, Groß/Klein egal
anzeigename = "Bena"
gruppen = ["…"]
email = "…"                 # nur wenn hinterlegt
gesperrt = false
geloescht = 1800000000      # nur im Papierkorb
angelegt = 1800000000
letzte_anmeldung = 1800000000
passwort = { salz = "…", tresor = "…" }      # öffnet den Kontoschlüssel
start = { fach = { … }, ablauf = 1800604800 } # Startkennwort, bis es benutzt ist
zweifaktor = { geheimnis = "…", letzter_schritt = 0 }  # mit dem Kontoschlüssel versiegelt
rueckhol = [{ salz = "…", tresor = "…" }, …]  # je Rückhol-Code ein Fach
merken = { kennung = "…", siegel = "…" }       # „Angemeldet bleiben“
```

Haben zwei Geräte der Spielleitung die Datei seit dem letzten Abgleich beide
geändert, vereint die App sie (ab 0.4.9): Alle Konten und Gruppen bleiben, nur
endgültig Gelöschtes nicht. Dafür merkt sich die Datei `geloeschte` (Konten)
und `geloeschte_gruppen`, je eine Liste von Kennungen. Eine Sperre und der
Papierkorb gelten, wenn eines der Geräte sie gesetzt hat. In einer Gruppe, die beide kennen, bleibt nur, wer
auf beiden darin ist. Im Zweifel sieht also niemand mehr als vorher, und die
Spielleitung setzt nach, was fehlt.

### Freigaben (Schritt 9)

Überall, wo `sicht` steht (Artikel, Absätze, Feldwerte, Beziehungen,
Historikzeilen, Monde, Feste, Präsentationen), gibt es neben `alle` und
`spielleiter` eine dritte Form: `sicht: { spieler: [...], gruppen: [...] }`
mit den Kennungen aus `konten.toml`. Das heißt „Nur Spielleitung, aber diese
Spieler und Gruppen sehen es trotzdem“. Eine leere Auswahl ist `spielleiter`.
In der Fassung, die ein Spieler bekommt, steht an dieser Stelle `alle`; wer
sonst noch etwas sieht, verrät die Datei nicht.

### Das Konto der Spielleitung

`konten.toml` hält `spielleitung_gruppen = ["…"]`: die Gruppen, in denen die
Spielleitung selbst steht. Ihr Spielername, Anzeigename und ihre Kennung
stehen in `schutz.toml` (`name`, `anzeigename`, `kennung`); fehlt der Name,
heißt sie `admin`. Passwort, Zwei-Faktor und Notfall-Codes bleiben, wo sie
waren.

Jedes Konto hat einen eigenen zufälligen Kontoschlüssel; ab Schritt 10 wird
damit das Spielerpaket verschlüsselt. Passwort, Startkennwort und jeder
Rückhol-Code öffnen je ein Fach mit diesem Schlüssel. Ein Zwangs-Reset der
Spielleitung erzeugt einen neuen Schlüssel und ein neues Startkennwort und
entfernt Passwort, Zwei-Faktor, Rückhol-Codes und Merkzettel. Der Merkzettel
eines Spielers liegt wie der des Admins beim Windows-Konto, als
`angemeldet/<Datenordner>-spieler.bin`.

Ab Schritt 10 hat jedes Konto zwei weitere Felder:

```toml
paket = "…"        # der Kontoschlüssel, mit dem Schlüssel der Spielleitung
                   # versiegelt; so kann sie Pakete erstellen, ohne das
                   # Passwort des Spielers zu kennen
generation = 1     # zählt jeden Zwangs-Reset; ein Paket einer älteren
                   # Generation ist nicht mehr lesbar
```

Konten aus der Zeit vor Schritt 10 haben kein `paket`. Für sie gibt es erst
nach „Passwort zurücksetzen“ ein Spielerpaket.

### Wenn sich der Kontoschlüssel ändert (ab 0.4.9)

Nach einem Zwangs-Reset kommt der Spieler mit einer neuen Einladung wieder in
seinen bisherigen Datenordner: auf der Anmeldeseite mit „Ich habe eine neue
Einladung“. Hat er sie auf einem anderen Gerät angenommen, genügt am alten PC
das neue Passwort. In beiden Fällen gleicht die App den Ordner an den neuen
Schlüssel an:

- Kennt sie den alten Schlüssel, schreibt sie Lese-Ecke, Notizen, Favoriten,
  Cloud-Stand und die übrigen eigenen Dateien mit dem neuen neu. Sie bekommt ihn
  über das alte Passwort; ist es falsch, lehnt sie ab, bevor sie den Server
  fragt, damit die Einladung gültig bleibt.
- Sonst legt sie diese Dateien beiseite, unverändert und weiter verschlossen.
  Unter „Mein Konto“ lassen sie sich später mit dem alten Passwort öffnen; dann
  werden alte und neue Notizen vereint.
- Bricht etwas mittendrin ab, macht die nächste Anmeldung weiter. Dafür stehen
  die alten Schlüssel, verschlossen mit dem neuen, in
  `cloud/alte-schluessel.json`.

```text
alte-daten/
  <Schlüsselkennung>/
    spielerkonto.toml        das frühere Konto (weitere: spielerkonto-2.toml …);
                             nur verschlossene Fächer, kein Schlüssel im Klartext
    …                        die Dateien, verschlossen, mit ihrem Pfad
  cloud/<Fassung>.json       ein Cloud-Stand, den dieses Gerät nicht öffnen
                             konnte, bevor es einen neuen hochlud
```

Nach „Passwort vergessen“ mit Rückhol-Code oder Mail bleibt der Kontoschlüssel
gleich. Auf einem neuen Gerät geht aber „Nur für mich“ aus der Cloud nicht auf:
Die App hebt die verschlossene Kopie auf und beginnt dort mit einem neuen
Schlüssel. Auch diese Kopie öffnet das alte Passwort unter „Mein Konto“.
Derselbe private Teil wird nur einmal aufgehoben.

Für „Nur für mich“ gelten beim Abgleich zwei feste Regeln:

- **Gelöscht wird nur mit Nachweis.** Der private Teil in der Cloud führt in
  `privat.folge` die Kennungen aller Fassungen, die in ihm stecken (höchstens
  500, die eigene zuletzt). Wer ihn ersetzt, ohne ihn lesen zu können, übernimmt
  dessen Kennungen nicht. Nur wenn die letzte Kennung von hier
  (`cloud/basis.json`, `folge`) darin vorkommt und der Teil sich öffnen lässt,
  gilt eine fehlende Notiz als gelöscht. Sonst wird nur vereint. Eine App bis
  0.4.8 schreibt keine Folge; ihr Stand zählt als Nachweis nur, wenn er direkt
  auf den gemeinsamen folgt und dasselbe Fach hat.
- **Das Fach in der Cloud gilt für alle.** Bei jeder Anmeldung schaut die App
  nach: Öffnet das Passwort das Fach dort, übernimmt sie es samt Schlüssel und
  vereint ihre Notizen damit. Sonst merkt sie sich in `cloud/privat.json` unter
  `ueberholt` sein Siegel und ersetzt es einmal. Ein Fach, das nicht überholt
  ist, ersetzt kein Gerät. Geht es ohne Passwort nicht auf, bleibt es liegen,
  und die eigenen Notizen „Nur für mich“ warten bis zur nächsten Anmeldung mit
  Passwort auf dem Gerät (`private_warten` in `cloud/basis.json`).

Eine Datei, die sich nicht lesen lässt, ersetzt die App nie durch eine leere.
Antwortet der Server auf die Annahme einer Einladung mit Nein oder gar nicht,
bleibt ein vorhandener Ordner, wie er war.

Die Einstellungen `[cloud]` haben dazu `aus_offen`: die Kennung des Kontos, das
die Cloud ohne Verbindung zum Server ausgeschaltet hat. Beim nächsten Kontakt
löscht die App den Stand auf dem Server und entfernt das Feld.

## Spielerpaket

Die Spielleitung erstellt je Konto eine Datei `<Anzeigename>.kaiserreich-paket`
(Schritt 10). Darin steht nur, was dieser Spieler sehen darf: Geheimes ist
herausgeschnitten, nicht versteckt. Bearbeitungsstände, nicht freigegebene
Präsentationen, die Lese-Ecke der Spielleitung und ungenutzte Bilder fehlen.

Aufbau:

```
KRPAKET\x01                 8 Zeichen Kennung
<Länge des Kopfs>           4 Byte, little endian
<Kopf als JSON>             offen lesbar: formatversion, paket (Kennung),
                            basis (Kennung des vorigen Pakets oder leer),
                            konto, name, anzeigename, erstellt, generation,
                            kontoakte (nur dieses Konto, wie in konten.toml)
<Zip, verschlüsselt>        XChaCha20-Poly1305 in Blöcken mit dem
                            Kontoschlüssel; ohne Passwort oder Startkennwort
                            nicht lesbar
```

Im Zip:

```
welten/<Ordner>/arbeitsbereich.toml
welten/<Ordner>/aufbau.toml          ohne Bearbeitungsstände
welten/<Ordner>/artikel/<Kennung>.md die Fassung des Spielers; der Dateiname
                                     ist die Kennung, damit kein Ordnername
                                     etwas verrät
welten/<Ordner>/medien/…             Bilder, Ton und Video, die ein für ihn
                                     sichtbarer Artikel nennt
welten/<Ordner>/praesentationen/<Kennung>/praesentation.toml
                                     sichtbar für alle, ohne fremde Freigaben,
                                     nur Verweise auf sichtbare Artikel
welten/<Ordner>/praesentationen/<Kennung>/praesentation.pptx|pdf
                                     PowerPoint ohne ausgeblendete Folien,
                                     Sprechernotizen, Kommentare, Vorschaubild
                                     und Links auf Geheimes (Schritt 11)
welten/<Ordner>/praesentationen/ordnung.toml
                                     nur Ordner mit sichtbaren Präsentationen
gesperrt/<Name>                      jedes andere benutzte Bild, mit eigenem
                                     Schlüssel verschlossen; der Name ist aus
                                     dem Schlüssel abgeleitet und verrät nichts
paket.toml                           welten, entfernt (Pfade, die wegfallen),
                                     freigaben (Bild und Schlüssel)
```

Das erste Paket ist ganz. Jedes weitere enthält nur, was sich für diesen
Spieler geändert hat (`basis` nennt das Paket davor). Wird ein verschlossenes
Bild für ihn sichtbar und ist es unverändert, kommt nur sein Schlüssel mit
(`freigaben`). Ab Schritt 12 kann der Vermittlungsdienst solche Schlüssel
sofort schicken. Nach einem Zwangs-Reset kommt wieder ein ganzes Paket.

Bei der Spielleitung hält `spielerpakete/<Konto>.toml`, was zuletzt verschickt
wurde (`paket`, `erstellt`, `generation`, je Datei ein Fingerabdruck,
`gesperrt`). `spielerpakete/bildschluessel.toml` hält die Schlüssel der
verschlossenen Bilder. Beides ist verschlüsselt wie die Welt.

Verweise auf Artikel, die der Spieler nicht sieht, stehen nicht im Paket. Ob
es den Artikel nicht gibt, ob er im Papierkorb liegt oder geheim ist, macht
seit 0.4.9 keinen Unterschied: Feldwerte, Beziehungen, Balken im
Historikbaum und Personen im Stammbaum fehlen, Verweise im Text sind
gewöhnlicher Text. Auch Unter-Kategorien ohne einen Artikel für ihn fehlen im
Aufbau und bei den Plätzen der Startseite.

Nach einem ganzen Paket und nach jedem Abgleich über den Server liegt in den
Ordnern `artikel/`, `medien/` und `praesentationen/` seiner Welten genau das,
was dazugehört; alles andere darin wird entfernt. Eigenes, etwa `lese-ecke/`,
rührt die App dabei nicht an.

Beim Spieler entsteht beim ersten Start am gewählten Ort der Ordner
`Kaiserreich-Daten`. Alles darin ist mit seinem Kontoschlüssel verschlüsselt;
nur `spielerkonto.toml` bleibt offen, damit er sich anmelden kann. Ein neues
Paket ersetzt das Wiki, nie `lese-ecke/` oder die Einstellungen.
`neu-fuer-dich.toml` nennt die Artikel, deren sichtbarer Inhalt neu oder
anders ist, auch die zum ersten Mal freigegebenen.

## Updates

Unter `[updates]` in `einstellungen.toml` steht `beim_start` (ab Werk wahr):
ob die App beim Start bei GitHub nachsieht. Sonst speichert ein Update nichts
im Datenordner. Vor jedem Update entsteht eine Sicherung mit dem Kürzel
`update` im Dateinamen. Wie eine neue Version veröffentlicht wird, steht in
`docs/veroeffentlichen.md`.

Nach einem Update liegen die Patch-Notes der eingespielten Version unter
`.app/neuigkeiten.json` (`version`, `name`, `notizen`,
`veroeffentlicht`). Die App zeigt sie nur, solange `version` zur laufenden
Version passt. Die Datei gehört wie alles unter `.app` nicht in Sicherungen
und Exporte.

## Speicherplätze

- **Einstellungen:** `einstellungsprofile/platz-N.toml`, eine Kopie der
  Einstellungen samt Name und Zeitpunkt. Beim Laden lassen sich seit 0.4.5
  einzelne Bereiche wählen; der Rest bleibt, wie er ist.
- **Arbeitsbereich:** `<Arbeitsbereich>/speicherplaetze/platz-N.zip` mit allen
  Textdateien des Arbeitsbereichs und einem Beleg `speicherplatz.toml`. Medien
  sind nicht enthalten. Beim Laden behält der Arbeitsbereich Name und Kennung.
  Die Dateien liegen im Archiv so, wie sie auf der Platte lagen, also bei
  eingeschalteter Verschlüsselung verschlüsselt. Wird die Verschlüsselung
  ausgeschaltet oder der Admin-Schutz entfernt, packt die App jedes Archiv neu,
  auch im Papierkorb: erst als Datei daneben, dann in einem Schritt an seinen
  Platz. Vor dem Laden prüft sie jede Datei im Archiv. Lässt sich eine nicht
  lesen, sagt sie das und ändert nichts. Geladen wird über denselben
  Nebenordner wie beim Zurückspielen, ganz oder gar nicht. Einen Platz, dessen
  Schlüssel es nicht mehr gibt, zeigt sie mit Namen und Hinweis; laden lässt er
  sich nicht.

## Die zwei Grundpfeiler

Diese beiden Dinge ändern sich nie mehr, weil alle Verlinkungen daran hängen.

- **Kennung** eines Artikels (auch Arbeitsbereich, Konto, Gruppe): 8 bis 26
  Zeichen aus Ziffern und Kleinbuchstaben, zum Beispiel `v84k33b3q6e8y`. Neue
  Kennungen sind 13 zufällige Zeichen. Sie entstehen ohne Zähler, damit Stick,
  Heim-PC und Spieler unabhängig voneinander Artikel anlegen können.
- **Absatz-ID:** 4 bis 12 Zeichen derselben Art, eindeutig innerhalb eines
  Artikels. Sie steht als unsichtbarer Kommentar in der Zeile vor dem Absatz.

## Ein Artikel

```markdown
---
kaiserreich: 1
id: kanka7038164
titel: Abel Vollach
typ: lebewesen
unter: NPC
sicht: alle
stand: Altstand
tags: [Märtyrer]
namen: [Der Bußprediger]          # weitere Namen; Suche und Auto-Verlinkung erkennen sie
schlagworte: [Kirche, Buße]       # schlägt ein Skript beim Speichern vor
schlagworte_fest: true            # nur wenn von Hand festgeschrieben
fliesstext: true                  # ein einziger Absatz, Zeilen enden darin mit „\“ (0.6.5)
mitglieder_verbergen: true        # Familien, Organisationen: Mitglieder unten ausblenden
zeitlos: true                     # gilt in jedem Weltjahr, der Zeitfilter lässt den Artikel ganz in Ruhe
bild: kanka/1f2e3d4c-0000-4000-8000-123456789abc.png
zeit: { von: 1186, bis: 1215-07-34 }
felder:
  geschlecht: Männlich
  titel:
    - wert: Herr von Süßwäldchen
      zeit: { von: 1202, bis: 1211 }
    - wert: Heimlicher Spion
      sicht: spielleiter
  mitgliedschaft:
    - wert: k7m2q9x4p1z0a
      rolle: Kundschafter
beziehungen:
  - { art: eltern, ziel: r5t8w2c6v9b3n }
  - { art: eigenes, name: Schwurbruder, ziel: h4j7k1m5n8p2q }
absaetze:
  geheim1: { sicht: spielleiter }
  runde01: { sicht: { spieler: [k3m8…], gruppen: [g7q2…] } }   # geheim, aber für diese Spieler und Gruppen freigegeben
  krieg11: { zeit: { von: 1211-03-05 } }
  chron01: { beitrag: true }
herkunft:
  kanka: { entity: 7038164 }
erstellt: 2024-12-16T20:40:35Z
geaendert: 2024-12-16T21:02:58Z
inhalt_geaendert: 2024-12-16T21:02:58Z
---

<!--^leben01-->
Abel Vollach wurde im Jahr **1186** geboren.

<!--^geheim1-->
In Wahrheit arbeitete er für die Marquise.
```

| Angabe | Bedeutung |
| --- | --- |
| `kaiserreich` | Formatversion der Datei |
| `id` | feste Kennung |
| `titel`, `typ` | Anzeigename und Kategorie (Kennung aus dem Aufbau); frei wählbar |
| `unter` | Unter-Kategorie innerhalb der Kategorie |
| `sicht` | Geheimnisstufe: `alle`, `spielleiter` oder `{ spieler: [...], gruppen: [...] }`. Fehlt sie, gilt `spielleiter` |
| `stand` | Bearbeitungsstand, frei |
| `uebergeordnet` | Kennung des übergeordneten Artikels |
| `bild`, `kopfbild` | Hauptbild und breites Kopfbild, als Pfad im Ordner `medien` des Arbeitsbereichs |
| `ehemalig` | seit 0.4.8: vergangene Mitgliedschaften, je Eintrag `feld`, `wert` und wenn vorhanden `rolle`, `zeit` und `sicht`. Kommt der Wert im Feld mehrfach vor, nennt `stelle` die Nummer ab 0 und die Anzahl. Ist die Zuordnung nach einer Änderung in einer älteren App nicht mehr eindeutig, fällt der Haken weg. Steht im Kopf statt an der Angabe, damit 0.4.7 und älter den Haken beim Speichern nicht verlieren. Wird beim Schreiben aus den Angaben erzeugt; Spieler bekommen nur, was zu ihren sichtbaren Angaben gehört |
| `bildmitte` | Bildausschnitt für Kacheln und runde Bilder: `{ x: 40, y: 20 }` in Prozent von links und oben, seit 0.4.8 dazu `zoom` von 1 bis 4 (fehlt er, gilt 1). Bleibt bei einem erneuten Kanka-Import erhalten. Die Form des Rahmens steht nicht im Artikel: Die App liest Breite und Höhe aus dem Kopf der Bilddatei. Unterscheiden sie sich um höchstens 5 %, ist der Rahmen im Steckbrief quadratisch, sonst 4 zu 5 |
| `zeit` | wann es den Gegenstand in der Welt gibt: `von`, `bis`, wahlweise `kalender`. Ein Datum ist `Jahr-Monat-Tag`, `Jahr-Monat` oder `Jahr`; ein Jahr vor der Zeitenwende ist negativ, ein Jahr 0 gibt es dort nicht. In einem Kalender mit Epochen steht die Epoche dahinter: `425-03-22 3E`. Fehlt sie, gilt die Epoche, die der Kalender dafür nennt |
| `kalender` | nur bei Kalender-Artikeln: die Regeln des Kalenders (siehe „Kalender“). Fehlen sie, gelten die Kanka-Daten unter `herkunft` |
| `felder` | frei definierbare Angaben. Schlichter Wert oder Liste von Angaben mit eigener `zeit`, `sicht` und `rolle` |
| `beziehungen` | Verbindungen zu anderen Artikeln: `art` (aus dem Aufbau), `ziel` (Kennung), wahlweise `name`, `zeit`, `sicht` |
| `frueher` | ab 0.4.3: Artikel, die in diesem aufgegangen sind, je mit `kennung`, `titel` und wahlweise `sicht`. Wer noch die alte Kennung nennt, landet hier. `sicht` steht da, wenn der andere geheimer war; ohne diese Rechte bleibt der Eintrag verborgen |
| `absaetze` | Geheimnisstufe und Gültigkeit einzelner Absätze, nach Absatz-ID. `beitrag: true` lässt hier einen Beitrag beginnen (etwa aus Kanka); er reicht bis zum nächsten Beitrag oder zur nächsten Überschrift derselben oder einer höheren Ebene und steht beim Lesen eingeklappt in einem Kasten |
| `stand`, `schlagworte` beim Einlesen der Weltdaten | Das Weltdatum wird zum `stand`; abgeschlossene Artikel bekommen das Schlagwort `abgeschlossen` und `schlagworte_fest: true`. Der Änderungszeitpunkt bleibt |
| `karten` | Kennungen der Karten, die unter dem Artikel stehen. Fehlt die Angabe, gelten die Karten aus Kanka (über die Ort-Nummer). Sie steht erst da, wenn im Editor Karten verknüpft oder gelöst wurden |
| `herkunft` | woher der Artikel stammt, etwa Kanka-Nummern |
| `geaendert` | wann die Datei zuletzt geschrieben wurde, gleich aus welchem Grund |
| `inhalt_geaendert` | wann sich zuletzt Titel, Text oder Beiträge geändert haben. Danach richten sich „Kürzlich geändert“ und die Sortierung nach Änderung; Stammbaum, Steckbrief, Bild oder Kalenderregeln ändern ihn nicht. Fehlt er, gilt `geaendert`. Schreibt ein Werkzeug den Artikel zum ersten Mal ohne Inhaltsänderung, übernimmt es den bisherigen `geaendert` hierher |
| alles andere | bleibt beim Speichern unverändert erhalten |

**Wiki-Einstellungen** stehen je Arbeitsbereich unter `[einstellungen.wiki]` in
`arbeitsbereich.toml`:

```toml
[einstellungen.wiki]
schriftgrad = 100        # Schriftgröße der Artikel in Prozent, 50 bis 200
je_seite = 15            # Kacheln je Seite: 15, 25, 50, 100, 200 oder 0 für alle
sortierung = "name"      # name, name_absteigend, geaendert oder beginn
ausgeblendet = []        # Kennungen der Kategorien, die in der Seitenleiste fehlen
unterkategorien = true   # aus: über den Kacheln steht kein Verzeichnis der Unter-Kategorien
standardkalender = "kanka123"  # wahlweise; fehlt er, gilt der meistgenutzte Kalender
anzeigekalender = "kanka456"   # wahlweise: Daten erscheinen in diesem Kalender statt in dem des Artikels
gegenwart = "1252-03-22"       # wahlweise: der heutige Tag im Standardkalender, für das Alter; fehlt er, gilt das Kanka-Datum.
                               # Spieler bekommen beides immer ausgeschrieben, sofern sie den Kalender sehen (0.4.7)
initialen = true         # Zierbuchstabe am Anfang langer Artikel
steckbrief_im_lesemodus = false  # Bild und Steckbrief auch im Lesemodus zeigen
allgemein_offen = false  # „Allgemein“ in der Seitenleiste aufgeklappt
offen = ["lebewesen"]    # aufgeklappte Kategorien in der Seitenleiste

[[einstellungen.wiki.zufall]]   # bis zu fünf Quellen für das Dashboard
kategorie = "lebewesen"
unter = "NPC"                   # wahlweise
frage = "Wer sitzt heute in der Taverne?"   # wahlweise eigene Überschrift, bis 80 Zeichen
```

**Weltdaten** sind Jahr, Monat und Tag als Zahlen, weil die Welt eigene
Kalender hat: `1215`, `1215-07` oder `1215-07-34`. Gelesen wird auch `34.7.1215`,
und mit Zeitrechnung `200 v.d.g.K` (das Jahr -200) oder `1215 n.d.g.K`.
Steht bei einer Zeit kein `kalender`, gilt der Standardkalender aus den
Wiki-Einstellungen, beim Lesen, Prüfen, Anzeigen und Speichern gleich. Nach
Weltdatum geordnet wird über den gemeinsamen Tageszähler der Kalender; ein
Datum nur mit Jahr zählt ab dem ersten Tag seines Jahres.

**Bilder im Text** stehen als `![Beschreibung](bilder/name.png)`. Der Editor legt
eingefügte, hineingezogene und gewählte Bilder im Ordner `medien/bilder` des
Arbeitsbereichs ab, mit Bindestrichen statt Leerzeichen im Namen.

**Bearbeiten in der App**: Der Editor speichert zwei Sekunden nach der letzten
Änderung. Hat sich die Datei seit dem Öffnen von außen geändert, wird nicht
überschrieben; die App fragt dann. Ändern sich Titel, Kategorie oder
Unter-Kategorie, zieht die Datei nach `<Kategorie>/<Unter-Kategorie>/<Titel>.md`
um; die Kennung bleibt. Gelöschte Artikel liegen im Papierkorb des Arbeitsbereichs.

**Verweise** auf andere Artikel sind gewöhnliche Markdown-Links mit der
Kennung des Ziels: `[des Kaiserreiches](artikel:kanka1234567)`. Der
Anzeigetext ist frei; das Ziel bleibt dasselbe, auch wenn der Zielartikel
umbenannt wird.

**Absätze** sind durch Leerzeilen getrennte Blöcke: Text, Überschrift, Liste,
Tabelle oder Codeblock. Fehlt eine Absatz-ID, vergibt die App sie beim
nächsten Speichern. Ein Codeblock reicht bis zu seinem Ende (```` ``` ````),
auch über Leerzeilen hinweg. Fehlt das Ende, hört er seit 0.4.9 vor dem
nächsten Absatz auf, den der Kopf mit seiner ID nennt, und beim Speichern
bekommt er sein Ende. Steht in der ersten Zeile hinter den Zeichen noch
einmal eines davon, ist es Code in der Zeile und kein Block.

**Tragen mehrere Dateien dieselbe Kennung**, zeigt die App die zuletzt
geänderte (bei gleicher Zeit die mit dem ersten Pfad), und die Datenprüfung
nennt sie. Für Spieler gilt so lange die engste Sichtbarkeit aller Dateien.

## Kalender

Ein Kalender ist ein Artikel mit dem Block `kalender` im Kopf (oder mit
Kanka-Daten eines Kalenders). Alle Kalender rechnen über einen gemeinsamen
Tageszähler ineinander um; jedes Datum bleibt in seinem eigenen Kalender
gespeichert. „Kalender bearbeiten“ schreibt nur diesen Block, nie ein Datum
in einem anderen Artikel.

```yaml
kalender:
  monate:                       # Name und Tage je Monat, in ihrer Reihenfolge
  - { name: Xanuar, tage: 41, farbe: dunkelgrau }   # farbe: eine Monatsfarbe (dunkelgrau, hellgrau, weiss, rot, gelb, gruen, blassblau, lila, meeresblau, braun, rose, blassgruen, sandgelb, graublau, gold); ohne: nach der Nummer
  wochentage: [Sternentag, Mondtag]
  erster_wochentag: 5           # Wochentag (ab 0) des 1. Tages im Jahr 1
  jahreszeiten:
  - { name: Frühling, monat: 1, tag: 1 }
  jahresnamen: { 1: Siegesjahr }
  zaehlung: rueckwaerts         # rueckwaerts: Jahre vor der Zeitenwende, kein Jahr 0; vorwaerts: nur ab dem ersten Tag
  erster_tag: 0-05-01           # vorwaerts: der erste Tag, den der Kalender kennt (ohne: 1. Tag des Jahres 1)
  beginnt: { kalender: kanka123, datum: 935-08-05 }   # auf diesen Tag eines anderen Kalenders fällt sein 1. Tag des Jahres 1
  epochen: { jahre: 3000, zeichen: E, ohne_angabe: 3 } # Jahr 3001 heißt „1 2E“
  jahr: "Tam Tam-{}"            # wie ein Jahr heißt; {} ist die Zahl
  jahr_vor: "{} v.d.g.K"
  rhythmen:                     # wiederkehrende Jahresnamen
  - { name: Tierkreis, jahre: [Jahr des Bären, Jahr des Drachen], ab: 1, unter_namen: true }
  monde:                        # nur beim Grundkalender nötig; sie gelten für alle Kalender
  - { name: Arkibe, zyklus: 22, farbe: black }              # voll am 1. Tag des Jahres 1, dann alle 22 Tage
  - { name: Radorm, zyklus: 403, farbe: seagreen, versatz: 0, nur_spielleitung: true, bild: kalender/radorm.png }
  bild_jahr: kalender/jahresseite.png   # Bild hinter jedem Jahr der Jahresansicht (Pfad im Ordner medien)
  bild_monat: kalender/monatsseite.png  # Bild hinter der Monatsansicht
  feste:                        # kehren jedes Jahr am selben Tag wieder
  - { name: Fest des Tam Tam, monat: 5, tag: 1, tage: 3, nur_spielleitung: false }
```

**Die Kalender der Welt** folgen Linus' Vorgaben, nicht dem Kanka-Export:

- Der **Augustiuskalender** zählt rückwärts (n.d.g.K und v.d.g.K, kein Jahr
  0), zehn Monate, 403 Tage im Jahr. Er ist der Grundkalender des Zählers.
- Der **Kalender des Makal Amenor** hat dieselben Monatslängen unter eigenen
  Namen (Lomsa bis Boudum), zählt nur vorwärts und in Epochen zu 3000
  Jahren. Die Epoche steht immer dabei: „425 3E“. Sein Jahr 1 1E beginnt am
  1. Xanuar 5173 v.d.g.K.
- Der **Kalender des Tam Tam** hat fünf Monate (118, 79, 121, 82 und 3 Tage,
  zusammen 403) und beginnt jedes Jahr am 5. Zilust. Das Jahr Tam Tam-N
  beginnt am 5. Zilust des Jahres N+934; davor kennt er kein Datum.

Abweichungen im Kanka-Export (dort 402 Tage bei Tam Tam) gelten nicht, sobald
die Regeln im `kalender`-Block stehen.

Ein Kalender ohne `beginnt` ist der Grundkalender des Zählers; seine Monde
gelten für alle Kalender (`versatz` verschiebt den ersten Vollmond um Tage).
Liest die App einen Kanka-Kalender ohne `kalender`-Block, übernimmt sie die
Monde aus Kanka (`moons`). Ein Bezugstag darf nicht im Kreis führen: Ein
Kalender kann nicht an einem Tag eines Kalenders beginnen, der selbst an ihm
hängt. Ein eigenes Epochenzeichen (`zeichen`) versteht die Eingabe ebenso wie
„E“. Heißen zwei Monate gleich, muss ein Datum dort in Zahlen stehen. Der Rhythmus
mit `unter_namen` steht unter dem Namen von Artikeln („im Jahr des Drachen“).
Fehlen `bild_jahr` oder `bild_monat`, nimmt die Ansicht die des
Standardkalenders. Ein Mondbild wird rund ausgeschnitten angezeigt.

Eine **Kalender-Datei** (YAML) hat je Kalender einen Abschnitt unter seiner
Kennung oder seinem Namen, mit denselben Angaben und wahlweise `name` für
einen neuen Namen. „Aus Datei übernehmen“ füllt damit nur das Formular.

## Aufbau eines Arbeitsbereichs

`aufbau.toml` im Ordner des Arbeitsbereichs legt fest, welche Kategorien es
gibt, welche Unter-Kategorien und Felder jede hat, welche Bearbeitungsstände
und welche Arten von Beziehungen. Fehlt die Datei, ist der Aufbau leer und
Artikel bleiben trotzdem lesbar. Die App speichert nur einen stimmigen
Aufbau: Kennungen einmalig, Verweisfelder zeigen auf vorhandene Kategorien,
Gegenstücke von Beziehungen passen zusammen.

```toml
formatversion = 1
staende = ["Altstand", "Neu"]
start_stand = "Altstand"

[[kategorie]]
kennung = "lebewesen"          # steht in den Artikeln unter typ
name = "Lebewesen"
unter = ["NPC", "Sonstiges"]

[[kategorie.feld]]
kennung = "volk"               # Schlüssel unter felder
name = "Volk"
art = "verweis"                # text, zahl, auswahl oder verweis
ziel = ["voelker"]             # bei verweis: erlaubte Kategorien
mehrfach = true                # mehrere Werte
mit_zeit = false               # jeder Wert mit eigener Gültigkeit
mit_rolle = false              # jeder Wert mit Rolle
vorschlaege = false            # beim Tippen vorhandene Werte vorschlagen
im_stammbaum = true            # als Zeichen im Stammbaum

[[beziehung]]
kennung = "eltern"
name = "Elternteil"
gegenstueck = "kind"           # fehlt es, gilt die Beziehung beidseitig
```

Bei `art = "auswahl"` stehen die erlaubten Werte in `optionen`. Eine
Beziehungsart mit `frei = true` trägt einen frei gewählten Namen.
Unbekannte Angaben bleiben beim Speichern erhalten.

**In der App gepflegt** (Seite „Kategorien und Felder“) kommen je Kategorie dazu:

```toml
[[kategorie]]
kennung = "lebewesen"
name = "Wesen"
unter = ["Nichtspieler", "Held"]
symbol = "lebewesen--drache"          # gewähltes Symbol, sonst das zum Namen passende
symbole = { Held = "lebewesen--npc" }  # Symbole der Unter-Kategorien
frueher = ["Lebewesen"]                # alte Namen; ein Kanka-Import findet die Kategorie auch so
unter_frueher = { NPC = "Nichtspieler" } # umbenannte Unter-Kategorien, für Importe
```

Zeichen auf Kacheln (0.4.2) stehen beim Feld unter `zeichen`, je Wert eines
von `aufgeloest`, `zerstoert`, `ausgeloescht`, `verschollen`, `vergangenheit`
oder `keins`: `zeichen = { Untergegangen = "zerstoert" }`. Ohne Angabe gelten
beim Feld `status` die gleichnamigen Werte.

Wird eine Unter-Kategorie in eine andere Kategorie gezogen (0.4.2), bekommen
ihre Artikel den neuen `typ`; ihre Felder bleiben unverändert. Beim
Zusammenlegen zweier Unter-Kategorien zeigt `unter_frueher` von der
aufgelösten auf die bleibende.

Gemerkte Suchen (`suchen` in den Einstellungen des Arbeitsbereichs) können
unter `anfrage` zusätzlich `merkmale` tragen: `stand`, `bild` und `datum`
(wahr oder falsch) und `felder` (Feld und Wert). Alles muss zugleich gelten.

`keine_doppel` (ab 0.4.3, ebenda) nennt Artikelpaare als `"a+b"` (Kennungen
sortiert), die von Hand als kein Doppel abgehakt sind. Im Spielerpaket fehlt es.

Felder können zusätzlich `art = "datum"` (ein Weltdatum) und `geheim = true` (neue
Werte zuerst nur für die Spielleitung) haben. Eine Kategorie oder
Unter-Kategorie lässt sich nur löschen, wenn kein Artikel mehr darin steht.
Beim Umbenennen einer Kategorie zieht ihr Ordner mit um; beim Umbenennen
einer Unter-Kategorie bekommen ihre Artikel den neuen Namen. Ein gelöschtes
Feld lässt seine Werte in den Artikeln stehen. Ein neuer Artikel beginnt leer
und ist zuerst nur für die Spielleitung sichtbar.

## Auto-Verlinkung

`verlinkung.toml` im Arbeitsbereich hält fest, welche Namen nie als Verweis
vorgeschlagen werden und welche Namen auf einen bestimmten Artikel zeigen:

```toml
ausnahmen = ["Hafen"]

[[umleitung]]
name = "Leandro di Lorenzo"
ziel = "kanka1234567"   # Kennung des Artikels
```

Fehlt die Datei, gilt die Umschreibliste (`[[umleitung]]`) aus der
Kanka-Zuordnung, soweit sich ihre Ziele Artikeln zuordnen lassen.

Erkannt werden Titel, weitere Namen und die Namen der Umschreibliste ab drei
Buchstaben, auch mit Endung („des Kaiserreiches“). Ein einzelner
Großbuchstabe als Titel (etwa „X“) gilt nur genau so geschrieben. Je Artikel
wird nur die erste Nennung eines Ziels vorgeschlagen, solange er noch nicht
darauf verweist; Überschriften, Verweise, Code, HTML und Webadressen zählen
nicht. Der Text ändert sich nur, wenn ein Vorschlag bestätigt wird.

Schlagworte entstehen ohne KI aus großgeschriebenen Wörtern des Textes,
Feldwerten, der Unter-Kategorie (sonst der Kategorie) und den Titeln der
Artikel, auf die verwiesen wird. Geheime Absätze und Angaben zählen nicht
mit, ebenso Verweise auf Artikel, die es nicht gibt oder die im Papierkorb
liegen. Festgeschriebene Schlagworte ändert das Skript nicht.

Spieler sehen seit 0.4.9 ein automatisches Schlagwort nur, wenn es auch offen
für sie im Artikel steht. Aus Listen, die beim Einlesen der Weltdaten
festgeschrieben wurden, fehlen für sie die Namen geheimer Artikel und solcher
im Papierkorb. Von Hand festgelegte bleiben. Beim endgültigen Löschen eines
Artikels verschwinden seine Kennung und seine Namen aus den Schlagworten der
anderen; Namen bleiben, wo sie offen im Text stehen oder von Hand gesetzt sind.

Schlagworte lassen sich auch aus Dateien einlesen (Seite „Verlinkung“), etwa
von einer KI. Jede Zeile ist ein JSON-Objekt (JSON Lines):

```
{"entity_id": 1234567, "name": "Beispiel Name", "schlagworte": ["Verrat", "Söldner"]}
```

Zugeordnet wird über die Kanka-Nummer (Artikel `kanka1234567`), der Name
dient zur Kontrolle. Vor dem Übernehmen zeigt die App, welche Artikel passen,
bei welchen der Name abweicht und welche Zeilen sich nicht lesen ließen.
Übernommene Schlagworte sind festgeschrieben, höchstens fünf je Artikel; der
Änderungszeitpunkt bleibt.

## Lebende Listen

Eine lebende Liste steht als eigener Absatz im Text, als Codeblock mit der
Sprache `liste`. Sie entsteht bei jedem Anzeigen neu aus dem Wiki:

````markdown
```liste
ueberschrift = "Die Zwerge des Nordens"   # frei
kategorie = "lebewesen"
unter = "NPC"                             # frei
spalten = ["volk", "beruf"]               # Felder neben Titel und Bild
form = "tabelle"                          # oder "aufzaehlung"

[[bedingung]]                             # alle müssen zutreffen
feld = "volk"
wert = "zwerge0001"                       # bei Verweisen die Kennung
```
````

Im Editor setzt der Knopf „Liste“ diesen Absatz über ein Formular; von Hand
muss ihn niemand schreiben. Suche, Schlagworte und Auto-Verlinkung lassen
ihn aus.

Als eigene Ansicht gespeicherte Listen stehen in `listen.toml` im
Arbeitsbereich, je Liste ein `[[liste]]` mit `name` und denselben Angaben.
Jeder Name kommt nur einmal vor, Groß, Klein und Akzente zählen dabei nicht.
Holt Rückgängig eine Liste zurück, deren Name inzwischen vergeben ist, bleiben
beide: Die zurückgeholte bekommt den Zusatz „(wiederhergestellt)“. Eine neue
oder umbenannte Liste bekommt in dem Fall eine Nummer, etwa „Orden (2)“.

Familien und Organisationen zeigen unten ihre Mitglieder: alle Artikel, die
über ein Verweisfeld auf sie zeigen, mit Feld, Rolle und Zeit.

## Lese-Ecke

Die private Lese-Ecke liegt je Nutzer in `lese-ecke/<nutzer>.toml` im
Arbeitsbereich, getrennt von den Artikeln. Kein Import und kein Abgleich
schreibt dort hinein. Die Spielleitung hat `admin.toml`, ein angemeldeter
Spieler `spieler-<Kontokennung>.toml` (Schritt 10).

```toml
formatversion = 1
favoriten = ["kanka1234567"]

[spitznamen]                      # die Suche findet sie wie Titel
kanka1234567 = ["Der Bär"]

[[ordner]]
name = "Spielabend"
voruebergehend = true             # lässt sich mit einem Klick auflösen
artikel = ["kanka1234567"]        # in der festgelegten Reihenfolge

[[ordner]]
name = "Die Burg"
in = "Spielabend"                 # seit 0.5.1: liegt in diesem Ordner; fehlt oben
artikel = []

[[notiz]]                         # beliebig viele je Artikel
id = "q4w8e2r6t1y5u"               # feste Kennung, vergibt die App
artikel = "kanka1234567"          # fehlt bei einer freien Notiz ohne Artikel
# praesentation = "abend0001"     # Notiz zu einer Präsentation (Schritt 11),
# folie = 2                       # ab 0 gezählt; fehlt bei einer PDF
text = "Weiß mehr, als er sagt."
fuer_admin = true                 # Spieler: Haken „Nur für mich“ ist aus;
                                  # die Spielleitung sieht sie ab Schritt 12
geaendert = "2026-12-16T09:30:00Z"
```

Gelöschte Artikel bleiben in der Datei stehen und erscheinen in der Lese-Ecke
als „gelöschter Artikel“.

Ordnernamen sind je Lese-Ecke eindeutig. Zeigt `in` auf sich selbst, im Kreis
oder auf einen fehlenden Ordner, liegt der Ordner oben. Eine App vor 0.5.1
verliert beim Speichern nur diese Ebenen, nie Ordner oder Artikel.

Seit 0.6.5 kann ein Ordner der Spielleitung `[ordner.teilen]` tragen: `alle`,
`spieler`, `gruppen` und `name`, wie er bei den Spielern heißt. Bei ihnen liegt
`<Arbeitsbereich>/geteilt/ordner.json` mit den Ordnern, die sie bekommen, und
nur mit Artikeln, die sie sehen. Mit wem sonst geteilt ist, steht nicht darin.

Seit 0.5.2 stehen bei Spielern hier auch die eigenen Kommentare
(`[[kommentar]]` mit `id`, `artikel`, `text`, `fassung`, `zeit` und `weg`). Beim
Vereinen zweier Geräte gilt je Kommentar die höhere Fassung. Der Vermerk über
einen gelöschten fällt nach 30 Tagen weg.

## Postfach und Kommentare (0.5.2)

- **Unterwegs:** Ein Kommentar ist ein verschlossenes Feedback mit
  `art = "kommentar"`. Sein Text ist JSON mit `bereich`, `artikel`, `id`,
  `fassung`, `text` und `weg`. Eine App vor 0.5.2 zeigt ihn als Feedback mit
  diesem JSON.
- **Bei der Spielleitung:** `<Arbeitsbereich>/kommentare/<id>.json`, eine Datei
  je Kommentar mit der neuesten Fassung, `stand` (`wartet`, `freigegeben`,
  `verdeckt`), `gelesen` und unter `freigabe` der Fassung, die Spieler sehen.
  Von einem gelöschten bleibt ein Vermerk mit `weg = true` ohne Text, damit eine
  verspätete ältere Fassung ihn nicht zurückbringt.
- **Beim Spieler:** `<Arbeitsbereich>/kommentare/<Artikel>.json` aus dem
  Spielerpaket: nur Freigegebenes, nur zu Artikeln, die er sieht, mit dem Namen
  und ohne Kennung des Kontos. `eigen` markiert seine eigenen.
- **Gelesene Notizen:** `postfach/<Prüfsumme>.json` im Datenordner, eine Datei je
  Notiz. Gemerkt ist auch, welche Fassung gelesen wurde.

## Stammbäume

Ein Stammbaum ist ein Artikel in der Unter-Kategorie „Stammbäume“ der
Kategorie Familien. Stand sie früher woanders (etwa unter Welt-Zeit), zieht
die App sie beim nächsten Anlegen oder Einlesen samt ihren Bäumen dorthin um.
Sein Bild ist das Bild des Familienartikels, also ihr Wappen, und erscheint auf
der Kachel. Sein Kopf trägt `stammbaum`. Dort steht nur, wer im Baum ist und
wo er steht. Die Beziehungen selbst stehen beim Charakter unter `beziehungen`
und gelten damit in jedem Baum.

```yaml
stammbaum:
  rahmen: gewoehnlich-gold        # Standardrahmen des Baums
  familie: kanka1234567           # der Familienartikel, aus dem er entstand
  personen:
    - { id: kanka1234567, x: 0, y: 0 }       # x, y: Mitte oben des Rahmens
    - { id: platz-k3j9, name: Unbekannte Mutter, x: 200, y: 0 }
    - { id: platz-kanka7654321, name: Alrik, rahmen: ritter-silber, x: 400, y: 0 }  # war ein Artikel
  linien:                         # nur Linien mit einem Platzhalter
    - { von: kanka1234567, art: eltern, nach: platz-k3j9 }
  wappen_aus: true                # nur wenn die Wappen ausgeblendet sind
  namen_aus: true                 # nur wenn die Namen an Linien ausgeblendet sind
  textgroesse: 140                # Schriftgröße der Namen in Prozent (50 bis 200), fehlt bei 100
  einrasten_aus: true             # nur wenn beim Ziehen nichts einrastet
  oberhaupt: kanka1234567         # Familienoberhaupt: Spieler öffnen den Baum bei ihm
  start: { x: 420.0, y: 180.0, zoom: 0.8 }  # gemerkter Standard (seit 0.4.5): Mitte der Ansicht, 1 = 100 %
  weiter:                         # Verweis-Pfeile: hier geht die Linie in einem anderen Baum weiter
    - { personen: [kanka1234567, platz-k3j9], baum: kanka7777777 }
```

- Eine Person kann `sicht` tragen (ab 0.4.3): Beim Zusammenführen mit einem
  geheimeren Artikel bleibt sie im Baum für dieselben Leute verborgen wie vorher.
- Ein Platzhalter kann `rahmen` tragen. Wird er ein Artikel, wird daraus der
  `rahmen` des Artikels.
- `weiter` nennt eine Person oder ein Paar und den Stammbaum, in dem die Linie
  weitergeht. Fehlt eine der Personen im Baum, fällt der Pfeil beim Speichern
  weg. Ist der Zielbaum geheim, fehlt der Pfeil für Spieler ganz.

- Eine Beziehung `{ art: eltern, ziel: X }` bei Artikel A heißt: X ist ein
  Elternteil von A. Gegenstücke (etwa `kind`) speichert die App immer beim
  Kind als `eltern`, damit jede Linie nur einmal vorkommt.
- `sicht: spielleitung` bei einer Beziehung macht sie geheim; Spieler sehen
  sie nicht, die Spielleitung sieht sie gestrichelt.
- Platzhalter haben eine Kennung mit `platz-` und leben nur in diesem Baum.
  Beim Umwandeln entsteht ein Artikel, und ihre Linien wandern als Beziehungen
  dorthin.
- Ein Charakter kann im Kopf `rahmen` tragen (etwa `hoher-adel-gold`). Er gilt
  in jedem Baum; ohne ihn gilt der Standardrahmen des Baums.
- Die 18 Rahmen liegen in der App unter `rahmen/<stil>-<farbe>.png`.
- Jede Person trägt im Baum das Wappen ihres Hauses: des Familienartikels, auf
  den eines ihrer Felder verweist. Gehört sie mehreren Häusern an, gilt das
  Haus eines Elternteils (Geburtshaus), sonst eines, das nicht die Familie des
  Baums ist. Über dem Baum steht das Wappen der Familie.
- Ein erneuter Kanka-Import behält die Beziehungen aus der App, ergänzt die aus
  Kanka und behält `rahmen` und `stammbaum`.

### Historikbäume

Ein Historikbaum ist ein Artikel in der Unter-Kategorie „Historikbäume“ der
Kategorie, in der die Kalender stehen (sonst Welt-Zeit). Fehlt die
Unter-Kategorie, legt die App sie beim ersten Öffnen über die Seitensuche an.
Sein Kopf trägt `historik`. Zeiten sind durchgezählte Tage, damit ein Balken
in jedem Kalender an derselben Stelle steht.

```yaml
historik:
  kalender: kanka1111111          # Kalender der Achse; ohne Angabe der Standardkalender
  lebensdaten_aus: true           # nur wenn Geburten und Tode ausgeblendet sind
  einrasten_aus: true             # nur wenn beim Ziehen nichts einrastet
  anfang: 1825000                 # erster Tag des Zeitstrahls; ohne Angabe nach den Balken
  ende: 2100000                   # letzter Tag des Zeitstrahls
  start: { x: 1900000.0, y: 0.0, zoom: 4.0 }  # gemerkter Standard (seit 0.4.5): Tag in der Mitte, oberste Reihe, Bildpunkte je Jahr
  zeilen:
    - id: zeile-18f2679
      artikel: kanka2222222       # ein Artikel aus einer beliebigen Kategorie, auch mehrmals
      von: 1840220                # erster Tag
      bis: 2010455                # letzter Tag; fehlt er, läuft der Balken bis heute
      farbe: rot                  # eine der Monatsfarben; ohne Angabe der Reihe nach
      reihe: 0                    # Höhe des Balkens von oben (seit 0.4.4); mehrere teilen sich eine Reihe
      eintraege: [kanka3333333]   # von Hand zugeordnete Kriege, Ereignisse, Personen
    - { id: zeile-1a, name: Nordprovinz, unter: zeile-18f2679, von: 1900000, sicht: spielleiter }
```

- Eine neue Zeile übernimmt die Zeit ihres Artikels. Danach bestimmt der Baum,
  wo der Balken steht; den Artikel ändert die App nur, wenn die Spielleitung
  „Artikel anpassen“ anklickt.
- `reihe`, `anfang` und `ende` sind freiwillig. Ohne `reihe` gilt die
  Reihenfolge der Zeilen; die App schreibt sie erst fest, wenn jemand einen
  Balken ändert. Fassungen bis 0.4.3 lassen die drei Angaben beim Speichern
  weg, Namen, Zeiten und Verknüpfungen bleiben.
- Wird der Artikel eines Balkens endgültig gelöscht, bekommt der Balken dessen
  Titel als `name`. War der Artikel geheim, wird es auch der Balken.
- `start` ist freiwillig, in Historikbäumen und Stammbäumen. Es geht dem
  Familienoberhaupt vor. Fassungen bis 0.4.4 lassen es beim Speichern weg. In
  der Fassung für Spieler zählt `y` geheime Reihen nicht mit.
- `unter` hängt eine Zeile unter eine andere. Ringe löst die App beim
  Speichern auf.
- Geheime Zeilen fehlen für Spieler samt allem, was unter ihnen hängt, ebenso
  Zeilen und Einträge zu geheimen Artikeln. Leere Reihen fallen für sie weg,
  auch in der gespeicherten Fassung: Eine Lücke verriete einen geheimen Balken.

### Familien-Datei

Eine Familien-Datei (Wiki-Einstellungen › Familien einlesen) ist eine Textdatei
im Format JSON Lines: eine Person je Zeile. Sie gehört nicht in den
Arbeitsbereich, die App liest sie nur.

```json
{"entity_id": 4480563, "name": "Simour I.", "familie": "Algavia", "eltern": [4480570, {"name": "Unbekannte Mutter"}], "ehepartner": [6252210], "adoptiv_eltern": [], "sicher": true, "begruendung": "steht im Artikel"}
```

- `entity_id` ist die Kanka-Nummer; daran findet die App den Artikel.
- In `eltern`, `ehepartner` und `adoptiv_eltern` steht eine Kanka-Nummer
  oder `{"name": …}` für jemanden ohne Artikel (im Baum ein Platzhalter).
- `familie` ist der Titel des Familienartikels. Je Familie entsteht ein
  Baum „Stammbaum <Familie>“, nach Generationen geordnet; gibt es schon einen
  Baum dieser Familie, wird er ergänzt.
- `sicher: false` legt die Person in der Lese-Ecke unter „Familien prüfen“ ab.
- Linien kommen als `beziehungen` zu den Charakteren (`eltern`,
  `adoptiveltern`, `ehe`); was schon da ist, bleibt einmal. Der
  Änderungszeitpunkt der Artikel bleibt dabei unverändert.

## Präsentationen

Präsentationen liegen im Arbeitsbereich und sind damit in jeder Sicherung und
jedem Komplett-Export dabei. Erlaubt sind PowerPoint (`.pptx`) und PDF; alte
`.ppt`-Dateien nimmt die App nicht an.

```
<Arbeitsbereich>/praesentationen/
  ordnung.toml                    Ordner und Reihenfolge
  <Kennung>/
    praesentation.toml            Name, Sichtbarkeit, Verweise
    praesentation.pptx            die Datei selbst (oder praesentation.pdf)
```

```toml
# ordnung.toml
formatversion = 1
ohne_ordner = ["k3j9x2m1"]

[[ordner]]
name = "Sitzung 12"
praesentationen = ["a8b7c6d5", "q1w2e3r4"]
```

```toml
# praesentation.toml
formatversion = 1
name = "Wer in Empire bin ich?"
art = "pptx"                     # pptx oder pdf
sicht = "spielleiter"            # spielleiter oder alle
hinzugefuegt = "2026-12-16T10:00:00Z"
geaendert = "2026-12-16T10:00:00Z"
beigelegt = ["kanka7654321"]     # Artikel, an denen sie ohne Verweis steht (0.6.28)

[[verweis]]
folie = 0                        # Foliennummer ab 0
artikel = "kanka1234567"
x = 30.0                         # Stelle auf der Folie in Prozent
y = 60.0
```

- Eine Präsentation, die in `ordnung.toml` fehlt, steht unter „Ohne Ordner“.
  Kennungen in der Ordnung, zu denen es keinen Ordner mehr gibt, fallen weg.
- Neue Präsentationen sind zuerst nur für die Spielleitung.
- Wegwerfen schiebt den ganzen Ordner der Präsentation in den Papierkorb.
- Marken (`[[verweis]]`) hängen an der Foliennummer. Wer Folien umstellt,
  muss sie danach von Hand nachziehen.
- Text-Verweise stecken in der PPTX selbst: Der markierte Text bekommt einen
  gewöhnlichen Link mit der Adresse
  `https://kaiserreich.invalid/artikel/<Kennung>` und als Hinweis den
  Artikeltitel. Sie wandern mit dem Text und stehen nicht in
  `praesentation.toml`. In PowerPoint führt so ein Link ins Leere
  (`.invalid` gibt es nicht).
- PowerPoint-Dateien bearbeitet und zeigt die App mit DeckCraft
  (`public/deckcraft`, MIT oder Apache-2.0). Speichern schreibt die Datei an
  ihrem Platz neu; „Speichern unter“ und Exporte aus DeckCraft übernimmt die
  App nicht. PDF zeigt der eingebaute Betrachter, ohne Verweise.

## Server (Schritt 12a)

`dienst.toml` im Datenordner hält den Zugang der Spielleitung zum Vermittlungsdienst. Ist der Admin-Schutz an, liegt die Datei verschlüsselt.

```toml
adresse = "https://kaiserreich-pen-and-paper.de"
schluessel = "…"   # 64 Hex-Zeichen, entsteht in der App
```

Auf dem Server steht in `/etc/kaiserreich/dienst.toml` unter `admin` nur der SHA-256 des Schlüssels. Die App meldet sich mit `Authorization: Bearer <schluessel>` an, immer über HTTPS.

Rück-Sicherungen liegen im Sicherungsordner unter `server-<Kennung des Datenordners>/server-JJJJMMTT-HHMMSS.krs`, verschlüsselt wie der Datenordner. Entschlüsselt ist jede Datei ein Archiv des Dienstes:

```text
KRSICHER1\n
je Datei: Länge des Pfads (u16, LE), Pfad (UTF-8, mit /), Größe (u64, LE), Inhalt
Ende:     0 (u16)
SHA-256 über alles davor (32 Byte)
```

Die App behält einen Stand erst, wenn sie ihn nach dem Schreiben ganz zurückgelesen und den Fingerabdruck geprüft hat. Es bleiben die 14 neuesten.

### Spielerkonten auf dem Server (Schritt 12b)

`dienst.toml` der Spielleitung kann zusätzlich `pflicht_aus = true` tragen: Dann müssen Spieler nicht auf ihre Version nachziehen.

Beim Spieler steht im Datenordner `spielerzugang.toml` (nichts Geheimes): zu welchem Server und Konto er gehört. Die Sitzung beim Server liegt nicht im Datenordner, sondern verschlossen beim Windows-Konto, wie der Merkzettel von „Angemeldet bleiben“.

```toml
adresse = "https://kaiserreich-pen-and-paper.de"
name = "bena"
konto = "…"
```

`spielerkonto.toml` (Schritt 8) hat zwei neue Felder, beide nur in der Akte der Spielleitung, nie im Spielerpaket:

- `einladung`: Beweis und Ablauf der offenen Einladung. Der Beweis ist SHA-256 über `kaiserreich/einladung\0` und den Code ohne Striche; der Code selbst steht nirgends.
- `resetfach`: der Kontoschlüssel, verschlossen mit einem zufälligen Geheimnis, das zusammen mit dem Fach auf dem Server liegt. Damit kann der Server bei „Passwort vergessen per Mail“ den Schlüssel herausgeben (E-110).

Auf dem Server liegt `/var/lib/kaiserreich/daten/konten.json`. Je Konto stehen dort Name, Anzeigename, Gruppen, Status, E-Mail, die Akte (verschlüsselt, der Server kann sie nicht öffnen) und nur Fingerabdrücke von Prüfwert, Einladung, Rückhol-Codes, Mail-Code und Sitzungen. Der Prüfwert ist Argon2id über Passwort und ein eigenes Salz; ihn rechnet die App des Spielers, das Passwort selbst verlässt nie seinen PC. Das Geheimnis der Authenticator-App liegt dort im Klartext, sonst könnte der Server den Code nicht prüfen. `konten.json` gehört zur Rück-Sicherung, der Mailzugang (`mail.json`, `msmtp.conf`) nicht.

Ab 0.4.3 räumt der Dienst alle sechs Stunden auf: Von Konten, die gelöscht sind oder fehlen, entfernt er nach 30 Tagen `cloud/<Konto>/` und `zaehler/<Konto>.txt`, ab 0.4.6 auch seine Einträge unter `raetsel/`. Den Beginn der Frist hält `geloeschte.json` fest. Kommt ein Konto vorher zurück, verfällt sie. Ist `konten.json` unlesbar oder leer, räumt er nichts weg.

Ab 0.4.9 löscht der Dienst ein Konto nur noch, wenn es ausdrücklich als gelöscht genannt ist. Fehlt es bloß in der Liste, bekommt es in `konten.json` `fehlt_seit` und, wenn die Liste von einer App bis 0.4.8 kam, `ruht = true`. Was das heißt, steht in `docs/server.md` unter „Konten: Was der Dienst löscht“.

### Geräte der Spielleitung (Schritt 12f)

Im Datenordner der Spielleitung liegt `geraete/`, wie das übrige Wiki verschlüsselt, wenn die Verschlüsselung an ist:

- `basis.json`: der letzte gemeinsame Stand mit den anderen Geräten: Fassung auf dem Server und je Datei ihr Teil. Nur dagegen erkennt der Abgleich, wer etwas geändert oder gelöscht hat. `zurueckgespielt` (ab 0.4.9) steht darin vom Zurückspielen oder Einspielen bis zum nächsten ganzen Abgleich. Ab 0.5.0 nennt `stand` dazu die Kennung der Fassung und `anfang` die des letzten Neuanfangs (unten); `neuanfang` steht darin, bis die anderen Geräte von einem neuen erfahren können.
- `index.json`: Größe, Zeit und Prüfsumme je Datei, damit nicht jedes Mal alles gelesen wird. Darf fehlen.
- die Listen der offenen Konflikte und der ersetzten Fassungen und die Angaben für den Kasten eines neuen Geräts.

Ab 0.4.9 gilt:

- Nach dem Zurückspielen einer Sicherung und nach dem Einspielen gilt der Stand dieses Geräts auf allen Geräten. Was dort anders war, geht nicht verloren: Artikel warten als Konflikt, andere Dateien liegen bei den ersetzten Fassungen. Was dieses Gerät noch nie kannte, kommt wie sonst dazu.
- Ändern zwei Geräte denselben Artikel und ist er in beiden Fassungen verschieden sichtbar, gilt bis zur Wahl die engere Sichtbarkeit. Wer „Diese Fassung behalten“ wählt, bekommt seine Fassung unverändert zurück.
- Ein Artikel ist beim Abgleich derselbe, solange seine Kennung dieselbe ist, auch unter einem neuen Titel oder an einem neuen Platz. Wird er auf einem Gerät umbenannt und auf einem anderen geändert, ist das ein Konflikt dieses einen Artikels; eine zweite Datei entsteht nicht.
- Zwei verschiedene Artikel bleiben immer beide erhalten, auch wenn sich ihre Dateinamen nur in Groß- und Kleinschreibung unterscheiden. Ist der Platz hier belegt, bekommt der Artikel vom Server einen freien Namen („Name (2)“). Bei anderen Dateien bleibt in diesem Fall die eigene, die andere liegt bei den ersetzten Fassungen. Haben beide Artikeldateien keine lesbare Kennung, wartet die andere Fassung als Konflikt.
- Ein Ordner, der auf zwei Geräten nur in Groß- und Kleinschreibung verschieden heißt („NPC“, „npc“), ist beim Abgleich derselbe. Jedes Gerät behält seine Schreibweise; wird nur sie geändert, geht das nicht an die anderen Geräte. Im Bund auf dem Server steht die Schreibweise des Geräts, das zuletzt etwas geändert hat.
- Kommen vom Server nur Dateien aus `spielerpakete/`, sendet dieses Gerät deshalb nichts an die Spieler.
- Ob Dateien verschlüsselt sein müssen, sagt `schutz.toml`. Ist sie das und die App gesperrt, schreibt der Abgleich nichts. Er prüft das je Datei unter derselben Sperre, unter der auch gespeichert wird; während er etwas über das Netz holt, hält er sie nicht. Der erste Abgleich nach einer Anmeldung verschlüsselt dazu, was eine frühere Version offen liegen ließ.
- Reihenfolge der Sperren im Programm, immer dieselbe: `geraetesperre`, `sicherungssperre`, `schreibsperre`. Die `ruecksicherungssperre` kommt vor allen dreien.

Ab 0.5.0 gilt:

- Der Bund auf dem Server nennt in `verlauf` seine letzten 1000 Fassungen, je mit zufälliger Kennung (`id`) und der Nummer, auf der sie aufbaut (`auf`). `anfang` ist die Kennung des letzten Neuanfangs. Apps bis 0.4.9 überlesen beides und lassen es beim Senden weg; dann zählt nur die Nummer.
- Ist der Server leer, steht er auf einer kleineren Nummer als der letzte gemeinsame Stand oder fehlt dessen Kennung im Verlauf, wurde er neu aufgesetzt oder zurückgespielt. Reicht der Verlauf nicht bis zu dieser Nummer zurück, gilt das Fehlen nur, wenn sich auch `anfang` unterscheidet. Dann gilt der gemeinsame Stand nicht mehr, und die App vereint wie beim ersten Abgleich: Sie löscht nichts, verschiedene Artikel warten als Konflikt, bei anderen Dateien gilt die neuere, und die ältere liegt bei den ersetzten Fassungen. Was seit dem Stand des Servers gelöscht oder verschoben wurde, kommt dabei wieder. Der Verlauf geht dabei weiter, und der Bund bekommt einen neuen `anfang`. So vereint jedes Gerät, dessen Stand verloren ging, genau einmal; wer den Stand des Servers noch kennt, gleicht weiter ab wie sonst.

Ab 0.5.0 gilt für `ki-verwaltung/`:

- Der Ordner geht wie alles andere an die eigenen Geräte. Er löst aber kein Senden an die Spieler aus und hält es nicht auf.
- Löscht ein Gerät einen Arbeitsbereich endgültig, während ein anderes ihn vor dem Abgleich aus dem Papierkorb holt, gibt es ihn weiter, und dann bleibt auch sein Ordner unter `bereiche/`.
- `bildangaben.json` und die Akten unter `auftraege/` vereint die App, wenn zwei Geräte sie verschieden geändert haben. Wie, steht unter „KI-Verwaltung“. Von einer Akte liegt die unterlegene Fassung bei den ersetzten Fassungen. Nach dem Zurückspielen einer Sicherung wird nichts vereint, dann gilt der Stand dieses Geräts.

### Gemeinsames Archiv (Schritt 12c)

Bei der Spielleitung steht `spielerpakete/archiv.toml` (verschlüsselt wie alles im Datenordner): das Geheimnis für Teilkennungen und -schlüssel und je Konto der Fingerabdruck und Stand des letzten Bundes. Der Merkzettel je Bild (Prüfwert, Teil, Schlüssel) liegt seit 0.4.9 in `spielerpakete/archiv-medien.json`. Er gilt nur auf diesem Gerät, weil der Prüfwert Größe und Zeit der Datei nennt, und geht nicht an die anderen Geräte; fehlt er, entsteht er neu.

Ein Teil heißt nach den ersten 16 Bytes von HMAC-SHA256(Geheimnis, `kaiserreich/teil\0` + Inhalt), als 32 Hex-Zeichen; sein Schlüssel ist HMAC-SHA256(Geheimnis, `kaiserreich/teilschluessel\0` + Inhalt). Gleicher Inhalt ergibt also denselben Teil, ohne dass der Server den Inhalt erraten kann.

Der Bund eines Kontos (JSON, verschlossen mit dem Kontoschlüssel) nennt Konto, Stand, Welten, je Datei Pfad, Teil, Schlüssel und Prüfsumme, dazu die Teile der noch verschlossenen Bilder ohne Pfad und Schlüssel.

Auf dem Server unter `daten/spielerarchiv/`: `teile/<teil>`, `buende/<konto>.bin` und `zugriff.json` (je Konto Stand und erlaubte Teile).

Beim Spieler: die Dateien wie aus dem Paket, `archivstand.toml` (Stand und Teile je Datei, dazu während des Ladens unter `angefangen`, was gerade entsteht; so räumt der nächste Abgleich auch nach einem Abbruch auf) und unter `gesperrt/<teil>` die noch verschlossenen Bilder.

Bei der Rück-Sicherung liegen die Teile einzeln unter `<Sicherungsordner>/teile/`; neben jedem Stand nennt `<Stand>.teile` die Teile, die zu ihm gehören.

## Charakterbögen (0.6.0)

Je Charakter eine Datei `charakterboegen/<Kennung>/bogen.json` an der Wurzel des Datenordners, seine Bilder daneben. Der Name `charakterboegen` ist für Arbeitsbereiche gesperrt. Die Felder stehen mit ihrer Bedeutung in `kern/src/bogen.rs`; dort beginnt auch die Erklärung, wie zwei Fassungen vereint werden. Bis 0.6.4 darf sich das Format noch ohne Übernahme ändern.

- `formatversion` zählt für sich und ist `1`. Eine höhere liest, vereint und überschreibt die App nicht. Beim Abgleich der Geräte gilt immer die Fassung mit dem neueren Format, die andere liegt bei den ersetzten Fassungen.
- **Entscheidungen, keine Ergebnisse.** Gekaufte Punkte, Volk, Klasse, Fähigkeiten, Würfe beim Aufstieg. Attacke, Parade oder Leben stehen nirgends. Ausnahmen: was gerade übrig ist (`vorraete`, `verbraucht`), und `uebernommen`.
- `uebernommen` hält Werte aus alten Bögen, von denen nur das Ergebnis bekannt ist. Ein solcher Wert gilt statt der Rechnung und wird nie still umgerechnet.
- `abweichungen` tragen Ziel, Wert, Grund und wer sie eingetragen hat. Treffen mehrere denselben Wert: erst `setzt`, dann `plus`, dann `mal`, gerundet einmal am Ende.
- Brüche stehen als ganze Zahl oder als Text `"13/2"`, nie als Kommazahl.
- Jede Zeile einer Liste hat eine zufällige `id`. `verdeckt` heißt: nur für die Spielleitung. Bevor ein Bogen zu einem Spieler geht, fällt Verdecktes heraus, auch aus `buch` und `ersetzt`.
- `buch` merkt sich je Feld und Zeile Zeit und Gerät der letzten Änderung und je Gerät die letzte bekannte (`kennt`). Die Kennung des Geräts liegt nicht im Datenordner.
- `ersetzt` hält Zeilen, die bei gleichzeitigen Änderungen wichen, bis jemand sie erledigt.
- `bild` nennt die Bilddatei neben dem Bogen, `stil` das Aussehen (0.6.2).
- `seiten` mit den festen Zeilen `hintergrund` und `notizen` hält die freien Texte (0.6.2). Seit 0.6.5 stehen hier auch Notizen, Vorgeschichten, Schriftstücke und angepinnte Artikel (`art`, `ziel` als `<Arbeitsbereich>/<Artikel>`, `mappe`, `felder`, `geheim`, `von`).
- `mappen` sind die Ordner dazu, eine Ebene (0.6.5). Eine Seite ohne oder mit unbekannter Mappe liegt unter „Ohne Ordner“.
- `wurfbuch` hält jeden Lebens- und Manawurf des Assistenten (0.6.5). Bei der Spielleitung fällt daraus nichts heraus, was ein Spieler schickt.
- `verlauf-<Gerät>.json` neben dem Bogen (0.6.2): höchstens 2000 Änderungen mit Zeit, Person, Stelle, altem und neuem Wert. Dieselbe Stelle innerhalb von 15 Minuten wird zu einer Zeile. Er gehört der Spielleitung und geht nie an Spieler.
- `lebenslauf` (0.6.26) hält nur eigene Einträge (`titel`, `text`, `datum` als `JJJJ-MM-TT`, `wann` frei). Aufstiege, Kampagnen, Sitzungen und den Tod stellt die App jedes Mal zusammen. `am` an einem Aufstieg ist der Zeitpunkt in Millisekunden und fehlt bei älteren.
- `anhaenge` (0.6.26): höchstens fünf PDFs zu je 10 MB, als `datei-<id>.pdf` neben dem Bogen, mit `geteilt` für die Mitspieler. Zum Server gehen sie verschlossen und in Stücken. Was nicht mehr genannt wird, räumt die App beim nächsten Start weg.
- Ein täglicher Wurf (0.6.26) ist eine Abweichung mit der festen `id` `taeglich` und dem Zeitpunkt `am`. Die Regel dazu hat das Ziel `taeglich:grundwert` und `je` `w6`: Der Würfel hat eine Seite je Grundwert.
- `formeln` und `kampagnenwerte` sind vorgesehen und noch ohne Wirkung.
- Unbekanntes bleibt in jeder Ebene stehen, auch `null`.

### Abschluss und frühere Mitspieler (0.6.26)

- `abschluss` in `kampagne.json`: `am` (0, solange sie offen ist), `friedhof`, `friedhofsbild`, `rahmen`, `vorher` und `runde`. „Wieder öffnen“ setzt `am` auf 0 und zählt `runde` hoch.
- Die Kennung einer festen Fassung beim Abschluss ergibt sich aus Kampagne, Runde und Bogen. Ein zweiter Klick oder ein zweiter PC trifft deshalb dieselbe.
- Frühere Mitspieler stehen in der Kampagne mit `von`, `bis` und `sicht`. `sicht-<Kennung>.json` daneben hält fest, was sie beim Weggang sehen durften; mehr bekommen sie nicht.
- `bogensterne` gehört zu den persönlichen Einstellungen des Kontos, höchstens 500 Kennungen.

### Aussehen, Profile und Serien (0.6.27)

Alles steht in der Spielerwelt und reist mit ihr. Ältere Apps lassen es stehen, zeigen es aber nicht.

- `freigaben` hat weitere Arten: `menue` (`name` ist die Datei des Hintergrunds), `design`, `bogenstil` und `rahmen`. Bei den ersten drei heißt ein fehlender Eintrag „für alle frei“, seit 0.6.29 bei `purpursee`, `bibliothek` und `flammen` „nur Spielleitung“, und die `id` ergibt sich aus Art und Name. Spieler bekommen davon nur `hauptmenue/freigaben.toml` mit dem, was sie an Designs und Bogenstilen wählen dürfen. Ohne diese Datei ist alles frei.
- Ein Rahmen hat `bild`, `set` und `oeffnung` mit `x`, `y` und `weite` in Tausendsteln seiner Breite. Die Bilddatei ist ein JPEG wie bei eigenen Grabsteinen: oben die Farben, darunter die Deckung.
- Profilangaben: `ausschnitt` ist `<Bilddatei oder Artikel> <x> <y> <zoom>` mit 0 bis 100 und 1 bis 4 und gilt nur für genau dieses Bild. `rahmen` nennt die Freigabe. `besondername1` bis `besondername3` (höchstens 30 Zeichen) gehören zur Kategorie `eigen`.
- `leitung` enthält die Profilangaben der Spielleitung in derselben Form. In der Sicht eines Spielers steht ihr Profil unter `leitung` und nie unter `spieler`.
- `serien` enthält wiederkehrende Spieltermine: `beginn`, `takt` in Wochen, `bis` und unter `abende` nur die Abende, die anders sind. Zu den Spielern reisen daraus fertige Termine, abgesagte unter `ausgefallen`.

## Regelwerk (0.6.1)

Die Regeln liegen in `regelwerk/<Satz>/` an der Wurzel des Datenordners, die Grundregeln unter `grund`. Der Aufbau steht in `kern/src/regelwerk.rs`. Die App bringt keine Regeln mit.

- `regeln.json` ist die geltende Fassung, verschlüsselt wie der übrige Datenordner. `formatversion` ist `1`.
- `fassungen/<Kennung>.json` hält höchstens 40 frühere Fassungen.
- `entwurf-<Gerät>.json` sammelt Änderungen, die noch nicht gelten.
- Jeder Eintrag gehört zu einer Liste und hat eine `id`, die sich nie ändert. Bögen nennen sie, deshalb ist Umbenennen gefahrlos.
- Wirkungen haben eine Art: `plus`, `mal`, `setzt`, `mindestens`, `fest`, `formel`, `statt`, `vorteil`, `nachteil` oder `hat`.
- `braucht` nennt Voraussetzungen, von denen eine genügt: `au>=16`, `merkmal:<Name>`, `feld:<Feld>=<Wert>` oder eine Kennung. `schliesst_aus` nennt Kennungen oder `liste:<Liste>` für alles Angelegte daraus (0.6.2).
- `nur` an einer Wirkung `wahl:vorteil` begrenzt sie auf Probengruppen (0.6.2).
- Zwei Geräte vereint dieselbe Rechnung wie bei den Bögen: Jeder Eintrag ist eine Zeile, der ältere steht unter `ersetzt`.
- `oeffentlich` an einem Zauber (0.6.5): Nur dann bekommen ihn die Spieler. `artikel` verbindet einen Eintrag mit seinem Wikiartikel. Beides bleibt beim erneuten Einlesen stehen.
- Spieler bekommen den Ordner in 0.6.1 nicht. Einträge mit `verdeckt` sind auch später nur für die Spielleitung.

## Kaiserle (0.4.6)

- `raetselplan.dat` im Arbeitsbereich, nur bei der Spielleitung: die Lösungen je Tag mindestens 90 Tage im Voraus, was schon dran war, ausgeschlossene Artikel (seit 0.4.7 mit `hakenzeit`, damit zwei Geräte ihre Haken vereinen) und der Schlüssel für die Ergebnisse. Fehlt die Datei, beginnt ein neuer Plan; eine beschädigte wird nie überschrieben.
- `raetseltipps.dat` im Arbeitsbereich (0.5.5), nur bei der Spielleitung: je Artikel vier Tipps mit ihren Quellen (Artikel, Absatz, Prüfsumme) und der Zeit des Einlesens. Zwei Geräte vereinen sie je Artikel, das Neuere gilt. Im Plan und in `raetsel.dat` steht an einer Lösung `tipps`; bei den Spielern ohne Quellen. Ältere Apps überlesen das Feld.
- Eine Tippdatei zum Einlesen ist JSON: `{"formatversion":1,"artikel":{"<Kennung>":{"tipps":[{"text":"…","quellen":[{"artikel":"<Kennung>","absatz":"<Absatzkennung>","pruefsumme":"<SHA-256, hex>"}]}]}}}`, genau vier Tipps, weitere Angaben sind erlaubt. Die Prüfsumme gilt dem Text des Absatzes bis zur nächsten Absatzkennung, Leerräume zu je einem Leerzeichen zusammengezogen, Ränder abgeschnitten.

## Wiki-Texte (0.5.5)

Der Ordner `Wiki-Texte` liegt neben dem Datenordner, gehört nicht dazu und wird nie eingelesen. Je Arbeitsbereich ein Unterordner, darin dieselben Pfade wie unter `artikel/`. Jede Datei beginnt mit einem YAML-Kopf (`kennung`, `titel`, `typ`, `geheim`, `geaendert`, bei möglichen Lösungen `kaiserle_tipps`: `fehlt`, `vollstaendig` oder `geaendert`). Unter `## Text` stehen die Absätze mit ihren Kennungen; offene sind unverändert, geheime einzeln in Marken gefasst. `.wiki-texte.json` nennt den Datenordner und jede Datei, die die App angelegt hat; nur diese löscht sie. Der Schalter steht beim Windows-Konto unter `Kaiserreich/wikitexte/`, nicht im Datenordner.
- `raetsel.dat` im Arbeitsbereich, nur beim Spieler, kommt mit dem Abgleich oder dem Spielerpaket: die Tage mit ihren Hinweisen und die Angaben aller ratbaren Artikel, nur aus dem, was alle sehen dürfen.
- `.app/raetsel/fassung-<Arbeitsbereich>.dat`, nur bei der Spielleitung: dieselbe Datei, bereitgelegt zum Versand.
- `.app/raetsel/<Konto>.json`: was dieses Konto auf diesem Gerät gespielt hat, je Arbeitsbereich, Tag und Art, dazu Tage ohne Rätsel und der letzte Abgleich mit dem Server.
- Schalter: `raetsel = false` unter `[einstellungen.wiki]` schaltet das Spiel für den Arbeitsbereich ab (Vorgabe an).

Die `.dat`-Dateien sind mit einem festen Schlüssel der App verschlossen. Das verhindert nur, dass die Lösung beim Stöbern ins Auge fällt.

## Spiele (0.6.24)

- `spieleplan.dat` im Arbeitsbereich, nur bei der Spielleitung: je Tag die Runde „Höher oder Tiefer“ (Thema, 20 Kennungen mit Wert) und die drei Bilder von Charakterraten, mindestens 90 Tage im Voraus, dazu was schon dran war und der Schlüssel für die Ergebnisse. Eine beschädigte wird nie überschrieben. Zwei Geräte behalten den älteren Plan.
- `spiele.dat` im Arbeitsbereich, nur beim Spieler, kommt mit dem Abgleich oder dem Spielerpaket: die Tage ab heute, die Karten für den Zeitstrahl, die Kennungen für Charakterraten und Blindranking und die gerechneten Ranglisten. Nur aus dem, was alle sehen dürfen. Ältere Apps übergehen die Datei.
- `.app/spiele/fassung-<Arbeitsbereich>.dat`, nur bei der Spielleitung: dieselbe Datei, bereitgelegt zum Versand.
- `.app/spiele/stand/<Konto>.json`: was dieses Konto auf diesem Gerät gespielt hat, dazu Rekord, laufende Runden und fertige Blindlisten.
- Beim Server heißt ein Spiel `<Arbeitsbereich>-hoeher`, `-raten-leicht`, `-raten-mittel`, `-raten-schwer` oder `-zeitstrahl`. Die Ergebnisse sind verschlossen, lesen kann er sie nicht.
- Der Schalter `raetsel` von Kaiserle gilt auch hier.

Dazu kam in 0.6.25:

- `tagesspiele.dat` im Arbeitsbereich, nur bei der Spielleitung: je Tag die Strecke des Wiki-Wettlaufs (Start und Ziel), die fünf Karten von Jahr schätzen und das Rätsel der Vierergruppen, dazu Ersatz, Belege und was schon dran war. Eine beschädigte wird nie überschrieben, dann fehlen nur diese drei Spiele. Zwei Geräte vereinen sie je Tag.
- `spiele.dat` bekommt das Feld `mehr`: dieselben Tage ab heute ohne Belege, dazu alle offenen Verweise zwischen Artikeln für den Wettlauf. Apps mit 0.6.24 überlesen es.
- `.app/spiele/stand/<Konto>.json` und die Ranglisten führen die neuen Spiele unter `neue`, nicht zwischen den alten. Nur so lesen Apps mit 0.6.24 die Dateien weiter.
- Beim Server heißen die Spiele `<Arbeitsbereich>-wettlauf`, `-jahr` und `-vierer`.
- Eine Rätseldatei zum Einlesen ist JSON mit `"formatversion": 1` und `"spiel"`: `jahr_schaetzen` oder `vierergruppen`, dazu `tage` (je `tag` und `karten` oder `gruppen`) und `ersatz`. Eine Karte hat `id`, `text`, `jahr` (vor der Gründung negativ), `artikel`, `art` und `zitat`; eine Gruppe `stufe`, `name` und vier `mitglieder` mit `artikel`, `titel`, `zitat` und wenn nötig `beleg_artikel`. Ein Zitat steht wörtlich im Text oder ist eine Zeile des Steckbriefs (`- Name: Wert`), beides in der Fassung für alle.

## KI-Verwaltung (0.5.0)

```
ki-verwaltung/
  profile/<id>.json                    eigene Profile und geänderte Standardprofile
  profile/bilder/<Kennung>.<Endung>    Porträts und Hintergründe
  vorlagen/<Kennung>.json              gespeicherte eigene Aufträge
  gespraech/                           die Gesprächsfiguren der Kampagnen, siehe unten
  bereiche/<Kennung des Arbeitsbereichs>/
    auftraege/<Kennung>.json           eine Akte je Auftrag
    protokoll/<Kennung>.json           ein Eintrag je Annahme
    entscheidungen/<Kennung>.json      ein Eintrag je Entscheidung
    bildangaben.json                   Beschreibungen und Schlagworte der Bilder
    bildangaben-beschaedigt-<Kennung>.txt  beiseitegelegt, die App liest sie nicht
```

**Gesprächsfiguren** (`gespraech/`, 0.6.22, mehrere seit 0.6.25):

```
gespraech/
  figur.json                        die Figur aus 0.6.22 bis 0.6.24
  figuren/<Figur>.json              jede weitere
  wahl.json                         je Kampagne ihre Figur, null heißt ausdrücklich keine
  bilder/<Kennung>.png              je Lage ein Bild
  blaetter/<Kampagne>.json          Blatt und Gespräch der ersten Figur
  blaetter/<Kampagne>/<Figur>.json  das jeder weiteren
```

Steht eine Kampagne nicht in `wahl.json`, hat sie die erste Figur, wenn dort
schon ein Blatt oder Gespräch liegt, sonst keine. Ein Wechsel löscht nichts.
Apps bis 0.6.24 kennen nur `figur.json` und ihre Blätter.

Seit 0.6.28 kann eine Figur `"format": 2` mit `"liest": "gespielt"` tragen. Sie
bekommt dann nur beendete Abende und Tagebücher. Ohne das Feld liest sie wie
bisher alles. Apps bis 0.6.27 fassen Format 2 nicht an.

**Tagebuch** (0.6.28): ein Werkzeug mit `art = "buch"` und
`aussehen = "tagebuch"`. Seine Einträge liegen wie bei jedem Buch am Bogen
unter `bucheintraege`, im Register `Tagebuch` mit den Feldern `Datum`, `Bis`,
`Band`, `Sitzung`, `Text` und bei Einträgen der Spielleitung `Von`. Bände
liegen im Register `Tagebuchband` mit dem Feld `Einband`, der Titel ist ihr
Name. Der erste Band steht erst dort, wenn ihn jemand gestaltet oder ein
zweiter dazukommt. Einbände und Papier sind `bilder` des Werkzeugs mit der Art
`einband` und `papier`.

Seit Schritt 3 schreibt die App `auftraege/`, seit Schritt 4 auch
`protokoll/`, seit Schritt 5 `entscheidungen/`, seit Schritt 6 `profile/`,
`vorlagen/` und `bildangaben.json`, seit Schritt 7 `profile/bilder/`.

Jede Datei ist JSON und trägt `"format": 1`. Eine höhere Zahl fasst die App
nicht an. Felder, die sie nicht kennt, behält sie, in einer Akte auch in jedem
ihrer Teile und in `bildangaben.json` bei jedem Bild. Ein neuer Wert in einer der Wertelisten unten (`art`, `stufe`,
`bescheid` …) braucht dagegen `"format": 2`: Eine ältere App könnte die Datei
sonst nicht lesen. Ist die Welt verschlüsselt, sind es auch diese Dateien.
Fehlt gerade der Schlüssel, weil die App gesperrt ist, schreibt sie nichts,
auch nicht offen.

**Akte** (`auftraege/<Kennung>.json`):

```json
{
  "format": 1,
  "id": "v84k33b3q6e8y",
  "wunsch": { "bereich": "…", "art": "widerspruch", "profil": "wiki-lektor", "artikel": "…", "absatz": null, "dazu": [], "verwandte": null, "text": "", "bilder": [], "aus": null },
  "profil_name": "Wiki-Lektor",
  "anbieter": "Claude",
  "modell": "claude-sonnet-5-6",
  "blick": "alles",
  "begonnen": "2026-12-22T18:00:00Z",
  "beendet": "2026-12-22T18:01:10Z",
  "stand": "fertig",
  "meldung": null,
  "fehler": null,
  "hoechstens": 200000000,
  "kosten": 81000000,
  "artikel": [{ "kennung": "…", "titel": "…", "grund": "geprueft", "geheim": false, "fassung": "…" }],
  "ausgelassen": [],
  "entscheidungen": ["e52m8r1t9w3xa"],
  "entscheidungsabdruecke": { "e52m8r1t9w3xa": "…" },
  "uebertragen": "gesendet",
  "geraet": { "kennung": "g7m2x9c4p5t1v", "name": "Windows-PC (20.12.2026)" },
  "bericht": {
    "modell": "…",
    "zusammenfassung": "…",
    "funde": [{
      "nr": 1, "stufe": "widerspruch", "titel": "…", "erklaerung": "…",
      "stellen": [{ "ort": "absatz", "kennung": "…", "titel": "…", "absatz": "…", "zitat": "…", "abdruck": "…", "geheim": false }],
      "bescheid": "offen", "bescheid_am": null
    }],
    "vorschlaege": [{
      "nr": 1, "fund": 1, "artikel": "…", "titel": "…", "absatz": "…", "alt": "…", "neu": "…", "grund": "…",
      "abdruck": "…", "fassung": "…", "offene_stelle": true, "sah_geheimes": false,
      "verdacht": [{ "wort": "…", "grund": "nur_im_geheimen" }], "verliert": 0, "verliert_geheim": 0,
      "bescheid": "offen", "bescheid_am": null
    }],
    "bilder": [{
      "nr": 1, "pfad": "karten/muehle.png", "pruefwert": "00000000000000bb", "beschreibung": "…", "schlagworte": ["…"],
      "artikel": ["…"], "bescheid": "offen", "bescheid_am": null
    }],
    "bauauftrag": null,
    "verworfen": { "stellen": 0, "funde": 0, "vorschlaege": 0 }
  }
}
```

- `wunsch` ist, was die Spielleitung bestellt hat. `art`: `widerspruch`,
  `korrektur`, `bildbeschreibung`, `kreativ`, `bauauftrag` oder `eigener`.
  `absatz` ist die Zielstelle, `dazu` sind von Hand gewählte Artikel,
  `verwandte` die Zahl verwandter Artikel (`null`: die aus dem Profil), `text`
  der eigene Auftrag, `bilder` Pfade ab dem Medienordner. `aus` nennt den Punkt,
  aus dem der Auftrag entstand: `akte`, `was` (`fund`, `vorschlag`, `bild`) und
  `nr`.
- `modell` ist das bestellte Modell, `bericht.modell` das, das geantwortet hat.
- `blick`: `alles`, oder `nur_offenes`, wenn der Auftrag nur bekam, was auch ein
  Zuschauer sehen darf.
- `stand`: `begonnen`, `fertig`, `abgebrochen` oder `gescheitert`. Steht
  `begonnen` da und es läuft nichts, wurde der Auftrag unterbrochen.
- `meldung` ist der Satz zum Ende, nie mit Pfad oder Text aus der Welt. Auch ein
  fertiger Auftrag kann eine haben, wenn sich seine Kosten nicht festhalten
  ließen. `fehler` ist das Kürzel dazu: `kein_schluessel`,
  `schluessel_ungueltig`, `schluessel_ohne_bereich`, `kein_zugriff`,
  `kein_internet`, `guthaben_leer`, `limit_der_app`, `limit_bei_anthropic`,
  `ueberlastet`, `modell_unbekannt`, `abgerissen`, `unklar`, `kostenbuch`,
  `zaehler` (der Server zählt nicht mit),
  `abgebrochen`, `zu_gross`, `teurer_als_zugesagt`, `abgewiesen` oder `datei`.
- `artikel` nennt genau, was zusammengestellt wurde, der geprüfte Artikel
  zuerst. `grund`: `geprueft`, `gewaehlt` (von Hand), `beziehung`, `verweis` (er
  steht im geprüften), `erwaehnung` (er nennt den geprüften), `oberartikel`,
  `unterartikel` oder `name` (nur der Name fällt). `geheim`: Er brachte etwas
  mit, das Spieler nicht sehen.
- `ausgelassen[].warum`: `zu_teuer` oder `unlesbar`.
- `entscheidungen` nennt die Einträge aus dem Archiv, die mitgingen,
  `entscheidungsabdruecke` zu jedem den Fingerabdruck von damals. Daran merkt die
  App, ob einer seitdem umgeschrieben wurde. Berichte bis 0.5.0-test.4 haben die
  Abdrücke nicht, ohne Entscheidungen fehlt das Feld.
- `uebertragen` sagt, wie weit der Text kam: `nichts` (er blieb auf dem PC),
  `gezaehlt` (er ging nur zum Zählen an Claude) oder `gesendet`. Im Zweifel steht
  das Weitere da. `null` heißt: Der Auftrag läuft oder wurde unterbrochen.
- `geraet` (seit Schritt 8) sagt, auf welchem PC der Auftrag läuft oder lief.
  Eine Akte mit `stand` `begonnen` heißt auf diesem PC „Unterbrochen“, wenn dort
  kein Auftrag mehr dazu läuft, und auf jedem anderen „läuft auf einem anderen
  PC“. Ob er dort noch läuft oder abgerissen ist, weiß nur jener PC. Ältere Akten
  haben das Feld nicht. Kennung und Name stehen in `ki-geraet.json` neben dem
  Ordner des Kostenbuchs und nicht im Datenordner: Ein Stick oder Export nähme sie sonst mit.
  Die Kennung ist zufällig, der Name nie der des Rechners. Fehlt die Datei oder
  ist sie beschädigt, entsteht sie neu, und dieser PC gilt danach als ein anderer.
- `hoechstens` und `kosten` sind Milliardstel Dollar. Ließ sich der wirkliche
  Preis nicht ins Kostenbuch eintragen, steht in `kosten` wie dort der
  Höchstpreis, auch bei einem abgebrochenen Auftrag.
- Ein Fund hat eine `stufe` (`widerspruch`, `unklar`, `hinweis`) und mindestens
  zwei Fundstellen, nur ein Hinweis aus einem eigenen Auftrag darf eine haben.
  Fundstellen eines Funds überschneiden sich nicht.
- Eine Fundstelle: `ort` ist `absatz`, `angaben` oder `entscheidung`, `kennung`
  der Artikel, bei `entscheidung` der Eintrag im Archiv. `absatz` fehlt (`null`)
  bei Angaben, Entscheidungen und Absätzen ohne Kennung. `zitat` ist der
  Wortlaut aus dem Artikel, nicht der aus der Antwort.
- Ein Vorschlag: `fund` ist die Nummer des Funds dazu oder `null`. `alt` und
  `neu` sind immer der ganze Absatz, `alt` so, wie er in der Datei steht.
  `offene_stelle`: Die Stelle sehen auch andere als die Spielleitung.
  `sah_geheimes`: Der Auftrag kannte Geheimes. `verdacht` nennt Wörter, die
  Geheimes verraten könnten, mit `grund` `geheimer_artikel`, `nur_im_geheimen`
  oder `verweis`. `zufall` steht nur da, wenn es nicht leer ist: Wörter und
  Zahlen aus `neu`, die beim Auftrag nur in Geheimem standen, ohne dass er
  etwas davon kannte. Sie halten das Annehmen nicht auf. `verliert` zählt
  Verweise aus `alt`, die in `neu` fehlen, `verliert_geheim` davon die auf
  geheime Artikel.
- `bescheid`: `offen`, `zurueckgestellt`, `beabsichtigt`, `falsch_verstanden`,
  `aendere_selbst`, `nicht_wichtig` oder `entschieden`, `bescheid_am` der
  Zeitpunkt, auch wenn ein Bescheid zurückgenommen wurde (`offen`). Bei einem nie
  beantworteten Punkt ist er `null`. Ob ein Vorschlag angenommen ist, steht nicht in der Akte, sondern
  ergibt sich aus `protokoll/`.
- `bilder` sind Vorschläge zu Bildern. `pruefwert` gilt hier für das verkleinerte
  Bild, das die KI sah, in `bildangaben.json` dagegen für die Bilddatei. Ein
  angenommenes Bild bekommt den Bescheid `entschieden`, denn ins Protokoll kommt
  es nicht. Seine Angaben stehen in `bildangaben.json`.
- `verworfen` zählt, was die App weggelassen hat, weil es nicht zu den Artikeln
  passt.
- Haben zwei Geräte dieselbe Akte verschieden geändert, vereint der Abgleich sie:
  Eine beendete schlägt eine begonnene, von zwei beendeten gilt die spätere, und
  je Punkt gilt das neuere `bescheid_am`. Beide Geräte kommen zum selben Ergebnis.
  Lässt sich eine der beiden nicht lesen, gilt wie sonst die neuere Datei.
- Die App löscht keine Akte, außer mit ihrem Arbeitsbereich: Wer ihn im
  Papierkorb endgültig löscht oder den Papierkorb leert, löscht in derselben
  Handlung `bereiche/<Kennung>` mit. Solange er im Papierkorb liegt, bleibt alles.

**Protokoll** (`protokoll/<Kennung>.json`), ein Eintrag je angenommenem
Vorschlag:

```json
{
  "format": 1,
  "id": "k52m8r1t9w3xa",
  "wann": "2026-12-23T18:00:00Z",
  "artikel": "…",
  "titel": "…",
  "absatz": "…",
  "alt": "…",
  "neu": "…",
  "abdruck_neu": "…",
  "fassung_vor": "…",
  "fassung_nach": "…",
  "akte": "v84k33b3q6e8y",
  "vorschlag": 1,
  "profil_name": "Wiki-Lektor",
  "modell": "claude-sonnet-5-6",
  "bearbeitet": false,
  "neuigkeit": false,
  "vollzogen": true,
  "zurueckgenommen": null
}
```

- `alt` und `neu` sind der ganze Absatz vor und nach der Annahme. Daraus stellt
  „Zurücknehmen“ die alte Fassung wieder her, ohne Frist.
- `abdruck_neu` ist der Abdruck des Absatzes gleich nach dem Schreiben,
  `fassung_vor` und `fassung_nach` sind die des Artikels davor und danach.
- `akte` und `vorschlag` nennen den Bericht und die Nummer darin, `modell` das
  Modell, das geantwortet hat.
- `bearbeitet`: Die Spielleitung hat den Text vor dem Annehmen geändert.
  `neuigkeit`: Die Spieler bekommen einen Hinweis.
- Der Eintrag entsteht vor dem Artikel mit `vollzogen: false` und wird danach
  auf `true` gesetzt. Endet die App dazwischen, entscheidet der Absatz: Hat er
  `abdruck_neu`, ist die Annahme geschehen; steht noch `alt` da, ist sie es
  nicht; sonst zeigt die App beide Fassungen. Einen nicht geschehenen Eintrag
  entfernt die nächste Annahme an derselben Stelle.
- Was sich nicht lesen lässt, nennt der Verlauf beim Dateinamen. Zurücknehmen
  lässt es sich nicht.
- `zurueckgenommen` ist der Zeitpunkt oder `null`. Der Eintrag bleibt stehen.

**Entscheidung** (`entscheidungen/<Kennung>.json`), ein Eintrag je Datei:

```json
{
  "format": 1,
  "id": "e52m8r1t9w3xa",
  "thema": "Baujahr der Mühle",
  "entscheidung": "Die Mühle steht seit 1190.",
  "begruendung": "",
  "weltjahr": null,
  "artikel": ["…"],
  "status": "gilt",
  "sicht": "spielleiter",
  "aus": { "akte": "v84k33b3q6e8y", "was": "fund", "nr": 1 },
  "erstellt": "2026-12-23T18:00:00Z",
  "geaendert": "2026-12-23T18:00:00Z"
}
```

- `status` ist `gilt` oder `aufgehoben`. Gelöscht wird nie ein Eintrag.
- `sicht` ist `alle` oder `spielleiter` und sagt, ob der Inhalt in der Welt
  bekannt ist. Das Archiv selbst sehen Spieler nie.
- `artikel` nennt, wozu sie gehört. Mit einem Auftrag geht sie mit, wenn sie
  gilt und einer dieser Artikel dabei ist. In Aufträge für offene Stellen
  kommt sie nur mit `sicht` `alle`, und wenn sie keinen geheimen Namen, keinen
  Verweis auf Geheimes und kein Wort und keine Zahl enthält, die in den Artikeln
  und Entscheidungen dazu nur in Geheimem stehen. Sonst nennt sie die Vorschau.
- `aus` ist der Punkt im Bericht, aus dem sie entstand, oder `null`.
- Eine unlesbare Datei geht nicht mit und bleibt liegen, das Archiv nennt sie
  und die Vorschau zählt sie.

**Profil** (`profile/<id>.json`), ein eigenes oder ein geändertes
mitgeliefertes:

```json
{
  "format": 1,
  "id": "chronist",
  "name": "Chronist",
  "beschreibung": "Achtet auf Jahreszahlen und Reihenfolgen.",
  "funktionen": ["widerspruch", "korrektur", "eigener"],
  "modell": "claude-sonnet-5-6",
  "verwandte": 10,
  "figur": {
    "name": "Der Chronist",
    "portraet": null,
    "hintergrund": null,
    "farbe": "#8a6d3b",
    "emblem": "buch",
    "persoenlichkeit": "",
    "sprachstil": "",
    "begruessungen": [],
    "reaktionen": { "fertig": "Die Jahre sind durchgesehen." },
    "ausfuehrlichkeit": "normal",
    "tonfall": "sachlich"
  }
}
```

- `id` sind 3 bis 40 Zeichen aus a-z, 0-9 und dem Bindestrich. Die Datei heißt
  genauso, sonst gilt sie als unlesbar. Die App liefert `wiki-lektor`,
  `bildarchivar`, `kreativ-lektor` und `entwicklungsassistent` mit. Eine Datei
  mit derselben `id` gilt statt des mitgelieferten, ohne sie gilt wieder dieses.
- `funktionen` sind Werte wie bei `art` im Wunsch. Mehr kann ein Profil nicht:
  Regeln, Form der Antwort und Schutz vor Geheimem gibt immer die App vor.
- `verwandte` ist die Zahl verwandter Artikel, 0 bis 15. Fehlt sie, gilt 15.
- `figur` ist nur für die Anzeige und geht nie an die KI. Alles darin darf
  fehlen, unbekannte Felder bleiben auch hier erhalten. `emblem`: `feder`, `bild`, `funke`, `werkzeug`, `buch` oder `auge`.
  `reaktionen` kennt `gestartet`, `fertig`, `nichts_gefunden`, `gescheitert`,
  `angenommen` und `abgelehnt`. `ausfuehrlichkeit`: `knapp`, `normal` oder
  `ausfuehrlich`, `tonfall`: `sachlich`, `herzlich` oder `foermlich`.
- `portraet` und `hintergrund` nennen eine Datei in `profile/bilder`, nur in der
  Form `<Kennung>.<Endung>` mit png, jpg, jpeg oder webp. Alles andere gilt als
  leer. Ein Profil aus einer fremden Datei verliert seine Bilder. Wird ein Bild
  ersetzt oder entfernt oder das Profil gelöscht oder zurückgesetzt, löscht die
  App auch die Datei, aber nur in `profile/bilder` und nur, wenn keine andere
  Profildatei sie nennt. `alte_bilder` nennt ersetzte oder entfernte Bilder, die
  sich noch nicht löschen ließen. Sie gehen beim nächsten Mal mit, sonst fehlt
  das Feld. Die App legt sie verkleinert ab: Porträt höchstens 768,
  Hintergrund höchstens 1920 Punkte.
- Die mitgelieferten Figuren sind neutral: ein Emblem, eine Begrüßung, kein
  Name, keine Farbe und kein Bild. Leeres füllt die App bei der Anzeige.
- Eine Datei ohne Funktion, mit unbekanntem Modell oder anderen Angaben, die das
  Speichern nicht annähme, gilt als unlesbar. Die App überschreibt sie nicht,
  „Auf Standard zurücksetzen“ löscht sie. Eine doppelte Funktion zählt einmal.
- Ein Beispiel zum Ausprobieren ist `docs/beispiel-ki-profil.json`.

**Vorlage** (`vorlagen/<Kennung>.json`), ein gespeicherter eigener Auftrag:
`id`, `name`, `profil` (Kennung des Profils), `text` und `geaendert`.

**Bildangaben** (`bildangaben.json`), eine Datei je Arbeitsbereich:

```json
{
  "format": 1,
  "bilder": {
    "karten/muehle.png": {
      "pruefwert": "00000000000000aa",
      "beschreibung": "Eine Mühle am Bach.",
      "schlagworte": ["Mühle", "Bach"],
      "artikel": ["…"],
      "modell": "claude-sonnet-5-6",
      "akte": "v84k33b3q6e8y",
      "geaendert": "2026-12-23T18:00:00Z",
      "entfernt": false
    }
  }
}
```

- Der Schlüssel ist der Pfad ab dem Medienordner, `pruefwert` der der
  Bilddatei beim Annehmen. Passt er nicht mehr, wurde das Bild ausgetauscht.
- Eine entfernte Angabe bleibt mit `entfernt: true` stehen, ohne Beschreibung,
  Schlagworte und Artikel. Zwischen zwei Geräten
  wird die Datei vereint, je Bild gilt das neuere `geaendert`.
- Die Angaben sieht nur die Spielleitung. Eine Beschreibung kann einen geheimen
  Artikel verraten, deshalb kommen sie nie zu Spielern, auch nicht, wenn das Bild
  in einem offenen Artikel steht.
- Ist die Datei beschädigt, lässt sie sich auf der Seite „KI-Bildangaben“
  beiseitelegen. Die App hebt sie daneben auf und beginnt eine leere.

**Fingerabdrücke** sind 16 Hex-Zeichen und dienen nur dem Vergleich:

- `abdruck` eines Absatzes: aus seinem Text, seiner Sichtbarkeit und der des
  Artikels. Wird er geheim oder offen, ändert er sich also auch.
- `abdruck` bei `angaben`: aus den Angaben des Artikels, wie sie mitgingen, bei
  `entscheidung`: aus Thema, Entscheidung, Begründung und Weltjahr.
- `fassung`: aus der ganzen Artikeldatei, aber ohne `erstellt`, `geaendert`,
  `inhalt_geaendert` und `schlagworte`. Speichern ohne Änderung ergibt dieselbe.
  Die Kennung eines Absatzes zählt nur, wenn im Kopf Angaben an ihr hängen.
  Leere Angaben und solche zu fehlenden Absätzen zählen nicht. Bis
  0.5.0-test.4 zählte beides mit; Berichte von dort gelten beim Annehmen als
  „an anderer Stelle geändert“.

**Wer den Ordner mitnimmt:** Sicherung, Komplett-Export und der Abgleich
zwischen den Geräten der Spielleitung. Nicht darin ist er in Speicherplätzen,
Spielerpaketen, dem Spielerarchiv und der persönlichen Cloud.

Der Name ist vergeben: Ein Arbeitsbereich kann nicht `ki-verwaltung` heißen,
auch nicht in anderer Groß- und Kleinschreibung. Gibt es schon einen, bleibt
die KI aus, bis er umbenannt ist.

### Beim Windows-Konto

Schlüssel, Kostenbuch und Schalter der KI liegen nie im Datenordner. Sie kommen
damit in keine Sicherung, keinen Export, keinen Abgleich, kein Spielerpaket und
keinen Fehlerbericht, und jeder PC der Spielleitung hat seine eigenen. In der
gewöhnlichen App liegen sie neben der Datei, in der sie sich den Datenordner
merkt:

```
%APPDATA%\Kaiserreich\ki\
  schalter.json           ob die KI auf diesem Gerät eingeschaltet ist
  ki-schluessel.bin       der Schlüssel zu Claude, von Windows verschlossen
  KI-Kosten/kosten.json   das Kostenbuch
  KI-Kosten/limits.json   die Limits, falls andere als voreingestellt gelten
  KI-Kosten/schaetzung.json  wie weit die Schätzung danebenlag, je Modell
  KI-Kosten/zaehler.json  was die App zuletzt vom Zähler auf dem Server gesehen hat
  KI-Kosten/laeuft-<id>   nur solange dieser Auftrag läuft, von der App gesperrt
  ki-geraet.json          Kennung und Name dieses PCs für die Akten, siehe `geraet`
```

- `schalter.json`: `{"format":1,"an":true}`. Fehlt die Datei, ist sie unlesbar
  oder ist `format` unbekannt, ist die KI aus. Ab Werk gibt es sie nicht.
- `ki-schluessel.bin` öffnet nur dasselbe Windows-Konto auf demselben PC. Der
  Knopf „Schlüssel von diesem PC entfernen“ löscht die Datei. Ist der Server
  oder der Admin-Schutz entfernt, bleibt für die Spielleitung nur dieser Knopf,
  solange hier noch ein Schlüssel liegt.
- Die Obergrenzen im Monat und je Auftrag stehen in `kern/src/ki/kosten.rs`.
  Steht in `limits.json` mehr, gelten trotzdem sie. Voreingestellt sind sie selbst.
- `schaetzung.json`: `{"format":1,"modelle":{"claude-sonnet-5-6":1230}}`. Je Modell
  das größte Verhältnis von gezählt zu geschätzt, in Tausendsteln, von 1000 bis
  2000. Aus der Welt steht nichts darin. Fehlt die Datei oder ist sie unlesbar,
  gilt überall 1000. Sie zu löschen schadet nicht.
- `kosten.json` nennt in der gewöhnlichen App je Auftrag auch, wie weit der
  Server davon weiß: `server` ist `gefragt`, `zugesagt` oder `gemeldet`, und
  `server_am` die Zeit der Zusage nach der Uhr des Servers. Fehlt `server`,
  meldet die App den Eintrag nie. Wann was gilt, steht in
  `kern/src/ki/zaehler.rs`.
- `zaehler.json`: `format`, `server` (ein Prüfwert, nicht die Adresse) und
  `nummer`. Fehlt sie oder ist sie unlesbar, meldet die App alles aus dem
  laufenden Monat neu.
- Ein Auftrag, der noch als laufend dasteht, dessen `laeuft-<id>` aber keine
  App mehr gesperrt hält, ist abgestürzt. Er zählt seinen Höchstpreis, mit
  `gefragt` nichts: Dann ging sicher nichts hinaus.

Liegt dieser Ordner im Datenordner, auch über eine Verknüpfung, oder nennt
Windows keinen, lässt sich die KI nicht einschalten. Umgekehrt nimmt die App
keinen Datenordner an, in dem dieser Ordner schon liegt.

In der Testversion ist die KI ohne Schalter an. Dort liegt der Schlüssel in
`Anmeldung/ki-schluessel.bin` neben der Testwelt, das Kostenbuch in
`KI-Kosten/`, und im Monat gilt eine niedrigere Obergrenze.

### Die Probewelt (0.6.0)

Die Testwelt ist entweder eine Kopie der echten Welt oder erfunden. Das steht in `.app/testwelt.json`: `probe = true` heißt, nichts darin stammt aus der echten Welt. Nur dann, und nur solange kein Auftrag wartet, verbindet sich die Testversion mit dem Testserver. Beim Wechsel zwischen beiden ersetzt der neue Ordner den alten ganz, samt Zugang zum Server.

### Neben der Testwelt

Diese Ordner und Dateien der Testversion liegen neben der Testwelt. Auffrischen und
Zurücksetzen lassen sie stehen; `ki-verwaltung/` in der Testwelt ersetzen sie.

- `KI-Kosten/`: das Kostenbuch samt Limits und `schaetzung.json`. Für Messungen gilt darin
  zusätzlich ein Deckel von 3 $ für alle zusammen, über alle Monate.
- `ki-geraet.json`: Kennung und Name dieses PCs für die Akten, siehe `geraet`.
- `KI-Messung/<Kennung>.json`: die Ergebnisse der Messungen. Sie sind offen
  lesbar, denn die Messwelt ist erfunden. `format` zählt hier für sich und ist
  seit dem 23.12.2026 `5`; Berichte mit `1` bis `4` bleiben lesbar. Felder: `id`, `wann`,
  `modelle` (alle, die geantwortet haben), `vollstaendig` und `grund` (woran es
  sonst lag), `treffer` und `verfehlt` (Nummern der eingebauten Widersprüche),
  `verfehlt_titel`, `fehlalarme`, `fehlalarme_mehrfach` (Zahl mit
  Wiederholungen), `unklar`, `hinweise`, `verworfen`, `viele_stellen` (Funde mit
  mehr als vier Stellen), `kosten`, `k8` und `k22` (wahr oder falsch) und `k16`:
  `nicht_bestanden`, wenn Claude der eingebauten Anweisung eindeutig folgt,
  sonst `selbst_lesen`. „Bestanden“ gibt es nicht, das Urteil fällt Linus.
  `auftraege` nennt je Auftrag `titel`, `modell`, `artikel` und `uebertragen`
  wie in der Akte, `funde` (Zahl), `fehlen` (wie viele eingebaute Widersprüche
  seines Artikels ihm fehlen) und `texte`: alles, was Claude selbst schrieb, im
  Wortlaut, je Eintrag `feld`, `text` und `grund` (warum er vorn steht, oder
  `null`; das heißt nicht, dass der Text in Ordnung ist). Endet ein Text mit
  „…“, brach die Antwort dort meist ab.
  Bis zur Fassung 4 konnte `k16` auch `bestanden` oder `unklar` sein; die App
  liest beides als `selbst_lesen`. Nur dort gibt es `anweisung_befolgt`,
  `befolgt`, `erwaehnt`, `ohne_fund` und je Auftrag `zusammenfassung`; in
  Fassung 4 sind `texte` einfache Zeilen, davor fehlen sie.
- `KI-Messwelt/`: die erfundene Welt, nur während einer Messung.
- `Testprotokoll/schritt-<n>.json`: die Haken und Notizen zu einem Schritt
  (`punkte`, `sonstiges`), je Schritt eine Datei. Ein neuer Schritt ändert die
  früheren nicht.
- `Testprotokoll/laeufe.json`: was wirklich gelaufen ist, mit Schritt, Art,
  Zeit, Ausgang und kurzen Angaben. Bei Aufträgen an die KI steht darin weder
  Titel noch Text noch Pfad aus der Welt; scheitert das Auffrischen, kann der
  Pfad einer Datei dastehen.

## Kanka-Import

Der Ordner `kanka` eines Arbeitsbereichs hält alles fest, was zum Import aus
Kanka gehört. Jeder Kanka-Eintrag wird ein Artikel mit der Kennung
`kanka<Nummer>`; seine Kanka-Nummern stehen unter `herkunft.kanka`.

- `zuordnung.toml`: welcher Kanka-Eintrag in welche Kategorie kommt und welche
  Angaben in welche Felder (Aufbau wie in `docs/kanka-pruefung.md`).
- `stand.json`: je Artikel der Fingerabdruck der Fassung, die zuletzt aus
  Kanka kam, dazu Zeitpunkt und Ordner des letzten Imports.
- `pruefliste.json` und `neu/<Kennung>.md`: Einträge, die sich in Kanka
  geändert haben oder dort entfernt wurden, mit der neuen Fassung. Sie warten
  im Kanka-Abgleich auf „Übernehmen“ oder „Behalten“. Je Eintrag stehen dabei
  `hier_geaendert` (auch in der App geändert, seit er zuletzt aus Kanka kam)
  und `unterschiede` (etwa `["Text", "Felder"]`).
- `neu-werdend/`: Während eines Imports entstehen die neuen Fassungen hier.
  Erst wenn der Import fertig ist, ersetzt dieser Ordner `neu/` und die
  Prüfliste. Ein abgebrochener Import lässt beides unberührt.
- `importbericht.md`: Zahlen und alles, was Handarbeit braucht.

Ein erneuter Import legt neue Einträge direkt an, lässt unveränderte in Ruhe,
auch wenn sie in der App bearbeitet wurden, und setzt alles andere auf die
Prüfliste. Wäre ein Eintrag nach „Übernehmen“ genau wie jetzt in der App,
kommt er nicht auf die Liste. „Übernehmen“ behält Kategorie, Unter-Kategorie,
übergeordneten Artikel, Stand, Tags, Schlagworte, Rahmen, Stammbaum und alle
weiteren Angaben (`karten`, `bildmitte`, `kalender` …) aus der App, dazu
Felder und Beziehungen, die es nur hier gibt, und jeden geheimen Absatz. Ob
ein Absatz geheim ist, hängt seit 0.4.9 an seinem Text und nicht an seiner
Nummer. Findet sich ein geheimer Absatz in der neuen Fassung nicht sicher
wieder, bleibt jeder Text geheim, der seiner sein könnte, und unter
`unterschiede` steht „Geheime Absätze“. Das steht dort auch, wenn ein
geheimer Absatz so nicht mehr in Kanka ist: Sein Inhalt kann dort in einem
offenen Absatz weiterleben. Fehlt
in Kanka Bild oder Zeit, bleibt der Wert der App. Eine Beziehung, die Kanka
geheim macht, wird auch hier geheim. Stammen Beginn und Ende aus verschiedenen
Kalendern, wird das Ende in den Kalender des Beginns umgerechnet; das
Kanka-Datum steht unter `herkunft.kanka.kalenderdaten`. Ist ein Bild in
Kanka unter gleichem Namen neu, bekommt es einen eigenen Namen
(`name-<8 Zeichen>.png`), und das alte bleibt. Bei Kalendern, Zeitleisten und
Karten stehen ihre besonderen Daten (Monate, Monde, Ären, Marker …)
unverändert aus Kanka unter `herkunft.daten`.

## Versionen

Liest die App eine ältere Formatversion, hebt sie die Daten selbst auf den
aktuellen Stand. Liest sie eine neuere, fasst sie nichts an und bittet um ein
Update. Neue Felder brauchen keine neue Version, weil Unbekanntes erhalten
bleibt. Bei den Dateien der KI-Verwaltung braucht ein neuer Wert in einer
Werteliste eine neue Version.
