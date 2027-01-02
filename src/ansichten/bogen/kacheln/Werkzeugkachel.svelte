<script lang="ts">
  // Ein Werkzeug der Kampagne, klein am Bogen (0.6.13). Ein Klick öffnet es
  // groß, in seinem gewählten Aussehen. Geändert wird hier nichts daran: Siegel
  // und Fächer gehören der Seite der Kampagne, nur ins Buch schreibt man.
  import Textfeld from "../../../design/Textfeld.svelte";
  import Knopf from "../../../design/Knopf.svelte";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import { kampagnen } from "../../../lib/kampagnen.svelte";
  import { EINTRAG, istTagebuch } from "../../../lib/tagebuch";
  import { gefiltert } from "../../../lib/werkzeug";
  import { buchVon, type Werkzeugkachel } from "../../../lib/werkzeugkacheln";
  import { holeZustand } from "../../../lib/zustand.svelte";
  import Sternkarte from "../../kampagne/Sternkarte.svelte";
  import Werkzeugansicht from "../../kampagne/Werkzeugansicht.svelte";
  import Sternbildchen from "./Sternbildchen.svelte";
  import Fenster from "../Fenster.svelte";

  let { blatt, kachel }: { blatt: Bogenblatt; kachel: Werkzeugkachel } = $props();
  const z = holeZustand();
  const w = $derived(kachel.werkzeug);
  const name = $derived(w.name || "Werkzeug");
  const zeilen = $derived(w.zeilen ?? []);
  $effect(() => {
    for (const x of zeilen) kampagnen.hole(kachel.kampagne, x.bild);
  });
  const bild = (n: string | undefined) => kampagnen.datei(kachel.kampagne, n);
  const belegt = $derived(zeilen.filter((x) => x.platz).sort((a, b) => a.platz! - b.platz!));
  const entfacht = $derived(zeilen.filter((x) => x.status === "erfuellt").length);
  const vergeben = $derived(zeilen.filter((x) => x.status === "bestanden").length);
  /** Die letzten Einträge dieses Charakters, der neueste zuerst. */
  const eintraege = $derived((blatt.bogen?.bucheintraege ?? []).filter((e) => e.buch === buchVon(kachel.id) && (!istTagebuch(w) || e.register === EINTRAG)).sort((a, b) => (b.am ?? 0) - (a.am ?? 0)));
  const schreibregister = $derived(istTagebuch(w) ? [{ id: EINTRAG }] : (w.register ?? []));
  const MEHR = 5;
  let suche = $state("");
  const treffer = $derived(suche.trim() ? gefiltert(w, suche, "") : zeilen);
  let offen = $state(false);
  let beginnt = $state("");
  const oeffne = (register = "") => ([offen, beginnt] = [true, register]);
</script>

