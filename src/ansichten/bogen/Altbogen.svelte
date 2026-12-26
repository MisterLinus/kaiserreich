<script lang="ts">
  // Was aus einer alten Excel-Datei ankäme, bevor etwas angelegt wird (0.6.4):
  // zuerst, was unklar ist, dann das Erkannte, zuletzt der Rest des Blatts.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import type { Altvorschau, Altzeile } from "../../lib/kern";
  import Fenster from "./Fenster.svelte";

  type Props = { vorschau: Altvorschau; arbeitet?: boolean; fehler?: string | null; onanlegen: () => void; onschliessen: () => void };
  let { vorschau: v, arbeitet = false, fehler = null, onanlegen, onschliessen }: Props = $props();
  const gruppen = (zeilen: Altzeile[]) => [...new Set(zeilen.map((x) => x.gruppe))].map((g) => ({ titel: g, zeilen: zeilen.filter((x) => x.gruppe === g) }));
  const erkannt = $derived(gruppen(v.erkannt));
  const liste = $derived(v.bogen.pruefliste ?? []);
  const fehlend = $derived(v.unklar.filter((x) => !x.feld || x.wert === "ist leer").map((x) => ({ ...x, name: `${x.gruppe}: ${x.name}` })));
</script>

{#snippet tabelle(zeilen: Altzeile[])}
  <table>
    <thead><tr><th>Was</th><th>Steht da</th><th>Feld</th></tr></thead>
    <tbody>{#each zeilen as x, i (i)}<tr><td>{x.name}</td><td>{x.wert}</td><td class="leise">{x.feld}</td></tr>{/each}</tbody>
  </table>
{/snippet}

<Fenster breit titel={`Alter Bogen: ${v.bogen.name || "ohne Namen"}`} {onschliessen}>
  <p>Gelesen aus „{v.datei}“, Blatt „{v.blatt}“. Noch ist nichts angelegt, und deine Datei bleibt, wie sie ist.</p>
  <p>Die Zahlen gelten so, wie sie im alten Bogen stehen. Die App rechnet sie nicht um. Jede lässt sich später am Bogen anklicken und ändern.</p>
  {#if liste.length}
    <section aria-label="Nicht eindeutig">
      <h3>Noch zu klären ({liste.length})</h3>
      <p class="leise">Das ist nur vermutet oder nicht verstanden. Es kommt mit und steht danach auf der Abarbeitungsliste, wo du es änderst und abhakst.</p>
      <table>
        <thead><tr><th>Was</th><th>Warum</th><th>Feld</th></tr></thead>
        <tbody>{#each liste as p (p.id)}<tr><td>{p.gruppe}: {p.name}</td><td>{p.frage}</td><td class="leise">{p.feld}</td></tr>{/each}</tbody>
      </table>
    </section>
  {:else}<Hinweis art="erfolg" ruhig>Alles ist eindeutig erkannt.</Hinweis>{/if}
  {#if fehlend.length}
    <section aria-label="Steht nicht da">
      <h3>Steht nicht im alten Bogen ({fehlend.length})</h3>
      {@render tabelle(fehlend)}
    </section>
  {/if}
  <section aria-label="Erkannt">
    <h3>Erkannt ({v.erkannt.length})</h3>
    {#each erkannt as g (g.titel)}
      <details><summary>{g.titel} ({g.zeilen.length})</summary>{@render tabelle(g.zeilen)}</details>
    {/each}
  </section>
  {#if v.bogen.seiten?.length}
    <section aria-label="Notizen">
      <h3>Als Notizen im Ordner „Aus dem alten Bogen“</h3>
      <p class="leise">Unter „Nicht zugeordnet“ steht alles, wofür es keinen eigenen Platz gibt.</p>
      {#each v.bogen.seiten as x (x.id)}<details><summary>{x.titel}</summary><p class="notiz">{x.text}</p></details>{/each}
    </section>
  {/if}
  {#if v.andere_blaetter.length}<p class="leise">Diese Blätter enthalten nur abgeschriebene Regeln und kommen nicht mit: {v.andere_blaetter.join(", ")}</p>{/if}
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={arbeitet} onclick={onanlegen}>Charakter anlegen</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  h3,
  p {
    margin: var(--abstand-2) 0 var(--abstand-1);
  }
  summary {
    cursor: pointer;
    min-height: var(--ziel);
    align-content: center;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-klein);
  }
  th,
  td {
    padding: 2px var(--abstand-2) 2px 0;
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
    overflow-wrap: anywhere;
  }
  .notiz {
    white-space: pre-line;
  }
</style>
