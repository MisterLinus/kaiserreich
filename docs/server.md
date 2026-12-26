# Der Server

Stand 20.12.2026, Phase 3 Schritt 12b. Ein Netcup VPS 500 G12.5 mit Debian 13,
64 GB (62 GB nutzbar), ohne Backup von Netcup. Die Daten sichert die App der
Spielleitung täglich auf ihren PC (siehe `datenformat.md`, „Server“).

| | |
|---|---|
| Adresse | https://kaiserreich-pen-and-paper.de |
| IPv4 | steht nicht hier, siehe unten |
| Von außen offen | 22 (Verwaltung, nur mit Schlüssel), 443 (HTTPS) |

## Was darauf läuft

- **kaiserreich-dienst** (`dienst/` in diesem Repo): eine einzige, statische
  Datei unter `/usr/local/bin`. Er hört nur auf `127.0.0.1:8470`, läuft als
  eigener, rechteloser Nutzer (systemd `DynamicUser`) und schreibt nur nach
  `/var/lib/kaiserreich`. Einstellungen in `/etc/kaiserreich/dienst.toml`.
- **Caddy** aus Debian nimmt HTTPS an und holt das Zertifikat selbst über
  Anschluss 443. Unverschlüsseltes wird nicht umgeleitet, sondern abgelehnt.
- **msmtp** verschickt die Mails für „Passwort vergessen“. Den Zugang trägt
  die Spielleitung in ihrer App ein; er liegt in `/var/lib/kaiserreich/`
  neben `zustand.toml` (nur für den Dienst lesbar), nicht in der
  Rück-Sicherung. Nach einem Neuaufsetzen trägt sie ihn neu ein.
- **nftables** verwirft alles außer 22 und 443 (und dem Nötigsten an ICMP).
- **unattended-upgrades** spielt Sicherheitsupdates täglich ein; braucht ein
  Update einen Neustart, startet der Server um 4 Uhr neu. Dienst, Caddy und
  Firewall kommen danach von allein wieder.
- SSH nimmt nur Schlüssel an. Für Notfälle bleibt die Konsole im Netcup
  Server Control Panel.

Alle Dateien dazu liegen in `dienst/einrichtung/`, jede mit ihrem Platz auf
dem Server in der ersten Zeile.

## Firewall bei Netcup

Netcup sperrt ab Werk ausgehende Mail-Anschlüsse (Regelgruppe „netcup Mail block“ im Server Control Panel unter Firewall). Sie ist gelöscht, damit die Reset-Mails hinausgehen. Nach einem Neuaufsetzen dort nachsehen.

## Das gemeinsame Archiv

Seit Schritt 12c liegen unter `/var/lib/kaiserreich/daten/spielerarchiv/` die verschlossenen Teile des Wikis für die Spieler (bei rund 2 GB Bildern gut 2 GB). Der Dienst kann keinen davon lesen. Die Rück-Sicherung holt die Teile einzeln über `/admin/archiv/teile` und den Rest über `/admin/sicherung/klein`; beim Zurückspielen kommt beides wieder zusammen.

## Die persönliche Cloud

Seit Schritt 12e hat jedes Spielerkonto unter `/var/lib/kaiserreich/daten/cloud/<konto>/` ein Fach (`fach.json`), die Freigabe an die Spielleitung (`fuer-spielleitung.json`, immer verschlossen) und den Feed (`feed.json`, ohne Inhalte). Das Fach der Spielleitung liegt unter `cloud-spielleitung/`. Die Rück-Sicherung nimmt beides mit. Fächer gelöschter Konten räumt der Dienst noch nicht selbst weg.

## Der Abgleich zwischen den Geräten

Seit Schritt 12f liegt unter `/var/lib/kaiserreich/daten/geraete/` der Bund der Geräte der Spielleitung (`bund.txt`, mit dem Admin-Hauptschlüssel versiegelt), sein Stand (`stand.json`: Fassung und gebrauchte Teile) und der Kasten für ein neues Gerät (`kasten.json`: Salz, Fingerabdrücke der Prüfwerte, Schutzdatei und versiegelter Zugang). Die Teile selbst liegen bei denen des Spielerarchivs; das Aufräumen dort lässt sie stehen, und Teile, die jünger als ein Tag sind, auch dann, wenn noch kein Bund sie nennt (ein laufendes Hochladen nennt sie erst am Ende). Der Dienst kann nichts davon lesen. Ohne Anmeldung erreichbar sind nur `GET /geraete/salz` und `POST /geraete/kasten`, mit Bremse gegen Raten.

