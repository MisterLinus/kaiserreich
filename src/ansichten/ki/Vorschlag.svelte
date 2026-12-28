<script lang="ts">
  // Ein Vorschlag mit „Annehmen“, „Bearbeiten“, „Ablehnen“ und „Später“
  // (0.5.0, Schritt 4). Ob er in den Artikel darf, entscheidet allein der
  // Kern. Hier steht nur, was er geantwortet hat.
  import { angefangen } from "../../lib/angefangen.svelte";
  import { tick, untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { fehlertext, nimmKivorschlagAn, type Kiakte, type Kiaktenansicht, type Kiannahme, type Kinachfrage, type Kipunkt, type Kivorschlag, type Kiwunsch } from "../../lib/kern";
  import { artikelseite, bearbeitungsseite, kiseite, stosseTextAn } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import Ablehnen from "./Ablehnen.svelte";
  import Auftragsdialog from "./Auftragsdialog.svelte";
  import { angefangene, punktschluessel } from "./Entscheidungsformular.svelte";
  import { kientwurf } from "./entwurf.svelte";
  import { geheZu, mehrzahl, ohneZiele } from "./texte";
  import Vergleich from "./Vergleich.svelte";

  let { bereich, akte, v, lage = "offen", bearbeitet = null, neuerBericht = null, gesperrt = false, neuschreiber = null, onansicht, ongeaendert }: {
    bereich: string;
    akte: Kiakte;
    v: Kivorschlag;
    lage?: Kiaktenansicht["lagen"][number]["lage"];
    /** Der angenommene Text, wenn er vorher bearbeitet wurde. */
    bearbeitet?: string | null;
    /** Wo die angenommene neue Fassung steht, bei der Lage „neu_geschrieben“. */
    neuerBericht?: string | null;
    /** Der Fund dazu ist abgelehnt. */
    gesperrt?: boolean;
    /** Welches Profil die Stelle neu schreibt, laut Kern. */
    neuschreiber?: string | null;
    onansicht: (neu: Kiaktenansicht, punkt: Kipunkt) => void;
    /** Im Artikel steht jetzt etwas anderes, durch diesen Vorschlag. */
    ongeaendert: (punkt: Kipunkt) => void;
  } = $props();
  const z = holeZustand();

  // Der Vorschlag gilt der Fassung im Wiki, nicht dem Entwurf im Editor (0.6.10).
  untrack(() => void angefangen.lade(bereich));
  const entwurf = untrack(() => kientwurf(bereich, akte.id, v.nr));
  /** Ob der bearbeitete Text wirklich weg soll. */
  let verwerfen = $state(false);
  let neuigkeit = $state(false);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let antwort = $state.raw<Exclude<Kiannahme, { art: "angenommen" }> | null>(null);
  /** Schon beantwortete Rückfragen. Kommt danach noch eine, fragt der Kern sonst beide im Wechsel. */
  let schon: Kinachfrage[] = [];
  /** Der Text, dem die Antwort galt. */
  let geprueft = $state("");
  /** Wozu gerade eine Vorschau offen ist. */
  let auftrag = $state.raw<Partial<Kiwunsch> | null>(null);
  let stelle = $state<HTMLElement>();
  let feld = $state<HTMLTextAreaElement>();

  const geaendert = $derived(lage === "geaendert" || antwort?.art === "geaendert");
  const abgelehnt = $derived(!["offen", "zurueckgestellt"].includes(v.bescheid));
  const text = $derived(entwurf.eigener ?? v.neu);
  /** Womit eine Entscheidung zu dieser Stelle beginnt. Der Fund sagt mehr als der Grund für den neuen Text. */
  const vorlage = $derived.by(() => {
    const fund = akte.bericht?.funde.find((f) => f.nr === v.fund);
    const alle = new Map([[v.artikel, v.titel], ...(fund?.stellen ?? []).filter((s) => s.ort !== "entscheidung").map((s) => [s.kennung, s.titel] as const)]);
    return { thema: ohneZiele(fund?.titel ?? v.titel), erklaerung: ohneZiele(fund?.erklaerung ?? v.grund), artikel: [...alle].map(([kennung, titel]) => ({ kennung, titel })) };
  });
  /** Mehrere Fassungen derselben Stelle tragen ihre Nummer, sonst hießen alle gleich. */
  const was = $derived.by(() => {
    const alle = akte.wunsch.art === "kreativ" ? (akte.bericht?.vorschlaege ?? []) : [];
    return alle.length > 1 ? `Fassung ${alle.findIndex((x) => x.nr === v.nr) + 1}` : "Vorschlag";
  });
  const wozu = $derived(`${was} für „${v.titel}“`);
  /** Eine angefangene Entscheidung bleibt, auch wenn der Vorschlag inzwischen erledigt ist. */
  const formular = $derived((gesperrt || lage === "angenommen" || lage === "neu_geschrieben") && angefangene.has(punktschluessel(bereich, { akte: akte.id, was: "vorschlag", nr: v.nr })));
  const NEU_SCHREIBEN = "Neu schreiben lassen, nur mit Offenem";
  const NACHFRAGE: Record<Kinachfrage, string> = {
    geheimes: "Diese Stelle ist offen, aber der Auftrag kannte Geheimes. Vergleiche beide Fassungen, bevor du annimmst.",
    artikel_geaendert: "Der Artikel hat sich seit der Prüfung an anderer Stelle geändert. Sieh dir beide Fassungen noch einmal an.",
    fundstelle_geaendert: "Eine andere Fundstelle hat sich seit der Prüfung geändert. Sieh nach, ob der Vorschlag noch stimmt.",
  };

  // Kommt der Bericht neu herein, gilt sein Stand und nicht mehr die Antwort von vorhin.
  $effect(() => {
    void v;
    const jetzt = lage;
    untrack(() => {
      if (antwort && jetzt !== (antwort.art === "geaendert" ? "geaendert" : "offen")) antwort = null;
    });
  });

  /** Der gedrückte Knopf ist gleich weg oder gesperrt. Wer schon woanders ist, bleibt dort. */
  async function fokus() {
    await tick();
    const hier = document.activeElement;
    if (!hier || hier === document.body || stelle?.contains(hier)) stelle?.focus();
  }

  async function nimmAn(bestaetigt: Kinachfrage[] = []) {
    if (laeuft) return;
    laeuft = true;
    fehler = null;
    schon = bestaetigt;
    geprueft = text;
    const [b, artikel, titel, absatz] = [bereich, v.artikel, v.titel, v.absatz];
    const punkt: Kipunkt = { akte: akte.id, was: "vorschlag", nr: v.nr };
    try {
      const a = await nimmKivorschlagAn(b, akte.id, v.nr, text === v.neu ? null : text, bestaetigt, neuigkeit);
      if (a.art !== "angenommen") {
        antwort = a;
        if (a.art === "geaendert") void fokus();
        return;
      }
      antwort = null;
      entwurf.eigener = null;
      // Ein schon offener Tab mit dem Artikel lädt neu.
      stosseTextAn(b, artikel);
      z.melde(`Angenommen. „${titel}“ ist geändert.`, {
        text: "Ansehen",
        tu: () => {
          const seite = artikelseite(b, artikel);
          z.absatzziel = absatz ? { seite, absatz } : null;
          z.oeffneSeite(seite);
        },
      });
      ongeaendert(punkt);
      void fokus();
    } catch (f) {
      antwort = null;
      fehler = fehlertext(f);
      void fokus();
    } finally {
      laeuft = false;
    }
  }
  function zurueck() {
    antwort = null;
    void fokus();
  }
  async function bearbeite() {
    antwort = null;
    fehler = null;
    entwurf.eigener = text;
    await tick();
    feld?.focus();
  }
  function verwirf() {
    verwerfen = false;
    antwort = null;
    fehler = null;
    entwurf.eigener = null;
    void fokus();
  }
  function frageNachWunsch() {
    antwort = null;
    entwurf.wunsch ??= "";
  }
  function neuSchreiben() {
    // Was am Fund beteiligt war, soll mit. Geheimes daran lässt der Kern weg.
    const stellen = akte.bericht?.funde.find((f) => f.nr === v.fund)?.stellen ?? [];
    const beteiligt = [...stellen.filter((s) => s.ort !== "entscheidung").map((s) => s.kennung), ...(akte.wunsch.dazu ?? [])];
    const dazu = [...new Set(beteiligt)].filter((k) => k !== v.artikel).slice(0, 15);
    auftrag = { art: "korrektur", profil: neuschreiber ?? "wiki-lektor", artikel: v.artikel, absatz: v.absatz, dazu, text: entwurf.wunsch?.trim() ?? "", aus: { akte: akte.id, was: "vorschlag", nr: v.nr } };
  }
  /** Eine Frage bekommt den Fokus, aber keiner ihrer Knöpfe: Ein zweiter Druck auf die Taste nähme sonst an. */
  const hinsehen = (e: HTMLElement) => e.focus();
  const zitate = (worte: string[]) => worte.map((w) => `„${w}“`).join(", ");
</script>

<section aria-label={`${was} für ${v.titel}`} data-welt={bereich} tabindex="-1" bind:this={stelle}>
  <p class="ort">{was} für <a href="#{artikelseite(bereich, v.artikel)}" data-artikel={v.artikel} onclick={(e) => geheZu(z, bereich, v.artikel, e, v.absatz)}>{v.titel}</a></p>
  {#if v.grund}<p class="text">{ohneZiele(v.grund)}</p>{/if}

  {#if antwort?.art === "nachfragen"}
    {@const a = antwort}
    <div class="frage" role="group" aria-label="Rückfrage" tabindex="-1" use:hinsehen>
      {#each a.gruende as g (g)}<Hinweis art="warnung" ruhig>{NACHFRAGE[g]}</Hinweis>{/each}
      <Vergleich links={{ name: "Jetzt", text: a.alt }} rechts={{ name: entwurf.eigener === null ? "Vorschlag" : "Dein Text", text: a.neu }} />
      <div class="reihe">
        {#if a.gruende.includes("geheimes")}<Knopf art="haupt" disabled={laeuft} onclick={frageNachWunsch}>{NEU_SCHREIBEN}</Knopf>{/if}
        <Knopf disabled={laeuft} onclick={() => nimmAn([...schon, ...a.gruende])}>Trotzdem annehmen</Knopf>
        <Knopf art="still" disabled={laeuft} onclick={zurueck}>Abbrechen</Knopf>
      </div>
    </div>
  {:else if antwort?.art === "geaendert"}
    <Vergleich links={{ name: "Steht jetzt da", text: antwort.jetzt ?? "Diese Stelle gibt es nicht mehr." }} rechts={{ name: entwurf.eigener === null ? "Vorschlag" : "Dein Text", text: antwort.neu }} />
  {:else if lage === "angenommen" && bearbeitet !== null}
    <Vergleich links={{ name: "Vorher", text: v.alt }} rechts={{ name: "Dein Text", text: bearbeitet }} />
  {:else}
    <Vergleich
      links={{ name: lage === "angenommen" ? "Vorher" : geaendert || lage === "neu_geschrieben" ? "Bei der Prüfung" : "Jetzt", text: v.alt }}
      rechts={{ name: "Vorschlag", text: v.neu }}
      verdacht={antwort?.art === "abgewiesen" && geprueft === v.neu ? antwort.verdacht : v.verdacht}
    />
  {/if}
  {#if v.verliert && lage !== "angenommen" && lage !== "neu_geschrieben"}
    <p class="leise">
      {mehrzahl(v.verliert, "Verweis fällt", "Verweise fallen")} dabei weg.{v.verliert_geheim ? ` Davon ${v.verliert_geheim === 1 ? "führt einer zu einem geheimen Artikel" : `führen ${v.verliert_geheim} zu geheimen Artikeln`}.` : ""}
    </p>
  {/if}

  {#if lage === "angenommen"}
    <div class="reihe">
      <span>{bearbeitet === null ? "Angenommen" : "Angenommen, von dir bearbeitet"}</span>
      <Knopf art="still" data-seite={kiseite(bereich, "verlauf")} onclick={() => z.flaeche.zeige(kiseite(bereich, "verlauf"))}>Im Verlauf zurücknehmen</Knopf>
    </div>
  {:else if lage === "neu_geschrieben"}
    <div class="reihe">
      <span>Neu geschrieben und angenommen</span>
      {#if neuerBericht}
        {@const seite = kiseite(bereich, `bericht-${neuerBericht}`)}
        <Knopf art="still" data-seite={seite} onclick={() => z.flaeche.zeige(seite)}>Neuen Bericht öffnen</Knopf>
      {/if}
    </div>
  {:else if !gesperrt && antwort?.art !== "nachfragen"}
    {#if !abgelehnt}
      {#if geaendert}
        <p>Diese Stelle hat sich seit der Prüfung geändert. Der Vorschlag passt nicht mehr. Lass sie neu prüfen.</p>
        {#if entwurf.eigener !== null}
          <label class="feld">
            <span>Dein Text, zum Kopieren</span>
            <textarea rows="5" readonly value={entwurf.eigener}></textarea>
          </label>
        {/if}
      {:else if lage === "ohne_kennung"}
        <p>Speichere den Artikel einmal im Editor, dann lässt sich der Vorschlag annehmen.</p>
      {:else}
        {#if entwurf.eigener !== null}
          <label class="feld">
            <span>Dein Text für die ganze Stelle</span>
            <textarea rows="5" readonly={laeuft} value={entwurf.eigener} bind:this={feld} oninput={(e) => ((entwurf.eigener = e.currentTarget.value), (antwort = null), (fehler = null))}></textarea>
          </label>
        {/if}
        {#if antwort?.art === "abgewiesen"}
          {@const a = antwort}
          <div class="frage" role="group" aria-label="Abgewiesen" tabindex="-1" use:hinsehen>
            {#if a.grund === "verdacht"}
              {@const worte = a.verdacht.map((w) => w.wort)}
              <Hinweis art="fehler">So nicht: {zitate(worte)} {worte.length === 1 ? "steht" : "stehen"} nur in Geheimem. Ändere den Text oder lass ihn nur mit Offenem neu schreiben.</Hinweis>
              {#if geprueft !== v.neu}<Vergleich links={{ name: "Jetzt", text: v.alt }} rechts={{ name: "Dein Text", text: geprueft }} verdacht={a.verdacht} />{/if}
            {:else if a.grund === "geheimes_fehlt"}
              <Hinweis art="fehler">Etwas, das mitging, ist gelöscht, geändert oder nicht mehr lesbar. Deshalb kann die App deinen Text nicht auf Geheimes prüfen. Nimm den Vorschlag unverändert an oder lass ihn nur mit Offenem neu schreiben.</Hinweis>
            {:else}
              <Hinweis art="fehler">Diese Stelle ist offen, und dein Auftrag durfte Geheimes sehen. Lass sie nur mit Offenem neu schreiben.</Hinweis>
            {/if}
            <div class="reihe">
              <Knopf art="haupt" onclick={frageNachWunsch}>{NEU_SCHREIBEN}</Knopf>
              <Knopf art="still" onclick={zurueck}>Abbrechen</Knopf>
            </div>
          </div>
        {/if}
        {#if entwurf.wunsch !== null}
          <div class="frage" role="group" aria-label="Neu schreiben lassen">
            <label class="feld">
              <span>Was soll an der Stelle anders werden? Dein Text geht mit, also nenne nichts Geheimes.</span>
              <textarea rows="2" bind:value={entwurf.wunsch} use:hinsehen></textarea>
            </label>
            <div class="reihe">
              <Knopf art="haupt" disabled={!entwurf.wunsch.trim()} onclick={neuSchreiben}>Weiter zur Vorschau</Knopf>
              <Knopf art="still" onclick={() => ((entwurf.wunsch = null), zurueck())}>Abbrechen</Knopf>
            </div>
          </div>
        {/if}
        <Schalter beschriftung="Als Neuigkeit für die Spieler zeigen" bind:an={neuigkeit} disabled={laeuft} />
      {/if}
    {/if}
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    {#if angefangen.hat(bereich, v.artikel)}<p class="leise">An diesem Artikel ist ein Entwurf offen. Annehmen ändert die Fassung im Wiki; den Entwurf vergleichst du danach im Editor.</p>{/if}
    <Ablehnen {bereich} punkt={{ akte: akte.id, was: "vorschlag", nr: v.nr }} bescheid={v.bescheid} {wozu} {vorlage} gesperrt={laeuft} {onansicht}>
      {#snippet vorne()}
        {#if geaendert || lage === "ohne_kennung"}
          {#if geaendert}<Knopf art="haupt" onclick={() => (auftrag = akte.wunsch)}>Neu prüfen</Knopf>{/if}
          <Knopf onclick={() => z.oeffneSeite(bearbeitungsseite(bereich, v.artikel))}>Im Editor öffnen</Knopf>
        {:else}
          <!-- Nach „So nicht“ und beim Wunsch ist der nächste Schritt weiter oben. -->
          <Knopf art={antwort?.art === "abgewiesen" || entwurf.wunsch !== null ? "neben" : "haupt"} disabled={laeuft} onclick={() => nimmAn()} aria-label={`${wozu} annehmen`}>{laeuft ? "Wird angenommen …" : "Annehmen"}</Knopf>
          {#if entwurf.eigener === null}
            <Knopf disabled={laeuft} onclick={bearbeite} aria-label={`${wozu} bearbeiten`}>Bearbeiten</Knopf>
          {:else}
            <Knopf disabled={laeuft} onclick={() => (entwurf.eigener === v.neu ? verwirf() : (verwerfen = true))}>Bearbeitung verwerfen</Knopf>
          {/if}
        {/if}
      {/snippet}
    </Ablehnen>
  {/if}
  {#if formular}<Ablehnen {bereich} punkt={{ akte: akte.id, was: "vorschlag", nr: v.nr }} bescheid={v.bescheid} {wozu} {vorlage} {onansicht} />{/if}
</section>

{#if auftrag}<Auftragsdialog {bereich} wunsch={auftrag} ongestartet={() => (entwurf.wunsch = null)} onschliessen={() => (auftrag = null)} />{/if}
{#if verwerfen}<Rueckfrage titel="Deinen Text verwerfen?" text="Danach steht wieder der Vorschlag da. Dein Text ist dann weg." knopf="Verwerfen" gefahr onja={verwirf} onnein={() => (verwerfen = false)} />{/if}

<style>
  section,
  .frage {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .frage {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  p {
    margin: 0;
  }
  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
