<script lang="ts">
  // Bis zu vier Charaktere nebeneinander (0.6.16). Jeder rechnet nach den
  // Regeln seiner eigenen Kampagne, genau wie auf seinem Bogen.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Karte from "../../design/Karte.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import { bogenliste as alle } from "../../lib/bogenliste.svelte";
  import { fehlertext, vergleicheBoegen, type Vergleichsbogen, type Vergleichswert } from "../../lib/kern";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { gruppenname } from "../../lib/regelwerk";
  import { bogenseite } from "../../lib/seiten";
  import { HOECHSTENS, unterscheidetSich, vergleichszeilen } from "../../lib/vergleich";
  import { holeZustand } from "../../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => buch.oeffne());
  $effect(() => kampagnen.oeffne());
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));

  let ids = $state.raw<string[]>([]);
  let nurUnterschiede = $state(false);
  let boegen = $state.raw<Vergleichsbogen[]>([]);
  let fehler = $state<string | null>(null);
  let runde = 0;

  const karten = $derived((alle.karten ?? []).filter((k) => !k.problem));
  const da = $derived(ids.filter((id) => karten.some((k) => k.id === id)));
  // Ändert sich ein Bogen oder eine Regel, rechnet der Vergleich neu.
  $effect(() => {
    void [alle.karten, buch.stand, kampagnen.stand];
    const [meine, wer] = [++runde, da];
    if (!wer.length) return void ((boegen = []), (fehler = null));
    vergleicheBoegen(wer).then(
      (b) => meine === runde && ((boegen = b), (fehler = null)),
      (e) => meine === runde && ((boegen = []), (fehler = fehlertext(e))),
    );
  });

  const name = (id: string) => karten.find((k) => k.id === id)?.name || "Ohne Namen";
  const stand = (zustand?: string) => (zustand === "gefallen" ? ", gefallen" : zustand === "ruhestand" ? ", im Ruhestand" : "");
  const zurWahl = $derived([
    { wert: "", anzeige: "–" },
    ...karten
      .filter((k) => !da.includes(k.id))
      .map((k) => ({ wert: k.id, anzeige: `${k.name || "Ohne Namen"}${wem(k.besitzer)}${stand(k.zustand)}` }))
      .sort((a, b) => a.anzeige.localeCompare(b.anzeige, "de")),
  ]);
  function wem(besitzer: string) {
    const n = alle.konten.find((k) => k.id === besitzer)?.name;
    return n ? ` (${n})` : "";
  }
  const level = $derived(new Set(boegen.map((b) => b.level)));
  const teile = $derived(vergleichszeilen(boegen));
  const TITEL: Record<string, string> = { punkte: "Punkte: verteilt von vorhanden", wahl: "Freie Wahl", merkmal: "Merkmale" };
  const titel = (art: string, gruppe: string) => TITEL[art] ?? (art === "probe" ? `Proben: ${gruppenname(gruppe, buch.finde)}` : gruppe ? gruppenname(gruppe, buch.finde) : "Werte");
  const EIGEN = { hand: "von Hand geändert", formel: "eigene Formel", alt: "aus dem alten Bogen", folge: "durch einen anderen Wert von Hand beeinflusst" } as const;
  const vermerk = (w: Vergleichswert) => (w.eigen ? `${EIGEN[w.eigen]}${w.ohne ? `, sonst ${w.ohne}` : ""}` : "");
</script>

<p class="leise">Stellt bis zu {HOECHSTENS} Charaktere nebeneinander. Jeder rechnet nach den Regeln seiner Kampagne, so wie auf seinem Bogen. Geändert wird nichts.</p>
{#if fehler || alle.fehler}<Hinweis art="fehler">{fehler ?? alle.fehler}</Hinweis>{/if}
<Karte titel="Auswahl">
  {#if da.length}
    <div class="marken">
      {#each da as id (id)}
        <button type="button" aria-label={`${name(id)} aus dem Vergleich nehmen`} onclick={() => (ids = ids.filter((x) => x !== id))}>{name(id)} ×</button>
      {/each}
    </div>
  {/if}
  {#if da.length < HOECHSTENS}
    <Auswahl beschriftung="Charakter hinzufügen" nebenbei bind:wert={() => "", (id) => id && (ids = [...da, id])} moeglichkeiten={zurWahl} />
  {/if}
  <Schalter beschriftung="Nur Unterschiede zeigen" bind:an={nurUnterschiede} />
</Karte>

{#if boegen.length}
  {#if level.size > 1}
    <Hinweis art="warnung" ruhig>Die Level sind verschieden: {boegen.map((b) => `${b.name || "Ohne Namen"} ${b.level}`).join(", ")}. Ein Teil der Unterschiede kommt allein daher.</Hinweis>
  {/if}
  <div class="rahmen">
    <table>
      <thead>
        <tr>
          <th scope="col">Wert</th>
          {#each boegen as b (b.id)}
            <th scope="col">
              <button type="button" class="verweis" onclick={() => z.flaeche.zeige(bogenseite(b.id))}>{b.name || "Ohne Namen"}</button>
              <span class="leise">Level {b.level}, {b.kampagne || "ohne Kampagne"}</span>
            </th>
          {/each}
        </tr>
      </thead>
      {#each teile as t (`${t.art}/${t.gruppe}`)}
        {@const zeilen = nurUnterschiede ? t.zeilen.filter((x) => unterscheidetSich(x.werte)) : t.zeilen}
        {#if zeilen.length}
          <tbody>
            <tr><th scope="rowgroup" colspan={boegen.length + 1} class="gruppe">{titel(t.art, t.gruppe)}</th></tr>
            {#each zeilen as x (x.id)}
              {@const anders = unterscheidetSich(x.werte)}
              <tr class:anders>
                <th scope="row">{x.name}{#if anders}<span class="nurvorlesen"> (verschieden)</span>{/if}</th>
                {#each x.werte as w, i (i)}
                  <td>
                    {#if w}{w.text}{#if w.eigen}<span class="leise eigen">{vermerk(w)}</span>{/if}{:else}–{/if}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        {/if}
      {/each}
    </table>
  </div>
  {#if nurUnterschiede && boegen.length < 2}<p class="leise">Für Unterschiede braucht es mindestens zwei Charaktere.</p>{/if}
{:else if !da.length}
  <Hinweis ruhig>Wähle oben die Charaktere, die du vergleichen willst.</Hinweis>
{/if}

<style>
  p {
    margin: 0;
  }
  .marken {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .marken button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .rahmen {
    overflow-x: auto;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-3);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
    font-weight: inherit;
  }
  thead th {
    min-width: 9rem;
  }
  .gruppe {
    padding-top: var(--abstand-4);
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  .anders td,
  .anders th {
    background: color-mix(in oklab, var(--akzent) 14%, transparent);
  }
  .anders th {
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  thead .leise,
  .eigen {
    display: block;
  }
  .verweis {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    font-weight: 600;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
  .nurvorlesen {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