### Erst abgleichen, dann senden (0.4.9)

Hat die Spielleitung einen Server verbunden, schickt ein PC den Spielern von selbst erst etwas, wenn er seit der Anmeldung einmal ganz abgeglichen hat und der Server keinen neueren Stand der Geräte kennt. Das gilt für Konten, für Artikel und für das Abholen von Feedback; danach geht alles von selbst weiter. Nur „Änderungen senden“ und „Wiki für Spieler hochladen“ gehen nach einer Rückfrage auch vorher. Liegt auf dem PC noch etwas, das die anderen Geräte nicht haben, gleicht er vor jedem Senden zuerst selbst ab, auch beim Knopf: erst die eigenen Geräte, dann die Spieler. So kann kein anderes Gerät später einen älteren Stand schicken, ohne es zu merken. Gelingt dieser Abgleich nicht, geht von selbst nichts hinaus. Konten gehen bei „Trotzdem senden“ nie mit, und der Server behält dann auch Stände von Konten, die dieser PC nicht kennt. Ohne verbundenen Server ändert sich nichts.

Feedback von einem Konto, das dieser PC nicht kennt und das nicht gelöscht ist, bleibt auf dem Server, bis ein PC es öffnen kann.

Sperren, ein anderer Datenordner, Zurückspielen und Einspielen beenden einen laufenden Abgleich vor seiner nächsten Datei; auf einen Download wartet dabei niemand. Der nächste Abgleich macht dort weiter.

## Konten: Was der Dienst löscht (0.4.9)

Die App schickt mit `PUT /admin/konten` immer alle Konten (`konten`) und dazu die Kennungen der endgültig gelöschten (`geloeschte`). Der Dienst löscht nur, was in `geloeschte` steht und nicht zugleich in `konten`. `GET` und `PUT` antworten mit `kennt_geloeschte: true`.

| Ein Konto fehlt in `konten` | Was der Dienst tut |
|---|---|
| und steht in `geloeschte` | Er löscht es. Was sonst noch von ihm daliegt, geht nach 30 Tagen. |
| Liste mit `geloeschte` (ab 0.4.9) | Er behält es und vermerkt `fehlt_seit`. Für den Spieler ändert sich nichts. |
| Liste ohne `geloeschte` (App bis 0.4.8) | Er behält es, vermerkt `fehlt_seit` und lässt es ruhen (`ruht`): Es bleibt vollständig, aber niemand meldet sich damit an. Bei diesen Apps heißt Fehlen auch „gelöscht“. |

Steht das Konto wieder in einer Liste, entfallen beide Vermerke, und es ist wie vorher. Wird sein Name inzwischen neu vergeben, gilt bei der Anmeldung das Konto, das die Spielleitung kennt. Konten, die nur der Server kennt, zeigt die App unter Einstellungen › Spielerkonten als „Nur auf dem Server“; dort lassen sie sich ausdrücklich löschen. So wird auch endgültig, was mit einer App bis 0.4.8 gelöscht wurde.

Ein Dienst bis 0.4.8 löscht jedes Konto, das in der Liste fehlt. Darum fragt die App ab 0.4.9 vorher nach: Kennt ein solcher Dienst Konten, die hier weder da noch ausdrücklich gelöscht sind, schickt sie ihm keine Liste und sagt das. Am besten zuerst den Dienst aktualisieren, dann die App.

## Feedback der Spieler

Seit Schritt 12g liegt unter `/var/lib/kaiserreich/daten/feedback/<konto>/<kennung>.json` Feedback, das Spieler über den Knopf in der Fensterleiste schicken: mit dem Kontoschlüssel verschlossen, der Dienst kann es nicht lesen. Spieler können nur abgeben (`POST /spieler/feedback`, mit Sitzung), nie lesen. Die App der Spielleitung holt es alle 30 Sekunden ab (`GET /admin/feedback`, `GET /admin/feedback/<konto>/<kennung>`) und lässt es danach entfernen (`POST /admin/feedback/abgeholt`). Je Konto warten höchstens 40 Stück oder 200 MB; dieselbe Kennung zweimal bleibt eines.

