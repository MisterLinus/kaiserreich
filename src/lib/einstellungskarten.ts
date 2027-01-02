// Je Karte der Einstellungen (0.5.6): für wen sie gilt und unter welchen
// anderen Wörtern die Suche sie findet. Eine neue Karte braucht hier einen
// Eintrag, das prüft ein Test.

/** pc: bleibt auf diesem PC. cloud: reist mit der Persönlichen Cloud, wenn sie
    an ist (`PERSOENLICHE` in kern/src/cloud.rs). geraete: gleicht sich mit den eigenen PCs ab. */
export type Geltung = "pc" | "cloud" | "geraete" | "wiki" | "konto" | "spieler";

export const GELTUNGSTEXT: Record<Geltung, string> = {
  pc: "Gilt auf diesem PC",
  cloud: "Gilt auf diesem PC, mit der Cloud auf allen deinen",
  geraete: "Gilt auf allen deinen PCs",
  wiki: "Gilt für dieses Wiki",
  konto: "Gilt für dein Konto auf jedem PC",
  spieler: "Gilt für alle Spieler",
};

export interface Kartenangabe {
  /** null: Hier gibt es nichts einzustellen, oder die Karte sagt es selbst genauer. */
  gilt: Geltung | null;
  /** Klein geschrieben, mit Leerzeichen getrennt. */
  auch?: string;
}

