<script lang="ts">
  // „Von Hand geben“ (0.6.4): Die Spielleitung gibt einem Charakter jeden
  // Eintrag der Regeln, auch wenn er ihn nach den Regeln nicht haben dürfte.
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { gibVonHand, nimmVonHand, VON_HAND } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import type { Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname, nameVon, passt } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";
  import Regelkurz from "./Regelkurz.svelte";
  let { blatt, onschliessen }: { blatt: Bogenblatt; onschliessen: () => void } = $props();
  const HOECHSTENS = 60;
  let suche = $state("");
  let liste = $state("");
  let gewaehlt = $state<Regeleintrag | null>(null);
  let grund = $state("");
  const gegeben = $derived((blatt.bogen?.wahl ?? []).filter((w) => w.von_hand && !w.besonderheit));
  const gefunden = $derived(suche.trim() || liste ? buch.eintraege.filter((e) => VON_HAND[e.liste] && (!liste || e.liste === liste) && (!suche.trim() || passt(e, suche.trim()))) : []);
  // Treffer im Namen zuerst, dann Zufallsfunde im Text.
  const imNamen = (e: Regeleintrag) => e.name.toLowerCase().includes(suche.trim().toLowerCase());
  const passend = $derived([...gefunden.filter(imNamen), ...gefunden.filter((e) => !imNamen(e))]);
  const hat = (e: Regeleintrag) => !VON_HAND[e.liste].ding && [...(blatt.bogen?.wahl ?? []).filter((w) => w.art === VON_HAND[e.liste].art), ...(blatt.bogen?.faehigkeiten ?? [])].some((w) => w.vorlage === e.id);
  async function gib() {
    const e = gewaehlt;
    if (e && (await blatt.aendere((b) => gibVonHand(b, e, grund, blatt.rechnung?.level ?? 0), `„${e.name}“ von Hand gegeben`))) {
      gewaehlt = null;
      grund = "";
    }
  }
</script>

<Fenster breit titel="Von Hand geben" {onschliessen}>
  <p class="leise">Gib diesem Charakter etwas aus den Regeln, auch wenn er es nicht haben dürfte oder eine Grenze überschritten wäre. Es wirkt wie sonst, zählt bei keiner Grenze mit und steht beim Prüfen unter „Bewusst abweichend“.</p>
  {#if gegeben.length}
    <section aria-label="Schon gegeben">
      <h3>Schon gegeben</h3>
      <ul>
        {#each gegeben as w (w.id)}
          <li><span><strong>{nameVon(w.vorlage, buch.finde)}</strong>{#if w.text}<span class="leise"> {w.text}</span>{/if}</span><Knopf art="still" aria-label={`${nameVon(w.vorlage, buch.finde)} wegnehmen`} onclick={() => blatt.aendere((b) => nimmVonHand(b, w.id), `„${nameVon(w.vorlage, buch.finde)}“ weggenommen`)}>Wegnehmen</Knopf></li>
        {/each}
      </ul>
    </section>
  {/if}
  <div data-zuerst><Textfeld beschriftung="Suchen in allen Listen" type="search" bind:wert={suche} placeholder="Name oder Wort im Text" /></div>
  <div class="listen" role="group" aria-label="Nur diese Liste">
    {#each Object.entries(VON_HAND) as [id, v] (id)}<button type="button" aria-pressed={liste === id} onclick={() => (liste = liste === id ? "" : id)}>{v.titel}</button>{/each}
  </div>
  <div class="spalten">
    <ul class="treffer">
      {#each passend.slice(0, HOECHSTENS) as e (e.id)}
        <li><button type="button" disabled={hat(e)} aria-pressed={gewaehlt?.id === e.id} onclick={() => (gewaehlt = e)}><strong>{e.name}</strong> <span class="leise">{[VON_HAND[e.liste].titel, gruppenname(e.gruppe, buch.finde), hat(e) ? "hat er schon" : ""].filter(Boolean).join(", ")}</span></button></li>
      {:else}
        <li class="leise">{suche.trim() || liste ? "Dazu steht nichts in den Regeln." : "Such nach einem Namen oder wähle eine Liste."}</li>
      {/each}
      {#if passend.length > HOECHSTENS}<li class="leise">Und {passend.length - HOECHSTENS} weitere. Such genauer.</li>{/if}
    </ul>
    {#if gewaehlt}
      <article>
        <h3>{gewaehlt.name}</h3>
        <Regelkurz eintrag={gewaehlt} />
        {#if VON_HAND[gewaehlt.liste].einmal}<p class="leise">Ersetzt, was dort jetzt steht.</p>{/if}
        {#if !VON_HAND[gewaehlt.liste].ding && gewaehlt.liste !== "zauber"}<Textfeld beschriftung="Grund (freiwillig)" bind:wert={grund} />{/if}
        <Knopf art="haupt" onclick={gib}>Geben</Knopf>
      </article>
    {/if}
  </div>
  {#if blatt.fehler}<p class="fehler">{blatt.fehler}</p>{/if}
  {#snippet fuss()}<Knopf onclick={onschliessen}>Fertig</Knopf>{/snippet}
</Fenster>

<style>
  h3,
  p,
  ul {
    margin: 0;
  }
  h3 {
    font-size: 1em;
    color: var(--akzent-text);
  }
  ul {
    padding: 0;
    list-style: none;
  }
  section li {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
    border-top: var(--rahmen) solid var(--rand);
  }
  .listen {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover:not(:disabled),
  button[aria-pressed="true"] {
    border-color: var(--bogen-siegel);
  }
  button:disabled {
    opacity: 0.6;
    cursor: default;
  }
  .spalten {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 17em), 1fr));
    align-items: start;
    gap: var(--abstand-3);
  }
  .treffer {
    display: flex;
    flex-direction: column;
    gap: 2px;
    max-height: 22em;
    overflow-y: auto;
  }
  .treffer button {
    width: 100%;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .fehler {
    color: var(--gefahr);
  }
</style>