## Zähler für den Jahresrückblick

Seit Schritt 13 liegt unter `/var/lib/kaiserreich/daten/zaehler/` je Spielerkonto eine Datei `<konto>.txt` und für die Spielleitung `spielleitung.txt`: der ganze Zählerstand einer Person, verschlossen (Spieler mit dem Kontoschlüssel, Spielleitung mit ihrem Cloudschlüssel), der Dienst kann ihn nicht lesen. `sammeln.json` hält den Schalter der Spielleitung. Spieler holen und ersetzen nur ihren eigenen Stand (`GET`/`PUT /spieler/zaehler`, mit Sitzung, höchstens 8 MB) und erfahren dabei den Schalter. Die App der Spielleitung liest alle Stände (`GET /admin/zaehler`), ersetzt ihren eigenen (`PUT /admin/zaehler/eigen`) und schaltet (`PUT /admin/zaehler/sammeln`).

## Zähler der KI-Kosten

Ab 0.5.0 zählt der Dienst die KI-Kosten aller Geräte der Spielleitung gemeinsam, in `/var/lib/kaiserreich/daten/ki/kosten.json`. Vor jedem Auftrag reserviert die App den Höchstpreis, danach meldet sie den wirklichen. Der Dienst sieht nur Kennung, Betrag, Monat und Zustand, keine Titel, Texte oder Modelle. Alle Wege verlangen den Admin-Schlüssel. Beträge sind ganze Milliardstel Dollar.

| Weg | Anfrage | Antwort |
|---|---|---|
| `GET /admin/ki/stand` | | der Stand: `nummer`, `jetzt`, `monat`, `limit`, `verbraucht`, `reserviert`, `frei` |
| `POST /admin/ki/reservieren` | `id`, `wann`, `hoechstens` | `zugesagt`, `grund` (`null`, `monat`, `betrag`, `abgeschlossen`), `stand` |
| `POST /admin/ki/melden` | `eintraege` mit `id`, `wann`, `hoechstens`, `kosten`, `zustand` (`laeuft`, `fertig`, `abgebrochen`, `frei`) | `stand` |
| `PUT /admin/ki/limit` | `limit` | `stand` |

- Zugesagt wird nur, wenn Verbrauchtes, Reserviertes und der neue Höchstpreis zusammen ins Limit passen. Die Obergrenze des Limits ist fest eingebaut und gilt ab Werk.
- Dieselbe Kennung mit demselben Betrag bekommt dieselbe Zusage und zählt einmal. Mit anderem Betrag heißt es `betrag`, nach dem Ende des Auftrags `abgeschlossen`, auch wenn die Freigabe vor der Reservierung ankam.
- Eine Meldung wird nie abgelehnt, auch nicht über Limit oder Höchstpreis oder mit unbekannter Kennung. Von zwei Endpreisen bleibt der höhere. `abgebrochen` zählt den Höchstpreis, `frei` nichts.
- Es zählt der Monat der Reservierung in Weltzeit nach der Uhr des Servers. Nur bei nachgemeldeten unbekannten Kennungen gilt `wann`, aber nie ein künftiger Monat. Einträge, die älter als 13 Monate sind, verschwinden bei der nächsten Zusage.
- Geantwortet wird erst, wenn Datei und Ordner sicher auf der Platte sind.
- Ist die Datei beschädigt oder von einem neueren Dienst, antwortet er mit Fehler 500 und lässt sie unangetastet. Dann startet kein Auftrag. Nicht löschen, sondern aufheben und beiseitelegen. Ohne sie beginnt der Zähler bei null und beim Limit ab Werk; er stimmt erst wieder, wenn jedes Gerät seine Aufträge des Monats nachgemeldet hat.
- `nummer` steigt mit jeder Änderung. Ist sie kleiner als zuletzt gesehen, etwa nach einem zurückgespielten Snapshot, meldet eine App ihre Aufträge aus dem laufenden Monat neu. Das tut sie auch beim ersten Kontakt nach jedem Start, bei einem anderen Server und wenn der Dienst weniger zählt, als sie ihm schon gemeldet hat.
- Ein älterer Dienst antwortet auf diese Wege mit 404. Darum zuerst den Dienst erneuern, dann die App.