export const KARTEN: Record<string, Kartenangabe> = {
  // App-Design
  "Design und Vorschau": { gilt: "cloud", auch: "aussehen beispiel theme thema dunkelmodus darkmode dark mode nachtmodus hellmodus tiefenwald sternenregen sterne charakterbogen bogenstil valcon mylrie obsidian purpurne see bibliothek flammen rabenschwarz raben" },
  "Farben und Schrift": { gilt: "cloud", auch: "aussehen dunkelmodus darkmode dark mode nachtmodus hellmodus theme thema optik zoom font hintergrundbild tapete" },
  Lesen: { gilt: "cloud", auch: "lesbarkeit textfarbe barrierefrei zeilenlänge" },
  Grafik: { gilt: "cloud", auch: "verzierung optik holz buch pergament" },
  Bewegung: { gilt: "cloud", auch: "sparmodus performance leistung animationen animation effekte ruckeln langsam akku stromsparen" },
  Fenster: { gilt: "pc", auch: "vollbild randlos bildschirm monitor fullscreen" },
  // Start und Hauptmenü
  Startseite: { gilt: "cloud", auch: "autostart" },
  "Start und Assistent": { gilt: "cloud", auch: "startseite autostart einrichtung allgemeines" },
  Hauptmenü: { gilt: "cloud", auch: "musik ton lautstärke sound audio video 4k 1080p standbild" },
  "Hintergründe des Hauptmenüs": { gilt: "geraete", auch: "bilder videos wallpaper" },
  Bildschirmschoner: { gilt: "pc", auch: "screensaver leerlauf pause" },
  // Tastenkürzel
  Tastenkürzel: { gilt: "cloud", auch: "hotkeys hotkey shortcuts tastatur tastenkombination" },
  // Sicherung und Daten
  Sicherung: { gilt: "pc", auch: "backup backups sicherungskopie datenverlust" },
  "Rückfrage vor dem Laden": { gilt: "pc", auch: "bestätigung warnung nachfragen" },
  "Speicherplätze für Einstellungen": { gilt: "pc", auch: "profile profil vorlage spielabend wiederherstellen backup" },
  "Speicherplätze je Arbeitsbereich": { gilt: "wiki", auch: "wiederherstellen backup" },
  Datenordner: { gilt: "pc", auch: "speicherort pfad verzeichnis stick" },
  "Wiki-Texte": { gilt: "pc", auch: "markdown export claude chatgpt ki textdateien" },
  // Server und Geräte
  Server: { gilt: "pc", auch: "verbindung adresse online internet hosting" },
  "Pflicht-Update für Spieler": { gilt: "spieler", auch: "version mindestversion aktualisieren" },
  "Mail für „Passwort vergessen“": { gilt: "spieler", auch: "e-mail email smtp zurücksetzen" },
  "Abgleich mit deinen Geräten": { gilt: "pc", auch: "sync synchronisieren synchronisation zweiter pc laptop" },
  "Ältere Fassungen von deinen Geräten": { gilt: null, auch: "konflikt sync versionen" },
  "Persönliche Cloud": { gilt: "pc", auch: "sync synchronisieren favoriten notizen lesezeichen" },
  // Spieler
  "Meldungen über Spieler": { gilt: "pc", auch: "nicht stören benachrichtigungen hinweise stumm ruhe beamer popup" },
  "Dein Konto als Spielleitung": { gilt: "konto", auch: "name anzeigename benutzer" },
  Spielerkonten: { gilt: "spieler", auch: "benutzer nutzer account accounts einladung einladen mitspieler" },
  "Wiki auf dem Server": { gilt: "spieler", auch: "hochladen veröffentlichen senden freigeben upload" },
  "Was deine Spieler tun": { gilt: null, auch: "aktivität verlauf feed" },
  "Notizen der Spieler an dich": { gilt: null, auch: "nachrichten postfach" },
  Gruppen: { gilt: "spieler", auch: "rechte sichtbarkeit rollen kampagne" },
  "Einrichtungsassistent anpassen": { gilt: "spieler", auch: "ersteinrichtung willkommen" },
  Jahresrückblick: { gilt: "spieler", auch: "statistik statistiken wrapped" },
  // Sicherheit
  "Admin-Schutz": { gilt: "pc", auch: "sperren kennwort abmelden schloss" },
  "Admin-Passwort": { gilt: "pc", auch: "kennwort schutz sperren" },
  "Angemeldet bleiben": { gilt: "pc", auch: "merken login automatisch" },
  "Passwort ändern": { gilt: null, auch: "kennwort" },
  "Zweiter Faktor: Authenticator-App": { gilt: null, auch: "2fa zwei-faktor code anmeldung" },
  "Notfall-Codes": { gilt: "pc", auch: "passwort vergessen rettung wiederherstellung" },
  Verschlüsselung: { gilt: "pc", auch: "datenschutz bitlocker" },
  "Admin-Schutz entfernen": { gilt: "pc", auch: "passwort löschen" },
  // KI
  "KI auf diesem Gerät": { gilt: "pc", auch: "claude künstliche intelligenz einschalten" },
  "Schlüssel zu Claude": { gilt: "pc", auch: "api key api-key token ki" },
  Testfrage: { gilt: null, auch: "ausprobieren verbindung ki" },
  "Kosten in diesem Monat": { gilt: null, auch: "limit geld dollar budget guthaben ki" },
  "Reaktionen der Figuren": { gilt: "geraete", auch: "sprüche sätze claude figur feste teuer limit ki" },
  "Probelauf ohne Kosten": { gilt: null, auch: "test ki" },
  Messung: { gilt: null, auch: "test vergleich ki" },
  // Über die App
  Updates: { gilt: "pc", auch: "aktualisierung aktualisieren version patch-notes neuigkeiten" },
  "Über Kaiserreich": { gilt: null, auch: "version info datenformat sonstiges" },
  Nutzungszeit: { gilt: null, auch: "spielzeit stunden statistik" },
  Testansicht: { gilt: null, auch: "ausprobieren musterknöpfe bausteine" },
  "Hinweise und Protokoll": { gilt: "pc", auch: "fehler benachrichtigungen log debug" },
  Fehlerbericht: { gilt: null, auch: "absturz log bug" },
  "Hinweis bei neuen Fehlern": { gilt: "pc", auch: "benachrichtigungen meldungen" },
  "Fehlerbericht erstellen": { gilt: null, auch: "absturz log bug zip" },
  Datenprüfung: { gilt: null, auch: "überschrift geheim kaputte verweise reparieren" },
  Suchindex: { gilt: null, auch: "suche neu aufbauen" },
  "Verkleinerte Bilder": { gilt: null, auch: "vorschaubilder cache speicherplatz" },
  Bildverwendungen: { gilt: null, auch: "unbenutzte bilder" },
  "Umzugsnachweis aus Kanka": { gilt: null, auch: "import" },
  "Probe-Rücksicherung": { gilt: null, auch: "backup test wiederherstellen" },
  "Ordner der App": { gilt: null, auch: "verzeichnis pfad" },
  System: { gilt: null, auch: "windows startzeit speicher" },
  "Zähler für den Jahresrückblick": { gilt: null, auch: "statistik" },
  // Mein Konto (Spieler)
  "Mein Konto": { gilt: "konto", auch: "account profil anzeigename benutzer" },
  "Nur auf diesem PC angemeldet": { gilt: "pc", auch: "offline server" },
  "Alte Notizen und Favoriten": { gilt: "pc", auch: "wiederherstellen schlüssel" },
  "Meine Geräte": { gilt: "konto", auch: "abmelden pc laptop" },
  "Wiki vom Server": { gilt: "pc", auch: "abgleich herunterladen download sync" },
  "Hinweise auf neue Inhalte": { gilt: "cloud", auch: "benachrichtigungen meldungen popup" },
  "E-Mail-Adresse": { gilt: "konto", auch: "mail email passwort vergessen" },
  // Wiki-Einstellungen eines Arbeitsbereichs
  "Lesen im Wiki": { gilt: "wiki", auch: "schriftgröße sortierung lesemodus zierbuchstaben" },
  Kalender: { gilt: "wiki", auch: "datum feste monate jahr" },
  "Kategorien in der Seitenleiste": { gilt: "wiki", auch: "menü ausblenden" },
  "Zufallsplätze auf dem Dashboard": { gilt: "wiki", auch: "startseite zufall" },
  Kaiserle: { gilt: "wiki", auch: "rätsel wordle spiel spiele tipps rangliste zeitstrahl blindranking charakterraten höher tiefer" },
  Bildausschnitte: { gilt: "wiki", auch: "zuschneiden fokus vorschaubild" },
  "Aus Kanka einlesen": { gilt: "wiki", auch: "import" },
  "Kanka-Abgleich": { gilt: "wiki", auch: "import prüfliste" },
  "Weltdaten einlesen": { gilt: "wiki", auch: "import wissenspaket" },
  "Familien einlesen": { gilt: "wiki", auch: "import stammbaum" },
  "Name und Art": { gilt: "wiki", auch: "umbenennen welt kampagne" },
  "Speichern und Löschen": { gilt: "wiki", auch: "papierkorb entfernen speicherplätze" },
};

export function kartenangabe(titel: string | undefined): Kartenangabe | undefined {
  return titel === undefined ? undefined : KARTEN[titel.replace(/ \(\d+\)$/, "")];
}

/** Ob die Karte unter einem anderen Wort gemeint ist. Erst ab drei Buchstaben, sonst passt fast alles. */
export function meintAuch(titel: string | undefined, wort: string): boolean {
  return wort.length >= 3 && (kartenangabe(titel)?.auch ?? "").includes(wort);
}
