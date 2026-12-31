<script lang="ts">
  // Was ein Eintrag an den Zahlen ändert (0.6.1). Neue Arten von Wirkungen
  // gibt es hier nicht, nur die, mit denen die App rechnen kann.
  import Knopf from "../../design/Knopf.svelte";
  import type { Regelwirkung } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname, WAHLEN, WIRKUNGSARTEN, wirkungssatz, zielname } from "../../lib/regelwerk";
  import Formel from "./Formel.svelte";
  import Zahlfeld from "./Zahlfeld.svelte";

  let { wirkungen = $bindable() }: { wirkungen: Regelwirkung[] } = $props();
  const von = (listen: string[]) => buch.eintraege.filter((e) => listen.includes(e.liste));
  const werte = $derived(von(["grundwert", "wert"]).map((e) => ({ wert: e.id, anzeige: e.name })));
  const quellen = $derived([{ wert: "level", anzeige: "Level" }, { wert: "level_seit", anzeige: "Level seit dem Erhalt" }, ...werte]);
  const gruppen = $derived([...new Set(von(["wert", "probe"]).map((e) => e.gruppe ?? ""))].filter(Boolean));
  const ziele = $derived<{ titel: string; ziele: string[] }[]>([
    { titel: "Grundwerte", ziele: von(["grundwert"]).map((e) => e.id) },
    { titel: "Berechnete Werte", ziele: von(["wert"]).map((e) => e.id) },
    { titel: "Vorräte", ziele: [...von(["vorrat"]).map((e) => e.id), ...von(["zahl"]).filter((e) => e.id.endsWith("_je_level")).map((e) => e.id)] },
    { titel: "Proben", ziele: von(["probe"]).map((e) => e.id) },
    { titel: "Ganze Gruppen", ziele: gruppen.map((g) => `gruppe:${g}`) },
    { titel: "Punkte zum Verteilen", ziele: von(["probengruppe"]).map((e) => `punkte:${e.id}`) },
    { titel: "Höchstwerte", ziele: von(["grundwert", "wert"]).map((e) => `deckel:${e.id}`).concat("deckel:wahl:grundwert") },
    { titel: "Sonderzuwachs", ziele: von(["vorrat"]).map((e) => `bonus:${e.id}`) },
    { titel: "Freie Wahl", ziele: Object.keys(WAHLEN).map((w) => `wahl:${w}`) },
  ]);
  const bekannt = $derived(new Set(ziele.flatMap((z) => z.ziele)));
  const anzeige = (ziel: string) => (ziel.startsWith("gruppe:") ? gruppenname(ziel.slice(7), buch.finde) : zielname(ziel, buch.finde));
  const setze = (i: number, teil: Partial<Regelwirkung>) => (wirkungen[i] = { ...wirkungen[i], ...teil });
  function setzeArt(i: number, art: string) {
    const w = wirkungen[i];
    const merkmal = w.ziel?.startsWith("merkmal:");
    const { statt: _s, glieder: _g, je: _j, ...rest } = w;
    // Ein Merkmal hat einen Namen, alles andere ein Ziel. Was zur alten Art gehörte, geht mit ihr.
    wirkungen[i] = { ...(art === "statt" || art === "plus" || art === "setzt" ? { ...rest, je: art === "statt" ? w.je : w.art === "statt" ? undefined : w.je } : rest), art, ziel: art === "hat" ? (merkmal ? w.ziel : "merkmal:") : merkmal ? "" : w.ziel };
  }
</script>

