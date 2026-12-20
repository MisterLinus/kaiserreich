# Der Server

Stand 20.12.2026, Phase 3 Schritt 12b. Ein Netcup VPS 500 G12.5 mit Debian 13,
64 GB (62 GB nutzbar), ohne Backup von Netcup. Die Daten sichert die App der
Spielleitung täglich auf ihren PC (siehe `datenformat.md`, „Server“).

| | |
|---|---|
| Adresse | https://kaiserreich-pen-and-paper.de |
| IPv4 | 89.58.35.102 |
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

Netcup sperrt ab Werk ausgehende Mail-Anschlüsse (Regelgruppe „netcup Mail block“ im Server Control Panel unter Firewall). Linus hat sie am 20.12.2026 gelöscht, damit die Reset-Mails über smtp.protonmail.ch:587 hinausgehen. Nach einem Neuaufsetzen dort nachsehen.

## Das gemeinsame Archiv

Seit Schritt 12c liegen unter `/var/lib/kaiserreich/daten/spielerarchiv/` die verschlossenen Teile des Wikis für die Spieler (bei rund 2 GB Bildern gut 2 GB). Der Dienst kann keinen davon lesen. Die Rück-Sicherung holt die Teile einzeln über `/admin/archiv/teile` und den Rest über `/admin/sicherung/klein`; beim Zurückspielen kommt beides wieder zusammen.

## Den Dienst neu bauen und einspielen

```
cargo build --release -p kaiserreich-dienst --target x86_64-unknown-linux-musl
scp target/x86_64-unknown-linux-musl/release/kaiserreich-dienst root@89.58.35.102:/root/
ssh root@89.58.35.102 "install -m 755 /root/kaiserreich-dienst /usr/local/bin/ && systemctl restart kaiserreich-dienst"
```

Vor jeder Änderung am Server legt Linus im Netcup Server Control Panel einen
Snapshot an.

## Den Admin-Schlüssel eintragen

Die App zeigt unter Einstellungen › Server den Fingerabdruck ihres Schlüssels.
Er gehört nach `admin = "…"` in `/etc/kaiserreich/dienst.toml`, danach
`systemctl restart kaiserreich-dienst`. Ein Fingerabdruck ist kein Passwort.

## Nach einem Neuaufsetzen

1. Server wie oben einrichten (die Dateien in `dienst/einrichtung/`).
2. Fingerabdruck eintragen, `apt install msmtp`.
3. In der App unter Einstellungen › Server bei einem Stand „Auf den Server
   zurückspielen“. Der Dienst nimmt ihn nur an, solange er leer ist.
