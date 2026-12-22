<script lang="ts">
  // Vorschläge für Verweise im Text der Folien (0.4.3). Welche Artikelnamen
  // zählen, sagt der Kern, mit denselben Regeln, Ausnahmen und
  // Umschreibungen wie im Wiki. Gesetzt wird nur, was angehakt ist.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import type { DeckcraftApi } from "../lib/deckcraft";
  import { fehlertext } from "../lib/kern";
  import { sucheVorschlaege, setzeVorschlaege, type Folienvorschlag } from "../lib/folienvorschlaege";

  type Props = {
    bereich: string;
    /** Der Editor mit der offenen Präsentation. */
    editor: () => DeckcraftApi | null;
    ongesetzt: (text: string) => void;
    /** Der Editor steht wieder auf der Folie von vorher. */
    ongelesen: () => void;
    onspringe: (folie: number) => void;
    onschliessen: () => void;
  };
  let { bereich, editor, ongesetzt, ongelesen, onspringe, onschliessen }: Props = $props();

  let liste = $state<Folienvorschlag[] | null>(null);
  let fortschritt = $state<{ fertig: number; gesamt: number } | null>(null);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let beendet = false;
  $effect(() => () => void (beendet = true));

  const gewaehlt = $derived((liste ?? []).filter((v) => v.an));
  const folien = $derived([...new Set((liste ?? []).map((v) => v.folie))].map((folie) => ({ folie, eintraege: (liste ?? []).filter((v) => v.folie === folie) })));

  async function suche() {
    const d = editor();
    if (!d || laeuft) return;
    laeuft = true;
    fehler = null;
    try {
      const neu = await sucheVorschlaege(d, bereich, (fertig, gesamt) => ((fortschritt = { fertig, gesamt }), !beendet));
      liste = neu;
    } catch (f) {
      fehler = `Die Folien ließen sich nicht durchsuchen: ${fehlertext(f)}`;
    } finally {
      laeuft = false;
      fortschritt = null;
      if (!beendet) ongelesen();
    }
  }
  void suche();

  async function setze() {
    const d = editor();
    if (!d || laeuft || gewaehlt.length === 0) return;
    laeuft = true;
    fehler = null;
    try {
      const { gesetzt, uebersprungen } = await setzeVorschlaege(d, $state.snapshot(gewaehlt) as Folienvorschlag[]);
      const rest = uebersprungen ? ` ${uebersprungen === 1 ? "Eine Stelle hat" : `${uebersprungen} Stellen haben`} sich inzwischen geändert und ${uebersprungen === 1 ? "blieb" : "blieben"} ohne Verweis.` : "";
      ongesetzt(`${gesetzt === 1 ? "Ein Verweis ist" : `${gesetzt} Verweise sind`} gesetzt.${rest} Speichern nicht vergessen.`);
    } catch (f) {
      fehler = `Nicht alle Verweise ließen sich setzen: ${fehlertext(f)}`;
    } finally {
      laeuft = false;
    }
    if (!beendet) await suche();
  }

  const hakeAlle = (an: boolean) => liste?.forEach((v) => (v.an = an));
</script>

<aside class="vorschlaege" aria-label="Vorschläge für Verweise">
  <div class="kopf">
    <h2>Verweise vorschlagen</h2>
    <Knopf art="still" aria-label="Vorschläge schließen" onclick={onschliessen}>×</Knopf>
  </div>
  {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>{/if}
  {#if laeuft}
    <p class="leise klein" aria-live="polite">{fortschritt ? `Folie ${fortschritt.fertig} von ${fortschritt.gesamt} wird gelesen …` : "Einen Moment …"}</p>
  {:else if liste?.length === 0}
    <p class="leise klein">Auf den Folien steht kein Artikelname, der noch einen Verweis braucht.</p>
  {:else if liste}
    <p class="leise klein">Angehakte Stellen bekommen einen Verweis, sonst ändert sich nichts. Zurück geht es im Editor mit Strg+Z.</p>
    <div class="reihe">
      <Knopf art="haupt" onclick={setze} disabled={gewaehlt.length === 0}>{gewaehlt.length || ""} {gewaehlt.length === 1 ? "Verweis" : "Verweise"} setzen</Knopf>
      <Knopf art="still" onclick={() => hakeAlle(gewaehlt.length < liste!.length)}>{gewaehlt.length < liste.length ? "Alle anhaken" : "Keinen anhaken"}</Knopf>
    </div>
    <div class="folien">
      {#each folien as f (f.folie)}
        <section aria-label="Folie {f.folie + 1}">
          <button type="button" class="folie" onclick={() => onspringe(f.folie)} title="Folie zeigen">Folie {f.folie + 1}</button>
          <ul>
            {#each f.eintraege as v (`${v.stelle.form}:${v.stelle.zelle ?? ""}:${v.stelle.von}`)}
              <li>
                <label><input type="checkbox" bind:checked={v.an} /> <span>„{v.stelle.text}“</span></label>
                {#if v.ziele.length > 1}
                  <select bind:value={v.ziel} aria-label="Artikel für „{v.stelle.text}“">
                    {#each v.ziele as a (a.kennung)}<option value={a.kennung}>{a.titel}{a.unter ? ` (${a.unter})` : ""}</option>{/each}
                  </select>
                {:else if v.ziele[0].titel !== v.stelle.text}
                  <span class="leise klein">→ {v.ziele[0].titel}</span>
                {/if}
                {#if v.ziele.find((a) => a.kennung === v.ziel)?.nur_spielleitung}<span class="geheim klein">nur für die Spielleitung</span>{/if}
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  {/if}
</aside>

<style>
  .vorschlaege {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    width: min(20rem, 40%);
    min-height: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .kopf,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .kopf {
    justify-content: space-between;
    flex-wrap: nowrap;
  }
  h2 {
    margin: 0;
    font-size: 1.1rem;
  }
  p {
    margin: 0;
  }
  .folien {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .folie {
    padding: var(--abstand-1) 0;
    border: 0;
    background: none;
    color: var(--akzent);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  ul {
    list-style: none;
    margin: 0 0 var(--abstand-2);
    padding: 0;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 0 var(--abstand-2);
    padding: var(--abstand-1) 0;
  }
  select {
    max-width: 100%;
    min-height: 2rem;
    font: inherit;
    font-size: var(--text-klein);
  }
  .geheim {
    color: var(--akzent);
  }
</style>