{#if w.art === "faecher"}
  <ul class="reihe">
    {#each belegt as x (x.id)}
      <li><button type="button" class="ding" aria-label={`${x.name || "Ohne Namen"}: ${name} öffnen`} onclick={() => oeffne()}>{#if bild(x.bild)}<img src={bild(x.bild)} alt="" draggable="false" />{:else}<span>{(x.name || "?").slice(0, 1)}</span>{/if}<span class="karte" aria-hidden="true"><strong>{x.name || "Ohne Namen"}</strong>{#if x.text}<span>{x.text}</span>{/if}</span></button></li>
    {:else}<li class="leise">Noch kein Fach belegt.</li>{/each}
  </ul>
{:else if w.art === "siegel"}
  <button type="button" class="siegelreihe" aria-label={`${vergeben} von ${zeilen.length} Siegeln vergeben: ${name} öffnen`} onclick={() => oeffne()}>
    {#each zeilen as x (x.id)}<span class="marke {x.status || 'offen'}" title={x.name}></span>{/each}
    <span>{vergeben} von {zeilen.length}</span>
  </button>
{:else if w.art === "buch"}
  {#each eintraege.slice(0, 3) as e (e.id)}
    <button type="button" class="eintrag" onclick={() => oeffne()}><strong>{e.name || "Ohne Titel"}</strong><span class="leise">{e.register ?? ""}</span></button>
  {:else}<p class="leise">Noch kein Eintrag.</p>{/each}
  {#if !z.darfRegeln}<div class="knoepfe">{#each schreibregister as r (r.id)}<Knopf onclick={() => oeffne(r.id)}>Neuer Eintrag{!istTagebuch(w) && (w.register?.length ?? 0) > 1 ? ` in „${r.id}“` : ""}</Knopf>{/each}</div>{/if}
{:else if w.art === "sternkarte"}
  <button type="button" class="himmel" aria-label={`${entfacht === 1 ? "Ein Stern" : `${entfacht || "Noch kein"} ${entfacht ? "Sterne" : "Stern"}`} entfacht: ${name} öffnen`} onclick={() => oeffne()}><Sternbildchen werkzeug={w} /></button>
{:else}
  <Textfeld beschriftung={`In „${name}“ suchen`} bind:wert={suche} type="search" />
  <ul class="zeilen">
    {#each treffer.slice(0, MEHR) as x (x.id)}<li><strong>{x.name}</strong><span class="leise">{[x.text, ...(x.felder ?? []).map((f) => f.wert)].filter(Boolean).join(", ")}</span></li>{:else}<li class="leise">Dazu steht hier nichts.</li>{/each}
  </ul>
  {#if treffer.length > MEHR}<p class="leise">{treffer.length - MEHR} weitere</p>{/if}
{/if}
<div class="knoepfe"><Knopf art="still" aria-label={`${name} groß öffnen`} onclick={() => oeffne()}>Öffnen</Knopf></div>
{#if z.darfRegeln}<p class="leise">Du siehst alles, auch das Verborgene.</p>{/if}
{#if offen && w.art === "sternkarte"}
  <Sternkarte kampagne={kachel.kampagne} werkzeug={w} onschliessen={() => (offen = false)} />
{:else if offen}
  <Fenster ganz titel={name} onschliessen={() => (offen = false)}>
    <Werkzeugansicht kampagne={kachel.kampagne} werkzeug={w} {beginnt} />
    {#snippet fuss()}<Knopf onclick={() => (offen = false)}>Schließen</Knopf>{/snippet}
  </Fenster>
{/if}

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  p {
    margin: 0;
  }
  .himmel {
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    border-radius: var(--ecke-1);
    overflow: hidden;
    cursor: pointer;
  }
  .himmel:hover,
  .himmel:focus-visible {
    box-shadow: 0 0 0 2px var(--stern-feuer);
    outline: none;
  }
  button.ding,
  button.siegelreihe,
  button.eintrag {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .ding {
    position: relative;
    display: grid;
    /* Sonst wächst die Zeile mit einem hohen Bild über das Fach hinaus. */
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    place-items: center;
    width: 3rem;
    height: 3rem;
    padding: 2px;
    border-radius: var(--ecke-1);
    box-shadow: inset 0 0 0 1px var(--rand);
  }
  .ding img {
    width: 100%;
    height: 100%;
    min-height: 0;
    object-fit: contain;
  }
  .karte {
    position: absolute;
    z-index: 20;
    bottom: calc(100% + 4px);
    left: 0;
    display: none;
    width: max-content;
    max-width: 16rem;
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
    text-align: left;
    pointer-events: none;
  }
  .ding:hover .karte,
  .ding:focus-visible .karte {
    display: grid;
    gap: var(--abstand-1);
  }
  .siegelreihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1);
    padding: 0;
  }
  .marke {
    width: 1.4rem;
    height: 1.4rem;
    border-radius: 50%;
    box-shadow: inset 0 0 0 2px var(--rand);
  }
  .marke.angemeldet {
    box-shadow: inset 0 0 0 2px var(--akzent);
  }
  .marke.bestanden {
    background: var(--akzent);
    box-shadow: inset 0 -3px 4px var(--rolle-schatten);
  }
  .eintrag {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    width: 100%;
    padding: var(--abstand-1) 0;
    text-align: left;
  }
  .zeilen li {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--abstand-2);
    padding: var(--abstand-1) 0;
    overflow-wrap: anywhere;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin-top: var(--abstand-1);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