<ul>
  {#each wirkungen as w, i (i)}
    <li>
      <fieldset>
        <legend>{w.ziel && w.ziel !== "merkmal:" ? wirkungssatz(w, buch.finde) : "Neue Wirkung"}</legend>
        <label><span>Was geschieht</span>
          <select value={w.art ?? "plus"} onchange={(e) => setzeArt(i, e.currentTarget.value)}>
            {#each WIRKUNGSARTEN as a (a.wert)}<option value={a.wert}>{a.anzeige}</option>{/each}
          </select>
        </label>
        {#if w.art === "hat"}
          <label><span>Merkmal</span><input type="text" value={w.ziel?.slice("merkmal:".length) ?? ""} oninput={(e) => setze(i, { ziel: `merkmal:${e.currentTarget.value}` })} /></label>
        {:else}
          <label><span>Wobei</span>
            <select value={w.ziel ?? ""} onchange={(e) => setze(i, { ziel: e.currentTarget.value })}>
              {#if !w.ziel}<option value="">Bitte wählen</option>{:else if !bekannt.has(w.ziel)}<option value={w.ziel}>{zielname(w.ziel, buch.finde)}</option>{/if}
              {#each ziele as g (g.titel)}
                <optgroup label={g.titel}>{#each g.ziele as ziel (ziel)}<option value={ziel}>{anzeige(ziel)}</option>{/each}</optgroup>
              {/each}
            </select>
          </label>
        {/if}
        {#if ["plus", "mal", "setzt", "mindestens", "fest"].includes(w.art ?? "plus")}
          <label><span>Zahl</span><Zahlfeld name="Zahl" bind:wert={() => w.wert, (wert) => setze(i, { wert: wert ?? 0 })} /></label>
        {/if}
        {#if ["plus", "setzt"].includes(w.art ?? "plus")}
          <label><span>malgenommen mit</span>
            <select value={w.je ?? ""} onchange={(e) => setze(i, { je: e.currentTarget.value })}>
              <option value="">nichts</option>
              {#each quellen as q (q.wert)}<option value={q.wert}>{q.anzeige}</option>{/each}
            </select>
          </label>
        {/if}
        {#if w.art === "statt"}
          <label><span>Statt</span>
            <select value={w.statt ?? ""} onchange={(e) => setze(i, { statt: e.currentTarget.value })}>
              <option value="">Bitte wählen</option>
              {#each werte as q (q.wert)}<option value={q.wert}>{q.anzeige}</option>{/each}
            </select>
          </label>
          <label><span>zählt</span>
            <select value={w.je ?? ""} onchange={(e) => setze(i, { je: e.currentTarget.value })}>
              <option value="">Bitte wählen</option>
              {#each werte as q (q.wert)}<option value={q.wert}>{q.anzeige}</option>{/each}
            </select>
          </label>
        {/if}
        <label><span>Ab Level</span><input type="number" min="0" max="99" value={w.ab_level ?? 0} oninput={(e) => setze(i, { ab_level: Math.max(0, Math.trunc(Number(e.currentTarget.value) || 0)) })} /></label>
        <label><span>Als Nebenklasse ab Level</span><input type="number" min="0" max="99" placeholder="gar nicht" value={w.ab_level_neben ?? ""} oninput={(e) => setze(i, { ab_level_neben: e.currentTarget.value === "" ? undefined : Math.max(0, Math.trunc(Number(e.currentTarget.value))) })} /></label>
        <Knopf art="still" aria-label={`Wirkung ${i + 1} entfernen`} onclick={() => (wirkungen = wirkungen.filter((_, j) => j !== i))}>Entfernen</Knopf>
        {#if w.art === "formel"}
          <div class="voll"><Formel bind:glieder={() => w.glieder ?? [], (glieder) => setze(i, { glieder })} {quellen} /></div>
        {/if}
      </fieldset>
    </li>
  {/each}
</ul>
<Knopf onclick={() => (wirkungen = [...wirkungen, { art: "plus", ziel: "", wert: 1 }])}>Wirkung hinzufügen</Knopf>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin: 0 0 var(--abstand-2);
    padding: 0;
    list-style: none;
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-2) var(--abstand-3);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  input[type="number"] {
    width: 7rem;
  }
  .voll {
    flex-basis: 100%;
  }
</style>
