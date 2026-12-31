<script lang="ts">
  // „Alle verfügbaren ansehen“ (0.6.22): Skills oder Kampfkünste mit ihren
  // Effekten nebeneinander, auch beim Aufstieg.
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import type { Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, gruppenname, passt, wirkungssatz } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";
  type Karte = { e: Regeleintrag; /** Warum er gerade nicht geht. */ grund: string | null };
  let { titel, karten, gewaehlt, onnimm, onschliessen }: { titel: string; karten: Karte[]; gewaehlt: string; onnimm: (id: string) => void; onschliessen: () => void } = $props();
  let suche = $state("");
  const treffer = $derived(karten.filter((k) => !suche.trim() || passt(k.e, suche.trim())).sort((a, b) => a.e.name.localeCompare(b.e.name, "de")));
  const dazu = (e: Regeleintrag) => [e.gruppe && gruppenname(e.gruppe, buch.finde), e.aktionsarten?.map(aktionsart).join(", ")].filter(Boolean).join(" · ");
  const effekt = (e: Regeleintrag) => e.text || e.wirkungen?.map((w) => wirkungssatz(w, buch.finde)).join(", ") || "Dazu steht in den Regeln kein Text.";
</script>

<Fenster ganz {titel} {onschliessen}>
  <div class="suche" data-zuerst><Textfeld beschriftung="Suchen" type="search" bind:wert={suche} placeholder="Name oder Wort im Effekt" /></div>
  <p class="leise" role="status">{treffer.length === 1 ? "1 Eintrag" : `${treffer.length} Einträge`}</p>
  <ul>
    {#each treffer as { e, grund } (e.id)}
      <li class:da={e.id === gewaehlt}>
        <strong>{e.name}</strong>
        {#if dazu(e)}<span class="leise">{dazu(e)}</span>{/if}
        <p>{effekt(e)}</p>
        {#if grund}<span class="leise">{grund}</span>{:else}<div><Knopf art={e.id === gewaehlt ? "haupt" : "neben"} aria-label={e.id === gewaehlt ? `${e.name} ist gewählt` : `${e.name} wählen`} onclick={() => onnimm(e.id)}>{e.id === gewaehlt ? "Gewählt" : "Wählen"}</Knopf></div>{/if}
      </li>
    {:else}
      <li class="leise">Dazu gibt es nichts.</li>
    {/each}
  </ul>
  {#snippet fuss()}<Knopf onclick={onschliessen}>Zurück</Knopf>{/snippet}
</Fenster>

<style>
  .suche {
    max-width: 24rem;
  }
  p,
  ul {
    margin: 0;
  }
  ul {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(17rem, 100%), 1fr));
    gap: var(--abstand-3);
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
  }
  li p {
    flex: 1;
    overflow-wrap: anywhere;
    white-space: pre-line;
  }
  .da {
    border-color: var(--akzent-text);
    box-shadow: inset 0 0 0 1px var(--akzent-text);
  }
</style>