Die Uhr des Servers muss stimmen; `timedatectl` zeigt, ob sie abgeglichen wird.

## Was in der Rück-Sicherung liegt

Alles unter `/var/lib/kaiserreich/daten/`: `konten.json`, `spielerarchiv/`, `cloud/`, `cloud-spielleitung/`, `geraete/`, `feedback/`, `zaehler/`, `raetsel/`, `ki/` und `geloeschte.json`. Nicht dabei sind `zustand.toml` und der Mailzugang daneben sowie `/etc/kaiserreich/dienst.toml`.

## Ergebnisse von Kaiserle

Seit 0.4.6 liegt unter `/var/lib/kaiserreich/daten/raetsel/<Arbeitsbereich>-<ort|charakter>/<Tag>.json` je Konto ein verschlossenes Spiel (`daten`, Hex) und ob es beendet ist (`fertig`). Der Schlüssel liegt nur in den Apps, die mit dem Abgleich eine Rätseldatei bekommen haben; der Dienst kennt weder Lösung noch Tipps, nur Konto, Tag und „beendet“. Apps fragen und senden mit `POST /spieler/raetsel` (mit Sitzung) oder `POST /admin/raetsel` (Spielleitung).

- Ein beendetes Spiel ändert sich nie mehr. Ein angefangenes ersetzt nur, wer den letzten Stand kennt (`davor`).
- Die Ergebnisse der anderen kommen erst mit, wenn das eigene beendet ist, auch für die Spielleitung.
- Angenommen werden nur heute und die 7 Tage davor, nach deutscher Zeit.
- `POST /admin/raetsel/jahr` liefert der Spielleitung die beendeten Spiele vergangener Tage für den Jahresrückblick.

## Daten gelöschter Konten

Seit 0.4.3 sieht der Dienst beim Start und alle sechs Stunden nach, ob von gelöschten Konten noch etwas daliegt, und entfernt `cloud/<konto>/` und `zaehler/<konto>.txt` (seit 0.4.6 auch seine Rätselergebnisse) nach 30 Tagen (`geloeschte.json` hält den Beginn fest). Aktive Konten, der Stand der Spielleitung und wartendes Feedback bleiben. Ist `konten.json` unlesbar oder leer, geschieht nichts.

## Der Testserver (0.6.0)

Ein zweiter Dienst auf derselben Maschine für erfundene Daten, unter
`https://test.kaiserreich-pen-and-paper.de`. Seine Dateien in `dienst/einrichtung/`:
`kaiserreich-testdienst.service`, `testdienst.toml`, `kaiserreich-test-leeren` und der
zweite Block im `Caddyfile`.

- Eigenes Programm (`/usr/local/bin/kaiserreich-testdienst`), eigener rechteloser Nutzer,
  Anschluss 8471 nur auf der eigenen Maschine. Daten und Einstellungen des echten Dienstes sind
  für ihn unsichtbar, ins Netz kommt er nicht.
- Sein Speicher ist eine Datei fester Größe (`/var/lib/kaiserreich-test.img`, 5 GB), eingehängt
  unter `/var/lib/private/kaiserreich-test`. Ist sie voll, merkt der echte Dienst nichts davon.
  Dazu höchstens 512 MB Arbeitsspeicher und 60 % eines Kerns.
- Mails verschickt er nicht, sie landen als Dateien in seinem Ordner.
- Leeren: `kaiserreich-test-leeren`.
- Die gewöhnliche App lehnt seine Adresse ab. Die Testversion erreicht umgekehrt nur ihn, und nur
  mit der Probewelt.
- Ein Snapshot umfasst immer beide Dienste.

Einrichten:

