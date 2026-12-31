<script lang="ts">
  // „Kachel hinzufügen“ (0.6.7): eine neue, eine Sicht auf das Inventar oder
  // eine Notiz aus den Ordnern.
  import Knopf from "../../../design/Knopf.svelte";
  import { EIGENE, neueKachel, plaetze, seitenbaustein, setzePlatz, SICHTEN, zeigeKachel } from "../../../lib/bogenbausteine";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import { ARTNAME, KACHELSEITEN } from "../../../lib/mappen";
  import { kampagnen } from "../../../lib/kampagnen.svelte";
  import { ARTEN, werkzeugeVon } from "../../../lib/werkzeugkacheln";
  import { formangebote, nimmForm } from "../../../lib/formen";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import Fenster from "../Fenster.svelte";
  import Kacheldatei from "./Kacheldatei.svelte";
  /** Beim Anpassen steht die neue Kachel danach dort, wo man sie gesehen hat. */
  let { blatt, richtet = false, onschliessen }: { blatt: Bogenblatt; richtet?: boolean; onschliessen: () => void } = $props();
  const b = $derived(blatt.bogen!);
  const werkzeuge = $derived(werkzeugeVon(b, kampagnen.stand));
  const da = $derived(new Set(plaetze(b).filter((p) => !p.aus).map((p) => p.id)));
  const seiten = $derived((b.seiten ?? []).filter((s) => !KACHELSEITEN.includes(s.art ?? "") && (s.titel || s.text)));
  const formen = $derived(formangebote(b, buch.eintraege, blatt.rechnung?.level ?? 0));
  const nimm = async (wie: Parameters<Bogenblatt["aendere"]>[0], titel: string) => (await blatt.aendere((x) => (richtet ? setzePlatz(wie(x), "", {}) : wie(x)), `Kachel „${titel}“ hinzugefügt`)) && onschliessen();
</script>

<Fenster breit titel="Kachel hinzufügen" {onschliessen}>
  {#if formen.length}
    <h3>Aus den Regeln</h3>
    <div class="wahl">
      {#each formen as f (`${f.eintrag.id}/${f.form.titel}`)}<button type="button" disabled={f.da} onclick={() => nimm((x) => nimmForm(x, f), f.titel)}><strong>{f.titel}</strong><span class="leise">{f.da ? "steht schon am Bogen" : `fertige Form mit ${f.form.faehigkeiten?.length ?? 0} Fähigkeiten`}</span></button>{/each}
    </div>
  {/if}
  <h3>Neu anlegen</h3>
  <div class="wahl" data-zuerst>
    {#each EIGENE as k (k.art)}<button type="button" onclick={() => nimm((x) => neueKachel(x, k.art, k.titel), k.titel)}><strong>{k.titel}</strong><span class="leise">{k.satz}</span></button>{/each}
  </div>
  <h3>Als Datei</h3>
  <Kacheldatei {blatt} onfertig={onschliessen} />
  <h3>Vom Bogen</h3>
  <div class="wahl">
    {#each SICHTEN as k (k.id)}<button type="button" disabled={da.has(k.id)} onclick={() => nimm((x) => zeigeKachel(x, k.id), k.titel)}><strong>{k.titel}</strong><span class="leise">{da.has(k.id) ? "steht schon am Bogen" : k.satz}</span></button>{/each}
  </div>
  {#if werkzeuge.length}
    <h3>Werkzeuge deiner Kampagne</h3>
    <div class="wahl">
      {#each werkzeuge as k (k.id)}{@const name = k.werkzeug.name || ARTEN[k.werkzeug.art ?? ""]}<button type="button" disabled={da.has(k.id)} onclick={() => nimm((x) => zeigeKachel(x, k.id), name)}><strong>{name}</strong><span class="leise">{da.has(k.id) ? "steht schon am Bogen" : ARTEN[k.werkzeug.art ?? ""]}</span></button>{/each}
    </div>
  {/if}
  <h3>Aus „Ordner und Notizen“ anpinnen</h3>
  {#if seiten.length}
    <div class="wahl">
      {#each seiten as s (s.id)}{@const id = seitenbaustein(s.id)}<button type="button" disabled={da.has(id)} onclick={() => nimm((x) => zeigeKachel(x, id), s.titel || "Ohne Titel")}><strong>{s.titel || "Ohne Titel"}</strong><span class="leise">{da.has(id) ? "steht schon am Bogen" : (ARTNAME[s.art ?? ""] ?? "Text")}</span></button>{/each}
    </div>
  {:else}<p class="leise">Dort liegt noch nichts.</p>{/if}
  {#snippet fuss()}<Knopf onclick={onschliessen}>Schließen</Knopf>{/snippet}
</Fenster>

<style>
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 1em;
  }
  .wahl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
    gap: var(--abstand-2);
  }
  button {
    display: grid;
    align-content: start;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  button:disabled {
    opacity: 0.6;
    cursor: default;
  }
</style>
