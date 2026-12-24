<script lang="ts">
  // Mehrere gewählte Artikel auf einmal in einen Ordner der Lese-Ecke legen
  // (0.5.7), für alle, auch für Spieler. Ein Schritt, ein Strg+Z.
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { ladeLeseecke, leseecken, merkeAenderung } from "../lib/leseecke.svelte";
  import { alsBaum, FAVORITEN, findeOrdner, legeMehrere, mitNeuemOrdner } from "../lib/leseordner";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, artikel, onfertig }: { bereich: string; artikel: string[]; onfertig: () => void } = $props();
  const z = holeZustand();
  /** Kein Ordner heißt so: „:“ steht vor festen Teilen. */
  const NEU = ":neu";

  $effect(() => {
    if (!leseecken[bereich]) ladeLeseecke(bereich).catch(() => {});
  });
  const alle = $derived(leseecken[bereich]?.ordner ?? []);
  let wahl = $state(FAVORITEN);
  let name = $state("");
  // Den gewählten Ordner kann es inzwischen nicht mehr geben.
  const ziel = $derived(wahl === NEU || wahl === FAVORITEN || alle.some((o) => o.name === wahl) ? wahl : FAVORITEN);

  async function lege(e: SubmitEvent) {
    e.preventDefault();
    const kennungen = [...artikel];
    if (!kennungen.length || (ziel === NEU && !name.trim())) return;
    const wohin = ziel === NEU ? (findeOrdner(alle, name)?.name ?? name.trim()) : ziel;
    const wo = wohin === FAVORITEN ? "zu den Favoriten" : `in den Ordner „${wohin}“`;
    const wieviel = kennungen.length === 1 ? "Ein Artikel" : `${kennungen.length} Artikel`;
    const gut = await merkeAenderung(
      z,
      bereich,
      `${wieviel} ${wo} gelegt`,
      (ecke) => legeMehrere(wohin === FAVORITEN || findeOrdner(ecke.ordner ?? [], wohin) ? ecke : mitNeuemOrdner(ecke, wohin), kennungen, wohin),
      `${wieviel} ${wo} gelegt. Strg+Z nimmt es zurück.`,
    );
    if (!gut) return;
    if (ziel === NEU) {
      wahl = wohin;
      name = "";
    }
    onfertig();
  }
</script>

<form onsubmit={lege} aria-label="In die Lese-Ecke legen">
  <label>
    <span>Lese-Ecke</span>
    <select value={ziel} onchange={(e) => (wahl = e.currentTarget.value)} aria-label="Ordner der Lese-Ecke">
      <option value={FAVORITEN}>Favoriten</option>
      {#each alsBaum(alle) as { ordner: o, tiefe } (o.name)}<option value={o.name}>{"\u2003".repeat(Math.min(tiefe, 5))}{o.name}</option>{/each}
      <option value={NEU}>Neuer Ordner …</option>
    </select>
  </label>
  {#if ziel === NEU}<input type="text" bind:value={name} aria-label="Name des neuen Ordners" placeholder="Name des Ordners" />{/if}
  <Knopf type="submit" disabled={artikel.length === 0 || (ziel === NEU && !name.trim())}><Zeichen name="ordner" /> Hineinlegen</Knopf>
</form>

<style>
  form,
  label {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  select,
  input {
    min-height: var(--ziel);
    max-width: 14rem;
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
  }
</style>
