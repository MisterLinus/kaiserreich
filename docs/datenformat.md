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
  sitzung.toml                zuletzt offene Tabs des Hauptfensters und die
                              gelösten Fenster mit Tabs und Platz
  hintergruende/              eigene Hintergrundbilder der App
  musik/hauptmenue/           Musik für das Hauptmenü
  bildschirmschoner/          eigene Bilder und Videos des Bildschirmschoners
  papierkorb/                 Gelöschtes, das zu keinem Arbeitsbereich gehört:
                              ganze Arbeitsbereiche, Bilder des Bildschirmschoners
  World of Empire/            ein Arbeitsbereich (Welt, Kampagne, Schreibprojekt)
    arbeitsbereich.toml       Name, Art, Kennung, Formatversion und die
                              eigenen Einstellungen des Bereichs
    artikel/                  alle Artikel als Markdown-Dateien, Unterordner frei
    medien/                   Bilder, Musik, Videos
    hauptmenue/               Bilder und Videos, die das Hauptmenü zeigt
    speicherplaetze/          bis zu fünf Speicherplätze des Arbeitsbereichs
                              (platz-1.zip bis platz-5.zip)
    papierkorb/               Gelöschtes aus diesem Arbeitsbereich
```

Ordner- und Dateinamen dienen nur dem Menschen. Die App findet alles über
Kennungen. Umbenennen und Verschieben im Explorer bricht deshalb keinen Link.
Benennt man einen Arbeitsbereich in der App um, zieht sein Ordner mit. Klappt
das einmal nicht, etwa weil Windows eine Datei darin festhält, bleibt der alte
Ordnername stehen und die App weist darauf hin.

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

## Sicherungen

Sicherungen liegen bewusst **außerhalb** des Datenordners, in einem zweiten
Ordner. Ohne eigene Wahl ist das `Dokumente/Kaiserreich-Sicherungen`, im
Stick-Modus `Kaiserreich-Sicherungen` neben der `kaiserreich.exe`.

```
<Sicherungsordner>/
  daten-<Kennung des Datenordners>/
    sicherung-20261214-150322-start.zip   Anlass: start, ende, hand oder vorher
    medien/                               Spiegel aller Bilder, Musik, Videos
```

- Jedes Archiv enthält alle Textdateien des Datenordners (Einstellungen,
  Arbeitsbereiche, Artikel, Papierkorb-Einträge) und einen Beleg
  `sicherung.toml` mit Zeitpunkt, Anlass, Prüfsumme und der Liste der Medien.
- Bilder, Musik und Videos liegen im Unterordner `medien` nur einmal. Was
  in keiner verbliebenen Sicherung mehr vorkommt, räumt die App dort von selbst
  weg, ebenso halbe Kopien einer abgebrochenen Sicherung. Ist eine Sicherung
  nicht lesbar, bleibt vorsichtshalber alles liegen.
- Nach dem Schreiben liest die App das Archiv vollständig zurück und prüft es
  (Selbsttest). Erst dann gilt die Sicherung als gelungen.
- Beim Start und beim Schließen entsteht nur dann eine neue Sicherung, wenn
  sich seit der letzten etwas geändert hat.
- Es bleiben 30 Archive (einstellbar, 5 bis 200), ältere räumt die App weg.
- Vor dem Zurückspielen sichert die App den jetzigen Stand mit dem Anlass
  `vorher`.
- Mit `videos = false` unter `[sicherung]` bleiben Videos draußen.
- `schutz.toml` wird mitgesichert, beim Zurückspielen aber nie überschrieben
  oder gelöscht. Nur wenn der Datenordner keinen Admin-Schutz hat, kommt sie
  aus der Sicherung zurück.
- Gesichert wird, was auf der Platte liegt. Verschlüsselte Dateien bleiben in
  der Sicherung verschlüsselt.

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

Ohne diese Datei lassen sich verschlüsselte Daten nicht mehr öffnen.

### Verschlüsselte Dateien

Ist die Verschlüsselung an, liegt jede Datei des Datenordners verschlüsselt
vor. Ausgenommen sind `kaiserreich.toml`, `schutz.toml`,
`einstellungen.toml`, `sitzung.toml`, `einstellungsprofile/` und `.app/`.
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

## Speicherplätze

- **Einstellungen:** `einstellungsprofile/platz-N.toml`, eine Kopie der
  Einstellungen samt Name und Zeitpunkt.
- **Arbeitsbereich:** `<Arbeitsbereich>/speicherplaetze/platz-N.zip` mit allen
  Textdateien des Arbeitsbereichs und einem Beleg `speicherplatz.toml`. Medien
  sind nicht enthalten. Beim Laden behält der Arbeitsbereich Name und Kennung.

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
typ: charakter
sicht: alle
stand: Altstand
tags: [Märtyrer]
zeit: { von: 1186, bis: 1215-07-34 }
felder:
  geschlecht: Männlich
  titel:
    - wert: Herr von Süßwäldchen
      zeit: { von: 1202, bis: 1211 }
    - wert: Heimlicher Spion
      sicht: spielleiter
absaetze:
  geheim1: { sicht: spielleiter }
  krieg11: { zeit: { von: 1211-03-05 } }
herkunft:
  kanka: { entity: 7038164 }
erstellt: 2024-12-16T20:40:35Z
geaendert: 2024-12-16T21:02:58Z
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
| `titel`, `typ` | Anzeigename und Artikeltyp; der Typ ist frei wählbar |
| `sicht` | Geheimnisstufe: `alle`, `spielleiter` oder `{ spieler: [...], gruppen: [...] }`. Fehlt sie, gilt `spielleiter` |
| `stand` | Bearbeitungsstand, frei |
| `uebergeordnet` | Kennung des übergeordneten Artikels |
| `zeit` | wann es den Gegenstand in der Welt gibt: `von`, `bis`, wahlweise `kalender` |
| `felder` | frei definierbare Angaben. Schlichter Wert oder Liste von Angaben mit eigener `zeit` und `sicht` |
| `absaetze` | Geheimnisstufe und Gültigkeit einzelner Absätze, nach Absatz-ID |
| `herkunft` | woher der Artikel stammt, etwa Kanka-Nummern |
| alles andere | bleibt beim Speichern unverändert erhalten |

**Weltdaten** sind Jahr, Monat und Tag als Zahlen, weil die Welt eigene
Kalender hat: `1215`, `1215-07` oder `1215-07-34`. Gelesen wird auch `34.7.1215`.

**Absätze** sind durch Leerzeilen getrennte Blöcke: Text, Überschrift, Liste,
Tabelle oder Codeblock. Fehlt eine Absatz-ID, vergibt die App sie beim
nächsten Speichern.

## Versionen

Liest die App eine ältere Formatversion, hebt sie die Daten selbst auf den
aktuellen Stand. Liest sie eine neuere, fasst sie nichts an und bittet um ein
Update. Neue Felder brauchen keine neue Version, weil Unbekanntes erhalten
bleibt.
