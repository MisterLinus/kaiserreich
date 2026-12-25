<script lang="ts">
  import { untrack } from "svelte";
  // Der Einrichtungsassistent (Phase 3, Schritt 15). Er fragt zuerst, wie es
  // losgeht (neu als Spielleitung, weiteres Gerät, Spieler mit Einladung),
  // dann nach der Stufe: Klein (5 Punkte), Groß (10) oder Vollständig (alle).
  // Welche Punkte das sind, steht im Schrittkatalog; jeder Punkt zeigt
  // dieselbe Karte wie die Einstellungen und damit, was gerade gilt. Eine
  // Empfehlung setzt er nur auf Klick (0.5.1). Bricht man ab, fragt die App
  // beim nächsten Start „Einrichtung fortsetzen?“.
  import Bildplatz from "../ansichten/Bildplatz.svelte";
  import EinrichtungSchritt from "../ansichten/EinrichtungSchritt.svelte";
  import Geraeteeinrichtung from "../ansichten/Geraeteeinrichtung.svelte";
  import Spielereinrichtung from "../ansichten/Spielereinrichtung.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import { jetzigerWert, laesstSichSetzen, setze } from "../lib/einrichtung/anwenden";
  import {
    angebot,
    dauertext,
    empfehlung,
    gruppenname,
    gruppenschritte,
    KATALOG,
    neueSchritte,
    OHNE_UMGEBUNG,
    schritte as schritteDer,
    STUFEN,
    type Eintrag,
    type Rolle,
    type Stufe,
    type Umgebung,
  } from "../lib/einrichtung/katalog";
  import {
    fehlertext,
    ladeDienststand,
    ladeEinrichtung,
    ladeSpielerserver,
    merkeEinrichtung,
    type Einrichtungsanpassung,
    type Einrichtungsfortschritt,
    type Einrichtungsstand,
    type Einrichtungsweg,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const start = z.einrichtungStart;
  const vorschau = start.art === "vorschau";
  // Die Rolle kann sich im Lauf ändern: Wer als Spieler sein Konto einrichtet, ist danach Spieler.
  const rolle = $derived<Rolle>(start.rolle ?? z.rolle);

  type Phase = "laden" | "fortsetzen" | "start" | "geraet" | "spielerweg" | "stufe" | "schritt" | "zusammenfassung" | "fertig";
  let phase = $state<Phase>(z.spielerweg ? "spielerweg" : "laden");
  let weg = $state<Einrichtungsweg>(start.art === "nachtrag" ? "nachtrag" : (start.rolle ?? z.rolle) === "spieler" ? "spieler" : "neu");
  let stufe = $state<Stufe | null>(null);
  let liste = $state<Eintrag[]>([]);
  let stelle = $state(0);
  let stand = $state<Einrichtungsstand | null>(null);
  let umgebung = $state<Umgebung>(OHNE_UMGEBUNG);
  let gesehen = $state<string[]>([]);
  let uebersprungen = $state<string[]>([]);
  let fehler = $state<string | null>(null);
  let notiz = $state<string | null>(null);
  let fragtAbbruch = $state(false);
  let runde = $state(0);
  /**
   * Geführt, ein Punkt nach dem anderen, oder alle Punkte auf einmal als Liste
   * oder kleine Kacheln (0.5.8). Ab Werk geführt; dieses Gerät merkt sich die Wahl.
   */
  type Sicht = "gefuehrt" | "liste" | "klein";
  let sicht = $state<Sicht>("gefuehrt");
  const SICHTEN: [Sicht, string][] = [
    ["gefuehrt", "Schritt für Schritt"],
    ["liste", "Liste"],
    ["klein", "Kleine Kacheln"],
  ];
  /** Was in der Liste oder den Kacheln gerade offen ist. */
  let auf = $state<string | null>(null);
  /** Was in diesem Lauf schon offen war. */
  let angesehen = $state<string[]>([]);

  const anpassung = $derived<Einrichtungsanpassung>(start.anpassung ?? (rolle === "admin" ? stand?.admin : stand?.spieler) ?? {});
  const fortschritt = $derived<Einrichtungsfortschritt>(stand?.stand ?? {});
  const schritt = $derived(phase === "schritt" ? liste[stelle] : undefined);
  /** Beim ersten Start der Spielleitung: die Wahl „Wie fängst du an?“. */
  const wegwahl = $derived((z.ersteinrichtung || vorschau) && rolle === "admin");
  const uebersicht = $derived(phase === "schritt" && sicht !== "gefuehrt");
  const emp = $derived(schritt ? empfehlung(schritt, anpassung, umgebung) : null);
  const titelZeile = $derived(
    uebersicht
      ? `Alle ${liste.length} Punkte auf einen Blick`
      : phase === "schritt" && schritt
      ? `Schritt ${stelle + 1} von ${liste.length}: ${schritt.titel}`
      : phase === "stufe"
        ? "Stufe wählen"
        : phase === "zusammenfassung"
          ? "Zusammenfassung"
          : phase === "fertig"
            ? "Fertig"
            : phase === "fortsetzen"
              ? "Fortsetzen"
              : phase === "geraet"
                ? "Von deinem anderen PC holen"
                : phase === "spielerweg"
                  ? "Als Spieler: Ort, Einladung oder Spielerpaket, Passwort"
                  : phase === "laden"
                    ? "Einen Moment …"
                    : "Willkommen",
  );
  /** Der Lauf über eine Stufe (nicht Nachtrag, nicht nur eine Gruppe). */
  const stufenlauf = $derived(start.art !== "gruppe" && weg !== "nachtrag");
  const gruppenImLauf = $derived([...new Set(liste.map((e) => e.gruppe))]);

  /** Wiki laden: ein eigener Schritt nach dem Datenordner, nur wenn das Wiki leer ist. Zählt nicht zu den 5 bzw. 10. */
  const WIKI_LADEN: Eintrag = {
    kennung: "wiki.laden",
    titel: "Wiki laden",
    text: "Dein Wiki ist noch leer. Lade es aus Kanka oder aus einer Datei, also einer Sicherung oder einem Export. Du kannst das auch später tun.",
    gruppe: "wiki",
    rang: 11,
    stufe: { admin: "klein" },
    karte: "wikiladen",
    sekunden: 60,
    seit: KATALOG.stand,
    deckt: [],
    empfehlung: null,
  };

  let fenster = $state<HTMLElement | null>(null);
  // Mit jedem Schritt wandert der Fokus an den Anfang, auch für Vorleseprogramme.
  $effect(() => {
    void stelle;
    void phase;
    // In Liste und Kacheln bleibt er auf dem Punkt, den man gerade öffnet.
    if (!untrack(() => uebersicht)) fenster?.focus();
  });

  // ---------- Laden ----------

  async function ermittleUmgebung(): Promise<Umgebung> {
    let server = false;
    try {
      server = rolle === "admin" ? !!(await ladeDienststand())?.eingerichtet : !!(await ladeSpielerserver());
    } catch {
      server = false;
    }
    return {
      server,
      bereich: z.bereiche.some((b) => b.id),
      kleinerBildschirm: typeof screen !== "undefined" && screen.width > 0 && screen.width < 1600,
      stick: z.ort?.art === "stick",
    };
  }

  async function ladeStand() {
    try {
      stand = await ladeEinrichtung();
    } catch {
      stand = { admin: {}, spieler: {}, nachtrag: "automatisch", stand: {} };
    }
    gesehen = [...(stand?.stand.gesehen ?? [])];
    const gemerkt = stand?.stand.ansicht;
    if (gemerkt === "liste" || gemerkt === "klein") sicht = gemerkt;
    umgebung = await ermittleUmgebung();
  }

  $effect(() => {
    let vorbei = false;
    (async () => {
      await ladeStand();
      if (vorbei || phase !== "laden") return;
      const offen = stand?.stand.offen;
      if (start.art === "nachtrag") {
        beginneListe(neueSchritte(rolle, anpassung, fortschritt, umgebung), null);
      } else if (start.art === "gruppe" && start.gruppe) {
        beginneListe(gruppenschritte(rolle, anpassung, start.gruppe, umgebung), null);
      } else if ((start.art === "erst" || start.art === "fortsetzen") && offen && !vorschau) {
        phase = "fortsetzen";
      } else if (rolle === "spieler" && start.art !== "erst") {
        phase = "stufe";
      } else {
        phase = "start";
      }
    })();
    return () => {
      vorbei = true;
    };
  });

  // ---------- Merken ----------

  function merke(teil: Partial<Einrichtungsfortschritt>) {
    if (vorschau || !stand) return;
    const neu: Einrichtungsfortschritt = { ...stand.stand, gesehen: [...gesehen], ...teil };
    stand = { ...stand, stand: neu };
    merkeEinrichtung(neu)
      .then((s) => (stand = s ?? stand))
      .catch(() => {});
  }

  function merkeStelle(wo: string) {
    if (start.art === "gruppe") return;
    merke({ offen: { weg, stufe, stelle: wo } });
  }

  // ---------- Ablauf ----------

  function beginneListe(eintraege: Eintrag[], neueStufe: Stufe | null) {
    stufe = neueStufe;
    let l = eintraege;
    // Wiki laden folgt auf den Datenordner, wenn das Wiki leer ist.
    if (rolle === "admin" && !umgebung.bereich && weg === "neu") {
      const i = l.findIndex((e) => e.kennung === "daten.ordner");
      if (i >= 0) l = [...l.slice(0, i + 1), WIKI_LADEN, ...l.slice(i + 1)];
    }
    // Nach dem Geräteabgleich sind Datenordner und Server schon erledigt.
    if (weg === "geraet") l = l.filter((e) => e.kennung !== "daten.ordner" && e.kennung !== "cloud.verbinden");
    liste = l;
    if (l.length === 0) {
      phase = "fertig";
      return;
    }
    zeige(0);
  }

  function waehleStufe(s: Stufe) {
    beginneListe(schritteDer(rolle, anpassung, s, umgebung), s);
  }

  /** Zeigt einen Schritt, so wie er gerade eingestellt ist. Von selbst ändert er nichts. */
  function zeige(i: number, oeffnen = false) {
    stelle = i;
    phase = "schritt";
    fehler = null;
    notiz = null;
    const e = liste[i];
    auf = oeffnen ? (e?.kennung ?? null) : null;
    if (!e || (sicht !== "gefuehrt" && !oeffnen)) return;
    if (!angesehen.includes(e.kennung)) angesehen = [...angesehen, e.kennung];
    if (!gesehen.includes(e.kennung) && e.kennung !== WIKI_LADEN.kennung) gesehen = [...gesehen, e.kennung];
    merkeStelle(e.kennung);
  }

  function waehleSicht(neu: Sicht) {
    if (neu === sicht) return;
    const vorher = auf;
    sicht = neu;
    merke({ ansicht: neu });
    // Was offen war, bleibt es; von Schritt für Schritt aus geht nichts von selbst auf.
    zeige(stelle, neu !== "gefuehrt" && vorher !== null);
  }

  /** Aus Liste und Kacheln weiter: Was nie offen war, gilt als übersprungen. Pflichtpunkte nicht. */
  function schliesseUebersicht() {
    const pflicht = liste.findIndex((e) => e.pflicht && !angesehen.includes(e.kennung));
    if (pflicht >= 0) {
      zeige(pflicht, true);
      fehler = `„${liste[pflicht].titel}“ gehört dazu. Sieh ihn dir kurz an, dann geht es weiter.`;
      return;
    }
    uebersprungen = [...new Set([...uebersprungen.filter((k) => !angesehen.includes(k)), ...liste.map((e) => e.kennung).filter((k) => !angesehen.includes(k))])];
    // Zu sehen waren sie alle, der Nachtrag fragt nicht noch einmal.
    gesehen = [...new Set([...gesehen, ...liste.map((e) => e.kennung).filter((k) => k !== WIKI_LADEN.kennung)])];
    phase = "zusammenfassung";
    merkeStelle("zusammenfassung");
  }

  function weiter() {
    if (uebersicht) return schliesseUebersicht();
    if (stelle + 1 < liste.length) zeige(stelle + 1);
    else {
      phase = "zusammenfassung";
      merkeStelle("zusammenfassung");
    }
  }

  function ueberspringe() {
    const k = liste[stelle]?.kennung;
    if (k && !uebersprungen.includes(k)) uebersprungen = [...uebersprungen, k];
    weiter();
  }

  function zurueck() {
    if (phase === "zusammenfassung") zeige(liste.length - 1);
    else if (phase === "schritt" && !uebersicht && stelle > 0) zeige(stelle - 1);
    else if (phase === "schritt" && stufenlauf && start.art !== "gruppe") {
      phase = "stufe";
      merkeStelle("stufe");
    } else if (phase === "stufe" && !(rolle === "spieler" && start.art !== "erst")) phase = "start";
  }

  /** Setzt die Empfehlung des gezeigten Schritts, erst auf Klick. */
  async function uebernimm() {
    const e = schritt;
    const v = emp;
    if (vorschau || !e || !v) return;
    fehler = null;
    notiz = null;
    try {
      await setze(z, e.kennung, v.wert);
      notiz = "Die Empfehlung ist übernommen.";
    } catch (err) {
      fehler = `Die Empfehlung ließ sich nicht setzen: ${fehlertext(err)}`;
    }
    runde++;
  }

  async function alleEmpfehlungen() {
    if (vorschau) return;
    let n = 0;
    fehler = null;
    for (const e of liste) {
      const v = empfehlung(e, anpassung, umgebung);
      if (!v || v.art === "text" || !laesstSichSetzen(e.kennung)) continue;
      try {
        if (await setze(z, e.kennung, v.wert)) n++;
      } catch (err) {
        fehler = fehlertext(err);
      }
    }
    runde++;
    notiz = n === 1 ? "Eine Empfehlung ist übernommen." : `${n} Empfehlungen sind übernommen.`;
  }

  /** Bringt eine Stufe nichts Neues, etwa „Vollständig“ bei Spielern, steht sie nicht zur Wahl. */
  const stufen = $derived(angebot(rolle, anpassung, umgebung));
  const danach = $derived(stufe ? stufen.find((s) => STUFEN.indexOf(s) > STUFEN.indexOf(stufe!)) : undefined);

  function naechsteStufe() {
    const s = danach;
    if (!s) return;
    // Schon Beantwortetes wird übersprungen.
    const schon = new Set(liste.map((e) => e.kennung));
    stufe = s;
    beginneListe(
      schritteDer(rolle, anpassung, s, umgebung).filter((e) => !schon.has(e.kennung)),
      s,
    );
  }

  function beginneNeu() {
    weg = rolle === "spieler" ? "spieler" : "neu";
    phase = "stufe";
    merkeStelle("stufe");
  }

  function fortsetzen() {
    const offen = stand?.stand.offen;
    if (!offen) return beginneNeu();
    weg = offen.weg;
    const s = STUFEN.includes(offen.stufe as Stufe) ? (offen.stufe as Stufe) : null;
    if (weg === "nachtrag") return beginneListe(neueSchritte(rolle, anpassung, fortschritt, umgebung), null);
    if (!s) {
      phase = offen.stelle === "spielerweg" ? "start" : "stufe";
      return;
    }
    beginneListe(schritteDer(rolle, anpassung, s, umgebung), s);
    if (offen.stelle === "zusammenfassung") phase = "zusammenfassung";
    else {
      const i = liste.findIndex((e) => e.kennung === offen.stelle);
      if (i > 0) zeige(i);
    }
  }

  // ---------- Schließen ----------

  function schliesse() {
    if (z.spielerweg) z.beendeSpielerweg();
    else if (z.ersteinrichtung) z.beendeEinrichtung();
    else z.einrichtung = false;
  }

  /** Abbrechen: Die Stelle bleibt gemerkt, beim nächsten Start geht es dort weiter. */
  function brecheAb() {
    fragtAbbruch = false;
    schliesse();
  }

  /** Überspringen beim ersten Start: Es bleibt nichts offen, und es kommt keine Frage. */
  function ueberspringeAlles() {
    merke({ offen: null, katalog: KATALOG.stand });
    schliesse();
  }

  function fertig() {
    const teil: Partial<Einrichtungsfortschritt> = { offen: null, katalog: KATALOG.stand };
    if (stufe && stufenlauf) teil.stufe = stufe;
    merke(teil);
    schliesse();
  }

  function beiEsc() {
    if (vorschau || phase === "laden") schliesse();
    else fragtAbbruch = !fragtAbbruch;
  }

  function taste(ereignis: KeyboardEvent) {
    if (ereignis.key === "Enter" && phase === "schritt" && !uebersicht && !fragtAbbruch) {
      // Enter heißt Weiter, solange nicht gerade in einem Feld geschrieben wird.
      const ziel = ereignis.target as HTMLElement | null;
      if (ziel === fenster) {
        ereignis.preventDefault();
        weiter();
      }
    }
  }

  const bild = (s: Stufe) => `stufe-${s}`;
  const STUFENNAME: Record<Stufe, string> = { klein: "Klein", gross: "Groß", voll: "Vollständig" };
  const STUFENTEXT: Record<Stufe, string> = {
    klein: "Das Nötigste, dann kann es losgehen.",
    gross: "Dazu Fenster, Hauptmenü, Leistung und mehr.",
    voll: "Jede Einstellung, nach Gruppen geordnet.",
  };
  const willkommen = $derived(anpassung.willkommen ?? null);
  const abschluss = $derived(anpassung.abschluss ?? null);
</script>

{#snippet sichtwahl()}
  <div class="sichten" role="group" aria-label="Ansicht der Einrichtung">
    {#each SICHTEN as [s, name] (s)}
      <button type="button" aria-pressed={sicht === s} onclick={() => waehleSicht(s)}>{name}</button>
    {/each}
  </div>
{/snippet}

{#snippet alleKnopf()}
  {#if !vorschau && liste.some((e) => laesstSichSetzen(e.kennung) && empfehlung(e, anpassung, umgebung)?.art !== "text")}
      <Knopf art="still" onclick={alleEmpfehlungen}>Alle Empfehlungen übernehmen</Knopf>
  {/if}
{/snippet}

<!-- Empfehlung, Hinweis und Karte eines Punkts, in allen Ansichten gleich. -->
{#snippet punkt(schritt: Eintrag)}
  {#if emp}
    <div class="empfohlen" data-testid="empfohlen">
      <Bildplatz kennung="empfohlen" groesse="2rem" />
      <div>
        <span class="abzeichen">Empfohlen{emp.anzeige ? `: ${emp.anzeige}` : ""}</span>
        <p class="klein">{emp.warum}</p>
      </div>
      {#if !vorschau && emp.art !== "text" && laesstSichSetzen(schritt.kennung)}
        <span class="platz"></span>
        <Knopf art="still" onclick={uebernimm}>Empfehlung übernehmen</Knopf>
      {/if}
    </div>
  {/if}
  {#if anpassung.hinweise?.[schritt.kennung]}
    <Hinweis art="info">{anpassung.hinweise[schritt.kennung]}</Hinweis>
  {/if}
  <!-- In der Vorschau lässt sich nichts ändern. -->
  <div class="karten" inert={vorschau}>
    {#key `${schritt.kennung} ${runde}`}
      <EinrichtungSchritt karte={schritt.karte} />
    {/key}
  </div>
{/snippet}

<div class="decke">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="assistent" role="dialog" aria-modal="true" aria-labelledby="einrichtung-titel" tabindex="-1" bind:this={fenster} use:dialogfokus={beiEsc} data-tasten-ruhen={z.nimmtTasteAuf || undefined} onkeydown={taste}>
    <header>
      <Bildplatz kennung="willkommen" rueckfall="logo" groesse="48px" />
      <div class="kopf">
        <h1 id="einrichtung-titel">{vorschau ? "Vorschau: Kaiserreich einrichten" : "Kaiserreich einrichten"}</h1>
        <p class="leise klein" data-testid="einrichtung-schritt">{titelZeile}</p>
      </div>
      {#if weg === "nachtrag"}<span class="marke">Neu seit dem Update</span>{/if}
    </header>
    {#if phase === "schritt" && !uebersicht && liste.length > 0}
      <!-- Das Lesezeichenband: wie weit der Lauf ist. -->
      <div class="band" role="progressbar" aria-label="Fortschritt" aria-valuemin={0} aria-valuemax={liste.length} aria-valuenow={stelle + 1}>
        <span style:width="{((stelle + 1) / liste.length) * 100}%"></span>
      </div>
    {/if}

    <div class="koerper">
      {#if phase === "schritt" && !uebersicht && stufe === "voll" && gruppenImLauf.length > 1}
        <nav class="gruppen" aria-label="Gruppen">
          {#each gruppenImLauf as g (g)}
            <button
              type="button"
              aria-current={schritt?.gruppe === g ? "step" : undefined}
              onclick={() => zeige(liste.findIndex((e) => e.gruppe === g))}>{gruppenname(g)}</button
            >
          {/each}
        </nav>
      {/if}

      <div class="inhalt">
        {#if fragtAbbruch}
          <Hinweis art="warnung">
            <p><strong>Einrichtung abbrechen?</strong> Beim nächsten Start kannst du an dieser Stelle weitermachen.</p>
            <div class="reihe">
              <Knopf art="haupt" onclick={brecheAb}>Ja, abbrechen</Knopf>
              <Knopf art="still" onclick={() => (fragtAbbruch = false)}>Weiter einrichten</Knopf>
            </div>
          </Hinweis>
        {/if}
        {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
        {#if notiz}<Hinweis art="erfolg">{notiz}</Hinweis>{/if}

        {#if phase === "laden"}
          <p class="leise">Lade …</p>
        {:else if phase === "fortsetzen"}
          <Karte titel="Einrichtung fortsetzen?">
            <p>Beim letzten Mal wurde die Einrichtung unterbrochen. Möchtest du dort weitermachen?</p>
            <div class="reihe">
              <Knopf art="haupt" onclick={fortsetzen}>Fortsetzen</Knopf>
              <Knopf onclick={() => (phase = "start")}>Von vorn beginnen</Knopf>
              <Knopf art="still" onclick={ueberspringeAlles}>Nein, danke</Knopf>
            </div>
          </Karte>
        {:else if phase === "spielerweg"}
          <Spielereinrichtung
            fertig={() => {
              // Nach Konto und Wiki geht es als Spieler mit der Stufenwahl weiter.
              z.spielerweg = false;
              weg = "spieler";
              if (z.rolle === "spieler") {
                // Jetzt gelten die Vorgaben der Spielleitung für den Spieler-Assistenten.
                ladeStand().then(() => {
                  phase = "stufe";
                  merkeStelle("stufe");
                });
              } else schliesse();
            }}
          />
        {:else if phase === "geraet"}
          <Geraeteeinrichtung
            fertig={() => {
              weg = "geraet";
              phase = "stufe";
              merkeStelle("stufe");
            }}
            zurueck={() => (phase = "start")}
          />
        {:else if phase === "start" && wegwahl}
          <!-- 0.4.1: Beim ersten Start nur ein Satz und die drei Wege, ohne
               zweite Karte und ohne doppelten „Weiter“. -->
          <p class="gruss">
            {willkommen || "Schön, dass du da bist. In wenigen Schritten ist Kaiserreich bereit."}
            <span class="leise">Alles lässt sich später in den Einstellungen ändern.</span>
          </p>
        {:else if phase === "start"}
          <Karte titel="Willkommen">
            {#if willkommen}
              <p>{willkommen}</p>
            {:else if rolle === "spieler"}
              <p>Schön, dass du da bist. In wenigen Schritten ist Kaiserreich für dich bereit.</p>
            {:else}
              <p>Schön, dass du da bist. In wenigen Schritten ist Kaiserreich bereit.</p>
            {/if}
            <p class="leise">
              Du kannst jeden Schritt überspringen. Alles, was du hier einstellst, findest du später in den Einstellungen wieder, und den
              Assistenten startest du dort jederzeit erneut.
            </p>
          </Karte>
        {/if}
        {#if phase === "start" && wegwahl}
            <h2 class="frage">Wie fängst du an?</h2>
            <div class="wege">
              <Karte titel="Neu als Spielleitung">
                <p>Du richtest Kaiserreich zum ersten Mal ein, mit eigenem Datenordner.</p>
                <Knopf art="haupt" onclick={beginneNeu}>Neu einrichten</Knopf>
              </Karte>
              <Karte titel="Schon auf einem anderen PC eingerichtet?">
                <p>Läuft Kaiserreich bei dir schon auf einem anderen PC mit dem Abgleich deiner Geräte, holt sich dieser PC dort alles.</p>
                <Knopf onclick={() => (phase = "geraet")} disabled={vorschau}>Von meinem anderen PC holen</Knopf>
              </Karte>
              <Karte titel="Du bist Spieler?">
                <p>Hast du von deiner Spielleitung eine Einladung oder ein Spielerpaket bekommen, geht es hier entlang.</p>
                <Knopf
                  onclick={() => {
                    z.spielerweg = true;
                    phase = "spielerweg";
                    weg = "spieler";
                    merkeStelle("spielerweg");
                  }}
                  disabled={vorschau}>Ich bin Spieler und habe eine Einladung</Knopf
                >
              </Karte>
            </div>
        {:else if phase === "stufe"}
          <h2 class="frage">Wie gründlich möchtest du einrichten?</h2>
          <div class="stufen">
            {#each stufen as s (s)}
              {@const l = schritteDer(rolle, anpassung, s, umgebung)}
              <button type="button" class="stufe" data-stufe={s} onclick={() => waehleStufe(s)}>
                <Bildplatz kennung={bild(s)} groesse="8rem" />
                <strong>{STUFENNAME[s]}</strong>
                <span>{l.length} {l.length === 1 ? "Einstellung" : "Einstellungen"}, {dauertext(l)}</span>
                <span class="leise klein">{STUFENTEXT[s]}</span>
              </button>
            {/each}
          </div>
        {:else if uebersicht}
          <div class="schrittkopf">
            <div>
              <h2>Such dir aus, was du einstellen möchtest</h2>
              <p class="leise">Ein Klick öffnet den Punkt. Was du nicht öffnest, bleibt, wie es ist.</p>
            </div>
            {@render sichtwahl()}
            {@render alleKnopf()}
          </div>
          <!-- Kleine Kacheln stehen dicht in einem Raster, die Gruppe steht klein auf der Kachel. -->
          {#each sicht === "klein" ? [null] : gruppenImLauf as g (g)}
            {#if g !== null && gruppenImLauf.length > 1}<h3 class="gruppe">{gruppenname(g)}</h3>{/if}
            <ul class="punkte" class:klein={sicht === "klein"} data-ansicht={sicht}>
              {#each liste as e, i (e.kennung)}
                {#if g === null || e.gruppe === g}
                  {@const wert = jetzigerWert(z, e.kennung)}
                  <li class:auf={auf === e.kennung}>
                    <button type="button" class="punkt" aria-expanded={auf === e.kennung} onclick={() => zeige(i, auf !== e.kennung)}>
                      <strong>{e.titel}</strong>
                      {#if g === null && gruppenname(e.gruppe) !== e.titel}<span class="leise klein">{gruppenname(e.gruppe)}</span>{/if}
                      <span class="leise klein">{wert ?? (angesehen.includes(e.kennung) ? "Angesehen" : e.pflicht ? "Gehört dazu" : "Noch nicht angesehen")}</span>
                    </button>
                    {#if auf === e.kennung && schritt}
                      <div class="aufgeklappt">
                        <p class="leise">{e.text}</p>
                        {@render punkt(schritt)}
                      </div>
                    {/if}
                  </li>
                {/if}
              {/each}
            </ul>
          {/each}
        {:else if phase === "schritt" && schritt}
          <div class="schrittkopf">
            <Bildplatz kennung={`gruppe-${schritt.gruppe}`} groesse="3rem" />
            <div>
              <h2>{schritt.titel}</h2>
              <p class="leise">{schritt.text}</p>
            </div>
            {@render sichtwahl()}
            {@render alleKnopf()}
          </div>
          {@render punkt(schritt)}
        {:else if phase === "zusammenfassung"}
          <Karte titel="Zusammenfassung">
            <ul class="zusammenfassung">
              {#each liste as e, i (e.kennung)}
                {@const wert = jetzigerWert(z, e.kennung)}
                <li>
                  <span><strong>{e.titel}</strong></span>
                  <span class="leise">{uebersprungen.includes(e.kennung) ? "Übersprungen" : (wert ?? "Eingerichtet")}</span>
                  <Knopf art="still" onclick={() => zeige(i, true)}>Ändern</Knopf>
                </li>
              {/each}
            </ul>
          </Karte>
        {:else if phase === "fertig"}
          <Karte titel="Alles bereit">
            <div class="fertig">
              <Bildplatz kennung="abschluss" groesse="8rem" />
              <div>
                {#if abschluss}
                  <p>{abschluss}</p>
                {:else if liste.length === 0}
                  <p>Hier gibt es nichts mehr einzurichten.</p>
                {:else}
                  <p>Kaiserreich ist eingerichtet. Im Hauptmenü geht es mit „Weiter“ los.</p>
                {/if}
                <p class="leise">Alles findest du unter Einstellungen wieder. Dort startest du den Assistenten auch neu, auf Wunsch nur für eine Gruppe.</p>
              </div>
            </div>
          </Karte>
        {/if}
      </div>
    </div>

    <footer>
      {#if phase === "spielerweg"}
        {#if !z.schutz?.spielerordner}
          <Knopf
            art="still"
            onclick={() => {
              z.spielerweg = false;
              phase = "start";
            }}>Zurück zur Einrichtung für die Spielleitung</Knopf
          >
        {/if}
      {:else if phase === "geraet" || phase === "laden"}
        <span class="platz"></span>
      {:else if phase === "start" || phase === "fortsetzen"}
        <Knopf art="still" onclick={vorschau ? schliesse : ueberspringeAlles}>{z.ersteinrichtung && !vorschau ? "Einrichtung überspringen" : "Schließen"}</Knopf>
        <span class="platz"></span>
        {#if phase === "start" && !wegwahl}<Knopf art="haupt" onclick={beginneNeu}>Weiter</Knopf>{/if}
      {:else if phase === "fertig"}
        <span class="platz"></span>
        {#if stufenlauf && danach}
          <Knopf onclick={naechsteStufe}>Mit der nächsten Stufe weitermachen</Knopf>
        {/if}
        <Knopf art="haupt" onclick={vorschau ? schliesse : fertig}>Fertig</Knopf>
      {:else}
        <Knopf art="still" onclick={() => (vorschau ? schliesse() : (fragtAbbruch = true))}>{vorschau ? "Vorschau schließen" : "Abbrechen"}</Knopf>
        <span class="platz"></span>
        {#if phase !== "stufe" || !(rolle === "spieler" && start.art !== "erst")}
          {#if !(phase === "schritt" && (stelle === 0 || uebersicht) && !stufenlauf)}
            <Knopf onclick={zurueck}>Zurück</Knopf>
          {/if}
        {/if}
        {#if phase === "schritt"}
          {#if !schritt?.pflicht && !uebersicht}<Knopf art="still" onclick={ueberspringe}>Überspringen</Knopf>{/if}
          <Knopf art="haupt" onclick={weiter}>Weiter</Knopf>
        {:else if phase === "zusammenfassung"}
          <Knopf art="haupt" onclick={() => (phase = "fertig")}>Weiter</Knopf>
        {/if}
      {/if}
    </footer>
  </div>
</div>

<style>
  .decke {
    position: absolute;
    inset: calc(var(--leistenhoehe) + var(--testband)) 0 0 0;
    z-index: 20;
    display: grid;
    /* Die Zeile darf nicht höher werden als das Fenster, sonst rutschen die Knöpfe unten hinaus. */
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    place-items: center;
    padding: var(--abstand-4);
    background: var(--schleier);
    backdrop-filter: blur(6px);
  }
  .assistent {
    display: flex;
    flex-direction: column;
    width: min(56rem, 100%);
    max-height: 100%;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-0);
    box-shadow: var(--schatten-2);
    outline: none;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-5);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  header h1 {
    font-size: var(--text-titel);
  }
  .kopf {
    flex: 1;
  }
  .marke,
  .abzeichen {
    display: inline-block;
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    font-size: var(--text-klein);
    font-weight: 600;
  }
  .band {
    padding: var(--abstand-2) 0;
    background: var(--flaeche-1);
  }
  /* Nur die Mitte des Bandes dehnt sich, die gespaltene Spitze bleibt, wie sie ist. */
  .band span {
    display: block;
    height: 1.25rem;
    min-width: 2rem;
    border-style: solid;
    border-width: 0 1rem 0 0.25rem;
    border-image: url("/einrichtung/lesezeichen.webp") 0 48 0 12 fill / 0 1rem 0 0.25rem stretch;
    transition: width var(--tempo);
  }
  .koerper {
    display: flex;
    min-height: 0;
    flex: 1;
  }
  .gruppen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-4) var(--abstand-3);
    border-right: var(--rahmen) solid var(--rand);
    overflow-y: auto;
    flex: none;
  }
  .gruppen button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: none;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .gruppen button:hover {
    background: var(--flaeche-1);
  }
  .gruppen button[aria-current="step"] {
    background: var(--flaeche-2, var(--flaeche-1));
    font-weight: 600;
  }
  .inhalt {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    min-height: 0;
    min-width: 0;
    overflow-y: auto;
  }
  .frage {
    margin: 0;
    font-size: var(--text-titel);
  }
  .wege {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: var(--abstand-3);
  }
  /* Lange Knopftexte brechen um, statt aus der Karte zu ragen (0.4.1). */
  .wege :global(button) {
    white-space: normal;
    max-width: 100%;
    text-align: center;
  }
  .gruss {
    margin: 0;
  }
  .stufen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: var(--abstand-3);
  }
  .stufe {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--abstand-2);
    min-height: 9rem;
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    text-align: center;
    cursor: pointer;
    transition: border-color var(--tempo);
  }
  .stufe:hover,
  .stufe:focus-visible {
    border-color: var(--akzent);
  }
  .stufe strong {
    font-size: var(--text-titel);
  }
  .schrittkopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
  }
  .schrittkopf > div {
    flex: 1 1 16rem;
    min-width: 0;
  }
  .schrittkopf h2 {
    margin: 0;
    font-size: var(--text-titel);
  }
  .schrittkopf p {
    margin: 0;
  }
  .schrittkopf > .sichten {
    display: flex;
    flex: none;
    max-width: 100%;
  }
  .sichten button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .sichten button:not(:first-child) {
    border-left: 0;
  }
  .sichten button[aria-pressed="true"] {
    background: var(--verlauf-akzent);
    color: var(--auf-akzent);
    font-weight: 600;
  }
  .gruppe {
    margin: 0;
    font-size: var(--text-normal);
  }
  .punkte {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .punkte.klein {
    grid-template-columns: repeat(auto-fill, minmax(min(12rem, 100%), 1fr));
  }
  .punkte li {
    min-width: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .punkte li.auf {
    grid-column: 1 / -1;
    border-color: var(--akzent);
  }
  .punkt {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-1) var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .punkte.klein li:not(.auf) {
    display: flex;
  }
  .punkte.klein li:not(.auf) .punkt {
    flex-direction: column;
    flex-wrap: nowrap;
    align-items: flex-start;
    justify-content: flex-start;
  }
  .aufgeklappt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: 0 var(--abstand-3) var(--abstand-3);
  }
  .aufgeklappt > p {
    margin: 0;
  }
  .empfohlen {
    display: flex;
    align-items: flex-start;
    gap: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .empfohlen p {
    margin: var(--abstand-1) 0 0;
  }
  .karten {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  .zusammenfassung {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .zusammenfassung li {
    display: grid;
    grid-template-columns: minmax(10rem, 1fr) minmax(0, 1.5fr) auto;
    align-items: center;
    gap: var(--abstand-3);
  }
  .fertig {
    display: flex;
    align-items: flex-start;
    gap: var(--abstand-4);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-5);
    border-top: var(--rahmen) solid var(--rand);
  }
  .platz {
    flex: 1;
  }
</style>
