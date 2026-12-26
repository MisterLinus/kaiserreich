<script lang="ts">
  // Alle Proben in ihren Gruppen, mit Suche (0.6.2).
  import Textfeld from "../../design/Textfeld.svelte";
  import { probenzeile, prozent, vorteilswort } from "../../lib/bogen";
  import type { Rechnung } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname } from "../../lib/regelwerk";

  type Probe = Rechnung["proben"][number];
  let { rechnung, dicht = false, onwahl }: { rechnung: Rechnung; /** Nur Name, Punkte und Aussicht (0.6.3). */ dicht?: boolean; onwahl: (p: Probe) => void } = $props();
  let suche = $state("");
  const klein = (t: string) => t.toLocaleLowerCase("de");
  const gruppen = $derived.by(() => {
    const aus = new Map<string, Probe[]>();
    for (const p of rechnung.proben) if (klein(p.name).includes(klein(suche.trim()))) aus.set(p.gruppe, [...(aus.get(p.gruppe) ?? []), p]);
    return [...aus];
  });
</script>

{#if !dicht}<div class="suche"><Textfeld beschriftung="Probe suchen" type="search" bind:wert={suche} /></div>{/if}
<div class="gruppen" class:dicht>
  {#each gruppen as [gruppe, proben] (gruppe)}
    <section>
      <h3>{gruppenname(gruppe, buch.finde)}</h3>
      <ul>
        {#each proben as p (p.id)}
          <li>
            <button type="button" onclick={() => onwahl(p)} title={dicht ? probenzeile(p.werte, buch.eintraege) : undefined} aria-label={`${p.name}: ${p.punkte} Punkte, gelingt zu ${prozent(p.chance)}. Herkunft zeigen`}>
              <span class="name">{p.name}{#if p.vorteil} <span class="vorteil" class:nach={p.vorteil < 0} title={vorteilswort(p.vorteil)}>{(p.vorteil > 0 ? "▲" : "▼").repeat(Math.abs(p.vorteil))}<span class="unsichtbar"> {vorteilswort(p.vorteil)}</span></span>{/if}</span>
              {#if !dicht}<span class="werte">{probenzeile(p.werte, buch.eintraege)}</span>{/if}
              <strong>{p.punkte}</strong>
              <span class="chance">{prozent(p.chance)}</span>
            </button>
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    <p class="leise">Keine Probe heißt so.</p>
  {/each}
</div>
{#if !dicht}<p class="leise klein">Gewürfelt wird auf die drei Werte. Die dicke Zahl sind die Punkte, die dabei Fehlendes ausgleichen. Rechts steht, wie oft die Probe gelingt. ▲ heißt Vorteil, ▼ Nachteil.</p>{/if}

<style>
  .suche {
    max-width: 20rem;
  }
  .gruppen {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 20em), 1fr));
    gap: var(--abstand-2) var(--abstand-4);
    align-items: start;
  }
  /* Eng: zwei Spalten, durch die alle Gruppen fließen. */
  .dicht {
    display: block;
    columns: 2 12em;
    column-gap: var(--abstand-4);
  }
  .dicht li {
    break-inside: avoid;
  }
  .dicht button {
    grid-template-columns: minmax(0, 1fr) 1.4em 3.2em;
    gap: 2px;
    min-height: 0;
    padding-block: 1px;
    line-height: 1.15;
    white-space: nowrap;
  }
  .dicht button strong {
    grid-column: 2;
  }
  .dicht button .chance {
    grid-column: 3;
  }
  .dicht h3 {
    break-after: avoid;
  }
  h3 {
    margin: 0;
    font-size: 1.05em;
    color: var(--akzent-text);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    border-bottom: var(--rahmen) solid var(--rand);
  }
  button {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto 1.7em 3.7em;
    align-items: baseline;
    gap: 0 var(--abstand-2);
    width: 100%;
    min-height: calc(var(--ziel) - 3px);
    padding: 1px var(--abstand-1);
    line-height: 1.2;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
  .werte {
    grid-column: 2;
    font-size: var(--text-klein);
    color: var(--text-leise);
    white-space: nowrap;
  }
  .vorteil {
    color: var(--erfolg);
  }
  .nach {
    color: var(--gefahr);
  }
  strong {
    grid-column: 3;
    font-size: 1.15em;
    text-align: right;
  }
  .chance {
    grid-column: 4;
    text-align: right;
  }
  strong,
  .chance {
    font-variant-numeric: tabular-nums;
  }
  .klein {
    margin: 0;
    font-size: var(--text-klein);
  }
</style>
