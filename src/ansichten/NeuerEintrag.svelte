<script lang="ts">
  // „Neuen Eintrag anlegen“ in der Seitenleiste: Titel, Kategorie und
  // Unter-Kategorie, dann öffnet sich der neue Artikel im Editor.
  // Rückgängig legt ihn in den Papierkorb. Auf einer Kategorieseite steht
  // derselbe Weg als Knopf, mit Kategorie und Unter-Kategorie schon gewählt (0.6.16).
  import { untrack } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, holeAusPapierkorb, legeArtikelAn, loescheArtikel, type Kategorieinfo } from "../lib/kern";
  import { bearbeitungsseite, leseWikiseite, ladeUebersicht, stosseLesenAn } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kategorien, hier: fest }: { bereich: string; kategorien: Kategorieinfo[]; hier?: { kategorie: string; unter?: string | null; name: string } } = $props();
  const z = holeZustand();
  const id = `neu-${Math.random().toString(36).slice(2, 8)}`;

  let offen = $state(false);
  let titel = $state("");
  let typ = $state("");
  let unter = $state("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let feld = $state<HTMLInputElement | null>(null);

  function oeffne() {
    // Steht vorn eine Kategorie, wird der neue Artikel dort angelegt.
    const seite = leseWikiseite(z.flaeche.aktiveSeite);
    const hier = fest ?? (seite?.art === "kategorie" ? seite : null);
    typ = hier?.kategorie ?? kategorien[0]?.kennung ?? "";
    unter = hier?.unter ?? "";
    titel = "";
    fehler = null;
    offen = true;
    queueMicrotask(() => feld?.focus());
  }

  // Über das Tastenkürzel (0.5.7).
  $effect(() => {
    if (fest || !z.neuWunsch) return;
    z.neuWunsch = false;
    if (!untrack(() => offen)) oeffne();
  });

  const kategorie = $derived(kategorien.find((k) => k.kennung === typ));

  async function lege(e: SubmitEvent) {
    e.preventDefault();
    // Ein Doppelklick darf nicht zwei Artikel anlegen.
    if (!titel.trim() || !typ || laeuft) return;
    laeuft = true;
    try {
      const name = titel.trim();
      const kennung = await legeArtikelAn(bereich, name, typ, unter.trim() || null);
      let eintrag = "";
      z.verlauf.merke({
        name: `Artikel „${name}“ angelegt`,
        zurueck: async () => {
          eintrag = await loescheArtikel(bereich, kennung);
          stosseLesenAn(bereich);
          await ladeUebersicht(bereich);
        },
        wieder: async () => {
          await holeAusPapierkorb(eintrag);
          stosseLesenAn(bereich);
          await ladeUebersicht(bereich);
        },
      });
      offen = false;
      stosseLesenAn(bereich);
      await ladeUebersicht(bereich).catch(() => {});
      z.flaeche.zeige(bearbeitungsseite(bereich, kennung));
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
  }
</script>

{#if !offen}
  {#if fest}<Knopf art="neben" onclick={oeffne}><Zeichen name="plus" /> Neuer Artikel in „{fest.name}“</Knopf>{:else}<button type="button" class="anlegen" onclick={oeffne}><Zeichen name="plus" /> Neuen Eintrag anlegen</button>{/if}
{:else}
  <!-- Esc schließt das Formular, egal in welchem Feld man steht. -->
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form class="formular" aria-label="Neuen Eintrag anlegen" onsubmit={lege} onkeydown={(e) => e.key === "Escape" && (offen = false)}>
    <label>
      <span>Titel</span>
      <input bind:this={feld} bind:value={titel} required />
    </label>
    <label>
      <span>Kategorie</span>
      <select bind:value={typ}>
        {#each kategorien as k (k.kennung)}
          <option value={k.kennung}>{k.name}</option>
        {/each}
      </select>
    </label>
    <label>
      <span>Unter-Kategorie</span>
      <input bind:value={unter} list={`${id}-unter`} placeholder="keine" />
      <datalist id={`${id}-unter`}>
        {#each kategorie?.unter ?? [] as u (u.name)}
          {#if u.name}<option value={u.name}></option>{/if}
        {/each}
      </datalist>
    </label>
    {#if fehler}<p class="fehler" role="alert">{fehler}</p>{/if}
    <div class="knoepfe">
      <Knopf art="haupt" type="submit" disabled={!titel.trim() || !typ || laeuft}>Anlegen</Knopf>
      <Knopf art="still" onclick={() => (offen = false)}>Abbrechen</Knopf>
    </div>
  </form>
{/if}

<style>
  .anlegen {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .anlegen:hover {
    background: var(--flaeche-2);
  }
  .formular {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input,
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .fehler {
    margin: 0;
    color: var(--warnung);
    font-size: var(--text-klein);
  }
</style>