```
fallocate -l 5G /var/lib/kaiserreich-test.img && mkfs.ext4 -q -m 0 /var/lib/kaiserreich-test.img
mkdir -p /var/lib/private/kaiserreich-test
echo "/var/lib/kaiserreich-test.img /var/lib/private/kaiserreich-test ext4 loop,nosuid,nodev,noexec,nofail 0 2" >> /etc/fstab
systemctl daemon-reload && mount /var/lib/private/kaiserreich-test
systemctl enable --now kaiserreich-testdienst
```

## Alte Versionen aussperren (0.6.0)

Steht in `dienst.toml` etwa `ab_version = "0.6.0"`, weist der Dienst ältere Apps der Spielleitung
mit „veraltet“ ab, bevor sie etwas holen oder ablegen. Übersicht und Rück-Sicherung gehen weiter.
Beim echten Dienst fehlt die Zeile bis 0.6.4. Für Spieler gilt wie bisher das Pflicht-Update.

## Den Dienst neu bauen und einspielen

```
cargo build --release -p kaiserreich-dienst --target x86_64-unknown-linux-musl
scp target/x86_64-unknown-linux-musl/release/kaiserreich-dienst root@<server>:/root/
ssh root@<server> "install -m 755 /root/kaiserreich-dienst /usr/local/bin/ && systemctl restart kaiserreich-dienst"
```

Vor jeder Änderung am Server entsteht ein Snapshot, seit dem 21.12.2026 automatisch
über ein Skript, das nur mit 0 endet, wenn er fertig ist; sonst wird nicht
eingespielt. Von den automatischen Snapshots bleiben die letzten 3, eigene fasst es
nie an (Linus, 21.12.2026). Skript, Zugang und Adresse liegen nur auf dem PC der
Spielleitung, nie im Repository.

Auf einem neuen PC braucht es dafür einmal `rustup target add x86_64-unknown-linux-musl`.
Die vorige Fassung bleibt als `/usr/local/bin/kaiserreich-dienst-vor-<schritt>` liegen;
zurück geht es mit `install -m 755 /usr/local/bin/kaiserreich-dienst-vor-0.4.0 /usr/local/bin/kaiserreich-dienst && systemctl restart kaiserreich-dienst`.

## Den Admin-Schlüssel eintragen

Die App zeigt unter Einstellungen › Server den Fingerabdruck ihres Schlüssels.
Er gehört nach `admin = "…"` in `/etc/kaiserreich/dienst.toml`, danach
`systemctl restart kaiserreich-dienst`. Ein Fingerabdruck ist kein Passwort.

## Nach einem Neuaufsetzen

Vorher die App auf allen anderen PCs der Spielleitung schließen und hier eine
Sicherung anlegen. Ab 0.5.0 löscht oder überschreibt der Abgleich nichts, wenn
der Server leer ist oder auf einem älteren Stand steht; er vereint. Eine App bis
0.4.9 hält dagegen für gelöscht, was dem Server fehlt, und Altes für neu: Sie
bleibt geschlossen, bis sie aktualisiert ist.

1. Server wie oben einrichten (die Dateien in `dienst/einrichtung/`).
2. Fingerabdruck eintragen, `apt install msmtp`.
3. In der App unter Einstellungen › Server bei einem Stand „Auf den Server
   zurückspielen“. Der Dienst nimmt ihn nur an, solange er leer ist.
4. Erst danach KI-Aufträge starten. Den Stand des KI-Zählers abzufragen legt
   nichts an, aber schon eine Reservierung oder Meldung füllt den Dienst, und
   das Zurückspielen geht nicht mehr. Dasselbe gilt für die Kontenliste, die
   die App der Spielleitung von selbst schickt, für den Abgleich zwischen den
   Geräten und für das Nachmelden der KI-Kosten, sobald sie den neuen Server
   erreicht: Schritt 3 darum gleich nach dem Eintragen des Fingerabdrucks
   erledigen.
5. Der KI-Zähler steht dann auf dem Stand der Sicherung. Was seither
   ausgegeben wurde, melden die Geräte nach, jedes seinen Teil.
6. Danach auf jedem PC der Spielleitung die Konflikte und die ersetzten Fassungen
   durchsehen. Was seit dem Stand der Sicherung gelöscht oder verschoben wurde,
   ist wieder da.
