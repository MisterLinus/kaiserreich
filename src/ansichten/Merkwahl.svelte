<script lang="ts">
  // „Merken“ am Artikel (0.4.2): fragt, wohin. Favoriten, ein oder mehrere
  // Ordner oder gleich ein neuer. Jeder Haken gilt sofort; Strg+Z nimmt ihn
  // zurück.
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, type LeseEcke } from "../lib/kern";
  import { aendereLeseecke, ladeLeseecke, leseecken, setzeLeseecke, wiederholeLeseecke } from "../lib/leseecke.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const ecke = $derived(leseecken[bereich]);
  const favorit = $derived(ecke?.favoriten?.includes(kennung) ?? false);
  const ordner = $derived(ecke?.ordner ?? []);
  const gemerkt = $derived(favorit || ordner.some((o) => o.artikel.includes(kennung)));

  let offen = $state(false);
  let neu = $state("");
  let rahmen = $state<HTMLElement | null>(null);

  async function aendere(name: string, aendern: (e: LeseEcke) => LeseEcke) {
    try {
      const vorher = await aendereLeseecke(bereich, aendern);
      z.verlauf.merke({ name, zurueck: () => setzeLeseecke(bereich, vorher), wieder: () => wiederholeLeseecke(bereich, vorher) });
    } catch (f) {
      z.melde(`Die Lese-Ecke ließ sich nicht speichern: ${fehlertext(f)}`);
    }
  }

  const mit = (liste: string[] | undefined, an: boolean) => {
    const ohne = (liste ?? []).filter((k) => k !== kennung);
    return an ? [...ohne, kennung] : ohne;
  };
  const setzeFavorit = (an: boolean) => aendere(an ? "Gemerkt" : "Nicht mehr gemerkt", (e) => ({ ...e, favoriten: mit(e.favoriten, an) }));
  const setzeOrdner = (name: string, an: boolean) =>
    aendere(an ? `In Ordner „${name}“ gelegt` : `Aus Ordner „${name}“ entfernt`, (e) => ({
      ...e,
      ordner: (e.ordner ?? []).map((o) => (o.name === name ? { ...o, artikel: mit(o.artikel, an) } : o)),
    }));

  function legeAn(ev: SubmitEvent) {
    ev.preventDefault();
    const name = neu.trim();
    if (!name) return;
    neu = "";
    // Gibt es den Ordner schon, kommt der Artikel einfach hinein.
    const schon = ordner.find((o) => o.name.toLowerCase() === name.toLowerCase());
    if (schon) void setzeOrdner(schon.name, true);
    else void aendere(`Ordner „${name}“ angelegt`, (e) => ({ ...e, ordner: [...(e.ordner ?? []), { name, artikel: [kennung] }] }));
  }

  function ausserhalb(e: PointerEvent) {
    if (offen && rahmen && !rahmen.contains(e.target as Node)) offen = false;
  }
  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape" || !offen) return;
    e.preventDefault();
    e.stopPropagation();
    offen = false;
    rahmen?.querySelector("button")?.focus();
  }
</script>

<svelte:window onpointerdown={ausserhalb} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span class="rahmen" bind:this={rahmen} onkeydown={taste}>
  <Knopf art="still" aria-expanded={offen} title="In der Lese-Ecke merken" onclick={() => (offen = !offen)}>
    <span class="stern" class:an={gemerkt}><Zeichen name="stern" /></span> {gemerkt ? "Gemerkt" : "Merken"}
  </Knopf>
  {#if offen}
    <div class="wahl foliant-farben" role="group" aria-label="Wo merken?">
      <p class="leise klein">Wo merken?</p>
      <label><input type="checkbox" checked={favorit} onchange={(e) => setzeFavorit(e.currentTarget.checked)} /> <Zeichen name="stern" /> Favoriten</label>
      {#each ordner as o (o.name)}
        <label><input type="checkbox" checked={o.artikel.includes(kennung)} onchange={(e) => setzeOrdner(o.name, e.currentTarget.checked)} /> <Zeichen name="ordner" /> <span class="name">{o.name}</span></label>
      {/each}
      <form onsubmit={legeAn}>
        <input type="text" bind:value={neu} aria-label="Neuer Ordner zum Merken" placeholder="Neuer Ordner …" />
        <Knopf art="still" type="submit" aria-label="Ordner anlegen und merken" disabled={!neu.trim()}><Zeichen name="plus" /></Knopf>
      </form>
    </div>
  {/if}
</span>

<style>
  .rahmen {
    position: relative;
    display: inline-flex;
  }
  .stern {
    display: inline-flex;
  }
  .stern.an {
    color: var(--akzent);
  }
  .stern.an :global(svg) {
    fill: currentColor;
  }
  .wahl {
    position: absolute;
    z-index: 30;
    top: calc(100% + var(--abstand-1));
    right: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    width: 16rem;
    max-height: 24rem;
    overflow-y: auto;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    color: var(--text);
    box-shadow: var(--schatten-2);
  }
  p {
    margin: 0;
  }
  label {
    display: flex;
    gap: var(--abstand-2);
    align-items: center;
    min-height: var(--ziel);
    cursor: pointer;
  }
  .name {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  form {
    display: flex;
    gap: var(--abstand-1);
  }
  form input {
    flex: 1;
    min-width: 0;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
