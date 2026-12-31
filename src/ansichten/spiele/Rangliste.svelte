<script lang="ts">
  // Die Rangliste eines Spiels (0.6.24). Gerechnet hat sie die App der
  // Spielleitung; hier stehen nur Punkte und Plätze.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeRangliste, type Ranglistenart, type Rangtafel } from "../../lib/kern";
  import { profilseite } from "../../lib/seiten";
  import { tagInWorten } from "../../lib/spiele.svelte";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { bereich, liste, titel, onschliessen }: { bereich: string; liste: Ranglistenart; titel: string; onschliessen: () => void } = $props();
  const z = holeZustand();
  let tafel = $state.raw<Rangtafel | null | undefined>(undefined);
  let fehler = $state<string | null>(null);
  let zeit = $state<"monat" | "gesamt">("monat");
  untrack(() => ladeRangliste(bereich, liste)).then(
    (t) => (tafel = t),
    (f) => (fehler = fehlertext(f)),
  );
  // Vom Namen geht es zum Profil, sobald man es sehen darf.
  $effect(() => (z.darfPenPaper ? welt.oeffne() : undefined));

  const SPALTE = { kaiserle: "Punkte", hoeher: "Richtige", raten: "Punkte", zeitstrahl: "Beste Runde" } as const;
  const REGEL = {
    kaiserle: "Gelöst beim ersten Versuch gibt 5 Punkte, danach 4, 3, 2 und 1. Zwei Rätsel am Tag, also höchstens 10 Punkte.",
    hoeher: "Jede richtige Entscheidung zählt einen Punkt, höchstens 19 am Tag.",
    raten: "Leicht gibt 1 Punkt, Mittel 2 und Schwer 3, höchstens 6 am Tag.",
    zeitstrahl: "Es zählt deine beste Runde: so viele Karten lagen richtig.",
  } as const;
  const zeilen = $derived(tafel?.[zeit] ?? []);
  const zahl = (hundertstel: number) => (hundertstel / 100).toLocaleString("de-DE", { minimumFractionDigits: 1, maximumFractionDigits: 2 });
  function zumProfil(konto: string) {
    onschliessen();
    z.flaeche.zeige(profilseite(konto));
  }
</script>

<Fenster titel={`Rangliste: ${titel}`} {onschliessen}>
  <div class="wahl" role="group" aria-label="Zeitraum">
    <Knopf art={zeit === "monat" ? "haupt" : "neben"} aria-pressed={zeit === "monat"} onclick={() => (zeit = "monat")}>Dieser Monat</Knopf>
    <Knopf art={zeit === "gesamt" ? "haupt" : "neben"} aria-pressed={zeit === "gesamt"} onclick={() => (zeit = "gesamt")}>Gesamt</Knopf>
  </div>
  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {:else if tafel === undefined}
    <p class="leise">Lädt …</p>
  {:else if tafel === null}
    <p>Noch gibt es keine Rangliste. Die App der Spielleitung rechnet sie aus und schickt sie mit dem nächsten Abgleich.</p>
  {:else}
    <p class="leise klein">Stand: bis einschließlich {tagInWorten(tafel.bis)}. Der laufende Tag zählt noch nicht mit.</p>
    {#if zeilen.length}
      <table>
        <thead>
          <tr><th scope="col">Platz</th><th scope="col" class="name">Name</th><th scope="col">{SPALTE[liste]}</th>{#if liste === "kaiserle"}<th scope="col">Gelöst</th><th scope="col">Versuche im Schnitt</th>{/if}</tr>
        </thead>
        <tbody>
          {#each zeilen as p, i (p.konto)}
            {#if i > 0 && p.platz > zeilen[i - 1].platz + 1 && p.ich && i === zeilen.length - 1 && i >= 10}
              <tr class="luecke" aria-hidden="true"><td colspan={liste === "kaiserle" ? 5 : 3}>⋮</td></tr>
            {/if}
            <tr class:ich={p.ich} data-platz={p.platz <= 3 ? p.platz : undefined}>
              <td><span class="platz">{p.platz}</span></td>
              <th scope="row" class="name">
                {#if welt.von(p.konto)}<button type="button" title="Zum Profil" onclick={() => zumProfil(p.konto)}>{p.name}</button>{:else}{p.name}{/if}
                {#if p.ich}<span class="leise klein">du</span>{/if}
              </th>
              <td class="punkte">{p.punkte}</td>
              {#if liste === "kaiserle"}<td>{p.geloest}</td><td>{p.versuche == null ? "–" : zahl(p.versuche)}</td>{/if}
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p>{zeit === "monat" ? "In diesem Monat hat noch niemand gepunktet." : "Noch hat niemand gepunktet."}</p>
    {/if}
  {/if}
  <p class="leise klein">{REGEL[liste]} Bei gleicher Leistung teilt man sich den Platz.</p>
  {#snippet fuss()}<Knopf onclick={onschliessen}>Schließen</Knopf>{/snippet}
</Fenster>

<style>
  .wahl {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  p {
    margin: 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-variant-numeric: tabular-nums;
  }
  th,
  td {
    padding: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: right;
  }
  thead th {
    color: var(--text-leise);
    font-size: var(--text-klein);
    font-weight: 400;
    overflow-wrap: normal;
    vertical-align: bottom;
  }
  th:first-child,
  td:first-child {
    width: 3rem;
    text-align: center;
  }
  .name {
    text-align: left;
    font-weight: 600;
    overflow-wrap: anywhere;
  }
  .punkte {
    font-weight: 700;
  }
  .platz {
    display: inline-grid;
    place-items: center;
    min-width: 1.8rem;
    height: 1.8rem;
    border-radius: var(--ecke-rund);
  }
  [data-platz] .platz {
    border: 2px solid var(--akzent);
    font-weight: 700;
  }
  [data-platz="1"] .platz {
    background: var(--akzent);
    color: var(--auf-akzent);
  }
  .ich {
    background: var(--flaeche-3);
  }
  .luecke td {
    padding: 0;
    text-align: center;
  }
  button {
    min-height: 2rem;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
</style>
