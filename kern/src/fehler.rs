//! Alle Fehler des Kerns an einer Stelle, mit Meldungen in verständlichem Deutsch.

use std::path::PathBuf;

use serde::Serialize;

pub type Ergebnis<T> = Result<T, Fehler>;

#[derive(Debug, thiserror::Error)]
pub enum Fehler {
    /// Rund um die Testwelt der Testversion (0.5.0, Schritt 1).
    #[error("{0}")]
    Testwelt(String),

    /// Rund um die Künstliche Intelligenz (0.5.0, Schritt 2).
    #[error(transparent)]
    Ki(#[from] crate::ki::Kifehler),

    #[error("„{wert}“ ist keine gültige {was}.")]
    UngueltigeKennung { was: &'static str, wert: String },

    #[error("„{0}“ ist kein gültiges Weltdatum. Erwartet wird Jahr, Jahr-Monat oder Jahr-Monat-Tag, zum Beispiel 1215-07-34.")]
    UngueltigesDatum(String),

    /// Ein Datum passt nicht zu seinem Kalender, oder ein Kalender hat Mängel.
    #[error("{0}")]
    Kalender(String),

    #[error("Die Datei beginnt nicht mit einem Kopfbereich zwischen zwei Zeilen „---“.")]
    KeinKopf,

    #[error("Der Kopfbereich ist nicht lesbar: {0}")]
    KopfUnlesbar(String),

    #[error("Diese Daten haben Formatversion {gefunden}, die App kennt nur bis Version {bekannt}. Bitte die App aktualisieren. Es wurde nichts verändert.")]
    FormatZuNeu { gefunden: u32, bekannt: u32 },

    #[error("Der Name darf nicht leer sein.")]
    NameLeer,

    #[error("Es gibt bereits einen Arbeitsbereich mit dem Namen „{0}“.")]
    NameVergeben(String),

    #[error("Den Namen „{0}“ braucht die App selbst. Wähle einen anderen.")]
    NameReserviert(String),

    #[error("Die Einstellungsdatei {pfad} ist nicht lesbar: {grund}")]
    EinstellungUnlesbar { pfad: PathBuf, grund: String },

    #[error("Die Datei {0} ist kein gültiger Text (UTF-8).")]
    KeinUtf8(PathBuf),

    #[error("„{0}“ ist keine gültige Farbe. Erwartet wird die Form #rrggbb, zum Beispiel #d9b44a.")]
    UngueltigeFarbe(String),

    #[error("Die Datei {0} ist kein Bild, das die App als Hintergrund verwenden kann (erlaubt: PNG, JPG, WEBP, AVIF, GIF, BMP).")]
    KeinBild(PathBuf),

    #[error("Die Datei {0} ist keine Schrift, die die App verwenden kann (erlaubt: TTF, OTF, WOFF, WOFF2).")]
    KeineSchrift(PathBuf),

    #[error("Im Ordner {0} liegt kein Kanka-Export (es fehlen campaign.json und der Ordner characters).")]
    KeinKankaExport(PathBuf),

    #[error("Der zuletzt eingelesene Kanka-Export liegt nicht mehr an seinem Ort. Lies den Export noch einmal ein, dann geht der Umzugsnachweis.")]
    KankaExportWeg,

    #[error("Der Aufbau des Arbeitsbereichs stimmt nicht: {0}")]
    AufbauUngueltig(String),

    #[error("Die Kategorien und Felder wurden inzwischen anderswo geändert. Dein letzter Schritt ist nicht gespeichert. Du siehst jetzt den neuen Stand.")]
    AufbauInzwischenAnders,

    #[error("Für den Kanka-Import fehlt noch {0}.")]
    KankaVorbereitung(&'static str),

    #[error("Die Zuordnung für den Kanka-Import ist nicht lesbar: {0}")]
    ZuordnungUngueltig(String),

    #[error("Dieser Punkt steht nicht mehr auf der Prüfliste.")]
    PrueffallFehlt,

    #[error("Den Artikel „{0}“ gibt es nicht (mehr).")]
    ArtikelFehlt(String),

    #[error("„{0}“ ist keine Präsentation, die die App annimmt (erlaubt: PPTX und PDF). Alte PPT-Dateien bitte einmal als PPTX speichern.")]
    KeinePraesentation(String),

    /// Zwei Artikel lassen sich nicht zusammenführen, oder nicht mehr zurück.
    #[error("{0}")]
    Zusammenfuehren(String),

    #[error("Diese Präsentation gibt es nicht (mehr).")]
    PraesentationFehlt,

    #[error("Ein Kanka-Import läuft gerade.")]
    KankaImportLaeuft,

    #[error("Es ließ sich kein Datenordner bestimmen.")]
    KeinDatenort,

    #[error("Der Speicherplatz {0} ist leer oder es gibt ihn nicht.")]
    SpeicherplatzFehlt(u8),

    #[error("Speicherplatz {0} lässt sich nicht mehr lesen: Seine Texte sind mit einem früheren Admin-Schutz verschlüsselt, den es hier nicht mehr gibt. Der Arbeitsbereich bleibt, wie er ist.")]
    SpeicherplatzUnlesbar(u8),

    #[error("Die Effektdatei {pfad} ist nicht lesbar: {grund}")]
    Effektdatei { pfad: PathBuf, grund: String },

    #[error("Zu diesem Bild lassen sich keine Effekte speichern.")]
    KeinHintergrund,

    #[error("In diesem Ordner liegt keine interaktive Fassung: Es fehlt film.mp4, oder szene.json ist beschädigt ({0}).")]
    KeineLangfassung(PathBuf),

    #[error("Das Archiv {pfad} ist nicht lesbar: {grund}")]
    Archiv { pfad: PathBuf, grund: String },

    #[error("Diese Sicherung gibt es nicht (mehr).")]
    SicherungFehlt,

    #[error("Es gibt noch nichts zu sichern, weil der Datenordner noch leer ist.")]
    NichtsZuSichern,

    #[error("Diesen Eintrag gibt es im Papierkorb nicht (mehr).")]
    PapierkorbFehlt,

    #[error("Den Artikel „{0}“ gibt es im Wiki schon wieder. Der gelöschte Stand bleibt im Papierkorb. Willst du ihn statt des jetzigen haben, lösche zuerst den Artikel im Wiki.")]
    ArtikelSchonDa(String),

    #[error("Diese Datei gehört nicht zu den Dateien, die sich hier löschen lassen.")]
    NichtLoeschbar,

    #[error("Diesen Arbeitsbereich gibt es nicht (mehr).")]
    BereichFehlt,

    #[error("Der Ordner „{0}“ ist kein alter Ordner (mehr).")]
    OrdnerFehlt(String),

    #[error("Der Datenordner lässt sich hier nicht ändern: {grund}")]
    DatenortFest { grund: String },

    #[error("Das Fenster ließ sich nicht öffnen: {grund}")]
    Fenster { grund: String },

    #[error("Die App ist gesperrt. Bitte melde dich zuerst an.")]
    Gesperrt,

    #[error("Das darf nur die Spielleitung.")]
    NurSpielleitung,

    #[error("Das Passwort stimmt nicht.")]
    FalschesPasswort,

    #[error("Bitte gib zusätzlich den Code aus deiner Authenticator-App oder einen Notfall-Code ein.")]
    CodeNoetig,

    #[error("Der Code stimmt nicht oder wurde schon benutzt.")]
    FalscherCode,

    #[error("Zu viele Fehlversuche. Bitte warte {sekunden} Sekunden.")]
    ZuVieleVersuche { sekunden: u64 },

    #[error("Das Passwort muss mindestens {0} Zeichen haben.")]
    PasswortZuKurz(usize),

    #[error("Spielername oder Passwort stimmen nicht.")]
    SpielerOderPasswort,

    #[error("Dieses Spielerkonto ist gesperrt. Wende dich an die Spielleitung.")]
    KontoGesperrt,

    #[error("Bitte wähle jetzt ein eigenes Passwort. Das Startkennwort gilt danach nicht mehr.")]
    NeuesPasswortNoetig,

    #[error("Das Startkennwort ist abgelaufen. Die Spielleitung kann dir ein neues geben.")]
    StartkennwortAbgelaufen,

    #[error("Diese Welt ist verschlüsselt. Spieler melden sich an ihrem eigenen PC mit ihrem Spielerpaket an.")]
    SpielerOhneSchluessel,

    #[error("Den Spielernamen „{0}“ gibt es schon.")]
    KontoVorhanden(String),

    #[error("Für dieses Konto lässt sich noch kein Spielerpaket erstellen: Es stammt von vor Schritt 10. Bitte einmal „Passwort zurücksetzen“, dann geht es.")]
    PaketOhneSchluessel,

    #[error("Das Spielerpaket ist nicht lesbar: {0}")]
    PaketUnlesbar(String),

    #[error("Dieses Paket enthält nur Änderungen und passt nicht zu deinem jetzigen Stand. Bitte die Spielleitung um ein ganzes Paket.")]
    PaketPasstNicht,

    #[error("Dieses Paket gehört zu einem anderen Spieler.")]
    PaketFremd,

    #[error("Der Ordner „{0}“ enthält schon Daten der Spielleitung. Bitte einen anderen Ort wählen.")]
    KeinSpielerordner(PathBuf),

    #[error("Dieses Spielerkonto gibt es nicht (mehr).")]
    KontoFehlt,
    /// Ein Tipp im Kaiserle, der nicht zählt (0.4.6).
    #[error("{grund}")]
    Raetsel { grund: String },
    /// Der Ordner „Wiki-Texte“ (0.5.5).
    #[error("{grund}")]
    Wikitexte { grund: String },

    #[error("{grund}")]
    Regelwerk { grund: String },

    #[error("Diese Gruppe gibt es nicht (mehr).")]
    GruppeFehlt,

    #[error("„{0}“ ist keine gültige E-Mail-Adresse.")]
    UngueltigeEmail(String),

    #[error("Die Datei konten.toml ist nicht lesbar: {0}")]
    KontenUnlesbar(String),

    #[error("Für diesen Datenordner ist noch kein Admin-Schutz eingerichtet.")]
    SchutzFehlt,

    #[error("Für diesen Datenordner ist schon ein Admin-Schutz eingerichtet.")]
    SchutzVorhanden,

    #[error("Die Datei schutz.toml ist nicht lesbar: {0}")]
    SchutzUnlesbar(String),

    #[error("Schalte zuerst die Verschlüsselung aus. Erst dann lässt sich der Admin-Schutz entfernen.")]
    NochVerschluesselt,

    #[error("Die Datei {0} ist verschlüsselt und lässt sich mit dem jetzigen Schlüssel nicht öffnen. Sie stammt aus einem anderen Admin-Schutz oder ist beschädigt.")]
    NichtEntschluesselbar(PathBuf),

    #[error("Der Vorgang wurde abgebrochen.")]
    Abgebrochen,

    #[error("Es läuft bereits ein Export.")]
    ExportLaeuft,

    #[error("Das Update hat nicht geklappt: {grund}")]
    Update { grund: String },

    #[error("GitHub ist gerade nicht erreichbar: {grund}")]
    Netz { grund: String },

    #[error("Es läuft bereits ein Update.")]
    UpdateLaeuft,

    #[error("Der Server antwortet nicht wie erwartet: {grund}")]
    Dienst { grund: String },

    #[error("Für den Server ist noch kein Zugang eingerichtet.")]
    DienstFehlt,

    #[error("Der Server ist gerade nicht erreichbar: {grund}")]
    ServerWeg { grund: String },

    /// Schritt 12g: Feedback lässt sich nicht annehmen, zeigen oder schicken.
    #[error("{0}")]
    Feedback(String),

    /// Ohne Sitzung beim Server gälte eine Änderung am Konto nur auf diesem PC.
    #[error("Du bist gerade nur auf diesem PC angemeldet, ohne den Server. Am Konto lässt sich so nichts ändern. Sperre die App und melde dich neu an, sobald der Server erreichbar ist.")]
    ServerAnmeldungNoetig,

    #[error("Diese Einladung gehört zu einem anderen Spieler als dieser Datenordner.")]
    EinladungFremd,

    #[error("Das alte Passwort stimmt nicht. Lass das Feld leer, wenn du es nicht mehr weißt: Deine alten Notizen bleiben dann verschlossen auf diesem PC liegen.")]
    AltesPasswortFalsch,

    #[error("Du wurdest abgemeldet. Bitte melde dich neu an.")]
    Abgemeldet,

    #[error("Dieser Code ist abgelaufen. Bitte frag deine Spielleitung nach einem neuen Link.")]
    CodeAbgelaufen,

    #[error("Dieser Code wurde schon benutzt.")]
    CodeBenutzt,

    /// Nur ein Gerät auf dem Stand der anderen schickt den Spielern etwas (0.4.9).
    #[error("Dieser PC ist noch nicht mit deinen anderen Geräten abgeglichen. Sobald der Abgleich durch ist, geht es von selbst weiter.")]
    GeraeteZuerst,

    /// Ein Server vor 0.4.9 würde diese Konten löschen, weil sie hier fehlen.
    #[error("Auf dem Server gibt es {anzahl} Spielerkonten, die dieser PC nicht kennt, und der Server ist noch zu alt, um sie zu behalten. Aktualisiere den Server, oder lösche sie unter Spielerkonten ausdrücklich.")]
    KontenUnbekannt { anzahl: usize },

    #[error("Der Wiki-Stand vom Server passt nicht zu deinem Konto. Bitte melde dich ab und wieder an. Hilft das nicht, frag deine Spielleitung.")]
    ArchivPasstNicht,

    #[error("Der Wiki-Stand ist noch nicht ganz geladen. Das Laden geht beim nächsten Mal weiter.")]
    ArchivUnvollstaendig,

    #[error("Die Datei „{0}“ hat sich beim Hochladen geändert. Bitte noch einmal hochladen.")]
    TeilGeaendert(String),

    #[error("Bitte aktualisiere die App auf Version {version} oder neuer.")]
    UpdateNoetig { version: String },

    #[error("Diese Sicherung wurde mit einem früheren Admin-Schutz verschlüsselt. Mit dem jetzigen Passwort lässt sie sich nicht öffnen. Um sie zurückzuspielen, schalte erst die Verschlüsselung aus und entferne den jetzigen Admin-Schutz. Danach gilt für diese Sicherung wieder das Passwort von damals.")]
    FremderSchutz,

    #[error("Diese Datei ist weder ein Komplett-Export noch eine Sicherung von Kaiserreich.")]
    KeinEinspielbares,

    #[error("Diese Datei wurde mit einem anderen Admin-Schutz verschlüsselt als dem, der hier eingerichtet ist. Um sie einzuspielen, schalte hier zuerst die Verschlüsselung aus und entferne den Admin-Schutz. Danach gilt das Passwort der Datei.")]
    FremderSchutzDatei,

    #[error("Es wird gerade schon etwas eingespielt.")]
    EinspielenLaeuft,

    #[error("Die Datei hat sich seit der Vorschau geändert. Bitte wähle sie noch einmal aus.")]
    EinspielDateiGeaendert,

    #[error("Das geht erst, wenn {0} fertig ist.")]
    NochBeschaeftigt(String),

    /// Ein unvollständiger Tausch, der sich so nicht auflösen lässt.
    #[error("{0}")]
    Tausch(String),

    #[error("„{0}“ wurde inzwischen an anderer Stelle geändert. Lade den Artikel neu, damit nichts überschrieben wird.")]
    ArtikelGeaendert(String),

    #[error("In „{name}“ stehen noch {anzahl} Artikel. Häng sie erst um, dann lässt es sich löschen.")]
    KategorieNichtLeer { name: String, anzahl: usize },

    #[error("Diese Adresse öffnet die App nicht. Erlaubt sind Webseiten (http, https) und E-Mail-Adressen (mailto).")]
    AdresseNichtErlaubt,

    #[error("Der Browser ließ sich nicht öffnen: {grund}")]
    BrowserFehlt { grund: String },

    #[error("Der Ordner {pfad} ließ sich nicht öffnen: {grund}")]
    OrdnerNichtGeoeffnet { pfad: PathBuf, grund: String },

    #[error("Zugriff auf {pfad} fehlgeschlagen: {quelle}")]
    Datei {
        pfad: PathBuf,
        #[source]
        quelle: std::io::Error,
    },
}

impl Fehler {
    pub(crate) fn datei(pfad: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Fehler {
        let pfad = pfad.into();
        move |quelle| Fehler::Datei { pfad, quelle }
    }

    /// Kurzer, stabiler Name der Fehlerart für die Oberfläche.
    pub fn art(&self) -> &'static str {
        match self {
            Fehler::UngueltigeKennung { .. } => "ungueltige_kennung",
            Fehler::UngueltigesDatum(_) => "ungueltiges_datum",
            Fehler::Kalender(_) => "kalender",
            Fehler::KeinKopf => "kein_kopf",
            Fehler::KopfUnlesbar(_) => "kopf_unlesbar",
            Fehler::FormatZuNeu { .. } => "format_zu_neu",
            Fehler::NameLeer => "name_leer",
            Fehler::NameVergeben(_) => "name_vergeben",
            Fehler::NameReserviert(_) => "name_reserviert",
            Fehler::EinstellungUnlesbar { .. } => "einstellung_unlesbar",
            Fehler::KeinUtf8(_) => "kein_utf8",
            Fehler::UngueltigeFarbe(_) => "ungueltige_farbe",
            Fehler::KeinBild(_) => "kein_bild",
            Fehler::KeineSchrift(_) => "keine_schrift",
            Fehler::KeinKankaExport(_) => "kein_kanka_export",
            Fehler::KankaExportWeg => "kanka_export_weg",
            Fehler::AufbauUngueltig(_) => "aufbau_ungueltig",
            Fehler::AufbauInzwischenAnders => "aufbau_inzwischen_anders",
            Fehler::KankaVorbereitung(_) => "kanka_vorbereitung",
            Fehler::ZuordnungUngueltig(_) => "zuordnung_ungueltig",
            Fehler::PrueffallFehlt => "prueffall_fehlt",
            Fehler::ArtikelFehlt(_) => "artikel_fehlt",
            Fehler::KeinePraesentation(_) => "keine_praesentation",
            Fehler::Zusammenfuehren(_) => "zusammenfuehren",
            Fehler::PraesentationFehlt => "praesentation_fehlt",
            Fehler::KankaImportLaeuft => "kanka_import_laeuft",
            Fehler::KeinDatenort => "kein_datenort",
            Fehler::BereichFehlt => "bereich_fehlt",
            Fehler::OrdnerFehlt(_) => "ordner_fehlt",
            Fehler::Archiv { .. } => "archiv",
            Fehler::Effektdatei { .. } => "effektdatei",
            Fehler::KeinHintergrund => "kein_hintergrund",
            Fehler::KeineLangfassung(_) => "keine_langfassung",
            Fehler::SicherungFehlt => "sicherung_fehlt",
            Fehler::NichtsZuSichern => "nichts_zu_sichern",
            Fehler::PapierkorbFehlt => "papierkorb_fehlt",
            Fehler::ArtikelSchonDa(_) => "artikel_schon_da",
            Fehler::NichtLoeschbar => "nicht_loeschbar",
            Fehler::SpeicherplatzFehlt(_) => "speicherplatz_fehlt",
            Fehler::SpeicherplatzUnlesbar(_) => "speicherplatz_unlesbar",
            Fehler::DatenortFest { .. } => "datenort_fest",
            Fehler::Fenster { .. } => "fenster",
            Fehler::Gesperrt => "gesperrt",
            Fehler::NurSpielleitung => "nur_spielleitung",
            Fehler::FalschesPasswort => "falsches_passwort",
            Fehler::CodeNoetig => "code_noetig",
            Fehler::FalscherCode => "falscher_code",
            Fehler::ZuVieleVersuche { .. } => "zu_viele_versuche",
            Fehler::PasswortZuKurz(_) => "passwort_zu_kurz",
            Fehler::SpielerOderPasswort => "spieler_oder_passwort",
            Fehler::KontoGesperrt => "konto_gesperrt",
            Fehler::NeuesPasswortNoetig => "neues_passwort_noetig",
            Fehler::StartkennwortAbgelaufen => "startkennwort_abgelaufen",
            Fehler::SpielerOhneSchluessel => "spieler_ohne_schluessel",
            Fehler::KontoVorhanden(_) => "konto_vorhanden",
            Fehler::PaketOhneSchluessel => "paket_ohne_schluessel",
            Fehler::PaketUnlesbar(_) => "paket_unlesbar",
            Fehler::PaketPasstNicht => "paket_passt_nicht",
            Fehler::PaketFremd => "paket_fremd",
            Fehler::KeinSpielerordner(_) => "kein_spielerordner",
            Fehler::Raetsel { .. } => "raetsel",
            Fehler::Wikitexte { .. } => "wikitexte",
            Fehler::Regelwerk { .. } => "regelwerk",
            Fehler::KontoFehlt => "konto_fehlt",
            Fehler::GruppeFehlt => "gruppe_fehlt",
            Fehler::UngueltigeEmail(_) => "ungueltige_email",
            Fehler::KontenUnlesbar(_) => "konten_unlesbar",
            Fehler::SchutzFehlt => "schutz_fehlt",
            Fehler::SchutzVorhanden => "schutz_vorhanden",
            Fehler::SchutzUnlesbar(_) => "schutz_unlesbar",
            Fehler::NochVerschluesselt => "noch_verschluesselt",
            Fehler::NichtEntschluesselbar(_) => "nicht_entschluesselbar",
            Fehler::Abgebrochen => "abgebrochen",
            Fehler::ExportLaeuft => "export_laeuft",
            Fehler::Update { .. } => "update",
            Fehler::Testwelt(_) => "testwelt",
            Fehler::Ki(f @ crate::ki::Kifehler::BildangabenBeschaedigt) => f.art(),
            Fehler::Ki(_) => "ki",
            Fehler::Netz { .. } => "netz",
            Fehler::UpdateLaeuft => "update_laeuft",
            Fehler::Dienst { .. } => "dienst",
            Fehler::DienstFehlt => "dienst_fehlt",
            Fehler::ServerWeg { .. } => "server_weg",
            Fehler::Feedback(_) => "feedback",
            Fehler::ServerAnmeldungNoetig => "server_anmeldung_noetig",
            Fehler::EinladungFremd => "einladung_fremd",
            Fehler::AltesPasswortFalsch => "altes_passwort_falsch",
            Fehler::Abgemeldet => "abgemeldet",
            Fehler::CodeAbgelaufen => "code_abgelaufen",
            Fehler::CodeBenutzt => "code_benutzt",
            Fehler::GeraeteZuerst => "geraete_zuerst",
            Fehler::KontenUnbekannt { .. } => "konten_unbekannt",
            Fehler::ArchivPasstNicht => "archiv_passt_nicht",
            Fehler::ArchivUnvollstaendig => "archiv_unvollstaendig",
            Fehler::TeilGeaendert(_) => "teil_geaendert",
            Fehler::UpdateNoetig { .. } => "update_noetig",
            Fehler::FremderSchutz => "fremder_schutz",
            Fehler::KeinEinspielbares => "kein_einspielbares",
            Fehler::FremderSchutzDatei => "fremder_schutz_datei",
            Fehler::EinspielenLaeuft => "einspielen_laeuft",
            Fehler::EinspielDateiGeaendert => "einspiel_datei_geaendert",
            Fehler::NochBeschaeftigt(_) => "noch_beschaeftigt",
            Fehler::Tausch(_) => "tausch",
            Fehler::AdresseNichtErlaubt => "adresse_nicht_erlaubt",
            Fehler::ArtikelGeaendert(_) => "artikel_geaendert",
            Fehler::KategorieNichtLeer { .. } => "kategorie_nicht_leer",
            Fehler::BrowserFehlt { .. } => "browser_fehlt",
            Fehler::OrdnerNichtGeoeffnet { .. } => "ordner_nicht_geoeffnet",
            Fehler::Datei { .. } => "datei",
        }
    }
}

/// So kommt ein Fehler bei der Oberfläche an: `{ art, meldung }`.
impl Serialize for Fehler {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("Fehler", 2)?;
        st.serialize_field("art", self.art())?;
        st.serialize_field("meldung", &self.to_string())?;
        st.end()
    }
}
