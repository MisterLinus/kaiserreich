<script lang="ts">
  // Die drei Punkte im Textfeld einer Kachel (0.5.1): zu den Favoriten, in
  // einen Ordner, eigene Spitznamen. Das Menü liegt über allem anderen, damit
  // keine Kachel und kein Rand es abschneidet.
  import Zeichen from "../design/Zeichen.svelte";
  import { ladeLeseecke, leseecken, merkeAenderung } from "../lib/leseecke.svelte";
  import { FAVORITEN, legeArtikel, nimmArtikel } from "../lib/leseordner";
  import { zuCharakter, zuKampagne } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";
  import Merkliste from "./Merkliste.svelte";

  let { bereich, kennung, titel }: { bereich: string; kennung: string; titel: string } = $props();
  const z = holeZustand();

  const favorit = $derived(leseecken[bereich]?.favoriten?.includes(kennung) ?? false);
  let offen = $state(false);
  let teil = $state<"ordner" | "spitznamen" | null>(null);
  let knopf = $state<HTMLButtonElement | null>(null);
  let menue = $state<HTMLElement | null>(null);

  function schalte() {
    offen = !offen;
    teil = null;
    if (offen && !leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  }
  function schliesse(zurueck = false) {
    offen = false;
    if (zurueck) knopf?.focus();
  }

  /** Ohne Popover (etwa in den Tests) steht das Menü einfach da, wo es hingehört. */
  const OBENAUF = "showPopover" in HTMLElement.prototype;

  /** Stellt das Menü an den Knopf, und zwar dorthin, wo Platz ist. */
  function stelle(el: HTMLElement) {
    const k = knopf!.getBoundingClientRect();
    const rand = 8;
    const links = Math.min(Math.max(rand, k.right - el.offsetWidth), Math.max(rand, innerWidth - el.offsetWidth - rand));
    const unten = innerHeight - k.bottom - rand;
    const oben = k.top - rand;
    const hinauf = unten < Math.min(el.scrollHeight, 320) && oben > unten;
    el.style.left = `${links}px`;
    el.style.maxHeight = `${Math.max(120, Math.min(hinauf ? oben : unten, 400))}px`;
    el.style.top = hinauf ? "auto" : `${k.bottom + 4}px`;
    el.style.bottom = hinauf ? `${innerHeight - k.top + 4}px` : "auto";
  }
  $effect(() => {
    void teil;
    if (!offen || !menue) return;
    if (OBENAUF && !menue.matches(":popover-open")) menue.showPopover();
    stelle(menue);
  });
  $effect(() => {
    if (offen) menue?.querySelector("button")?.focus();
  });
  // Wer Spitznamen festlegen will, schreibt gleich los.
  $effect(() => {
    if (teil === "spitznamen") menue?.querySelector<HTMLInputElement>(".spitz input")?.focus();
  });

  const schalteFavorit = () => {
    const an = !favorit;
    schliesse(true);
    return merkeAenderung(z, bereich, an ? "Gemerkt" : "Nicht mehr gemerkt", (e) => (an ? legeArtikel(e, kennung, null, FAVORITEN) : nimmArtikel(e, kennung, FAVORITEN)), an ? `„${titel}“ steht jetzt bei den Favoriten.` : `„${titel}“ ist kein Favorit mehr. Strg+Z nimmt es zurück.`);
  };

  const drin = (e: Event) => menue?.contains(e.target as Node) || knopf?.contains(e.target as Node);
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || !offen) return;
    e.preventDefault();
    e.stopPropagation();
    schliesse(true);
  }
</script>

<svelte:window onpointerdown={(e) => offen && !drin(e) && schliesse()} onscrollcapture={(e) => offen && !drin(e) && schliesse()} onresize={() => offen && schliesse()} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="rahmen" onkeydown={taste} onfocusout={(e) => offen && e.relatedTarget && !menue?.contains(e.relatedTarget as Node) && e.relatedTarget !== knopf && schliesse()}>
  <button type="button" class="punkte" bind:this={knopf} aria-expanded={offen} aria-label={`Merken und mehr: ${titel}`} title="Merken und mehr" onclick={schalte}><Zeichen name="punkte" /></button>
  {#if offen}
    <div class="menue" popover={OBENAUF ? "manual" : undefined} role="group" aria-label={`Menü zu ${titel}`} bind:this={menue}>
      <button type="button" onclick={schalteFavorit}><Zeichen name="stern" /> {favorit ? "Aus Favoriten entfernen" : "Zu Favoriten hinzufügen"}</button>
      <button type="button" aria-expanded={teil === "ordner"} onclick={() => (teil = teil === "ordner" ? null : "ordner")}><Zeichen name="ordner" /> In Ordner hinzufügen</button>
      {#if teil === "ordner"}<div class="teil"><Merkliste {bereich} {kennung} ordner /></div>{/if}
      <button type="button" aria-expanded={teil === "spitznamen"} onclick={() => (teil = teil === "spitznamen" ? null : "spitznamen")}><Zeichen name="stift" /> Spitznamen festlegen</button>
      {#if z.darfPenPaper}<button type="button" onclick={() => { schliesse(true); zuCharakter.frage(bereich, [{ kennung, titel }]); }}><Zeichen name="person" /> Zu Charakter hinzufügen</button>{/if}
      {#if z.darfRegeln}<button type="button" onclick={() => { schliesse(true); zuKampagne.frage(bereich, [{ kennung, titel }]); }}><Zeichen name="tafel" /> Zu Kampagne hinzufügen</button>{/if}
      {#if teil === "spitznamen"}<div class="teil"><Merkliste {bereich} {kennung} spitznamen /></div>{/if}
    </div>
  {/if}
</span>

<style>
  .rahmen {
    position: absolute;
    right: 2px;
    bottom: 2px;
    display: inline-flex;
  }
  .punkte {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  .punkte :global(svg) {
    stroke-width: 2.6;
  }
  .punkte:hover,
  .punkte[aria-expanded="true"] {
    background: var(--flaeche-3);
    color: var(--text);
  }
  .menue {
    position: fixed;
    inset: auto;
    margin: 0;
    width: 16rem;
    overflow-y: auto;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    font-size: var(--text-normal);
    box-shadow: var(--schatten-2);
  }
  .menue > button {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .menue > button:hover {
    background: var(--flaeche-2);
  }
  .teil {
    padding: 0 var(--abstand-2) var(--abstand-2) var(--abstand-4);
  }
</style>
