<script lang="ts">
  // Die Rangliste eines Spiels (0.6.24). Gerechnet hat sie die App der
  // Spielleitung; hier stehen nur Punkte und Plätze, seit 0.6.27 mit Profilbild.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { fehlertext, ladeRangliste, type Ranglistenart, type Rangplatz, type Rangtafel } from "../../lib/kern";
  import { profilseite } from "../../lib/seiten";
  import { tagInWorten } from "../../lib/spiele.svelte";
  import { LEITUNG, spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Profilbild from "../welt/Profilbild.svelte";
  import Siegel from "../welt/Siegel.svelte";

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

  const SPALTE = { kaiserle: "Punkte", hoeher: "Richtige", raten: "Punkte", zeitstrahl: "Beste Runde", wettlauf: "Punkte", jahr: "Punkte", vierer: "Punkte" } as const;
  const REGEL = {
    kaiserle: "Gelöst beim ersten Versuch gibt 5 Punkte, danach 4, 3, 2 und 1. Zwei Rätsel am Tag, also höchstens 10 Punkte.",
    hoeher: "Jede richtige Entscheidung zählt einen Punkt, höchstens 19 am Tag.",
    raten: "Leicht gibt 1 Punkt, Mittel 2 und Schwer 3, höchstens 6 am Tag.",
    zeitstrahl: "Es zählt deine beste Runde: so viele Karten lagen richtig.",
    wettlauf: "Der kürzeste Weg gibt 10 Punkte, jede Stufe mehr kostet einen, das Ziel bringt immer mindestens einen. Aufgeben bringt keinen.",
    jahr: "Fünf Ereignisse am Tag mit je höchstens 100 Punkten. Je Jahr daneben gehen 4 Punkte ab, bei Ereignissen vor 1100 nur 1 und vor der Gründung ein halber.",
    vierer: "Ohne Fehler 10 Punkte, danach 8, 6 und 4. Nach vier Fehlern zählt jede gefundene Gruppe einen Punkt.",
  } as const;
  const zeilen = $derived(tafel?.[zeit] ?? []);
  /** Die ersten drei Zeilen stehen groß oben. Den Platz nennt jede selbst, auch bei Gleichstand. */
  const VORN = 3;
  const zahl = (hundertstel: number) => (hundertstel / 100).toLocaleString("de-DE", { minimumFractionDigits: 1, maximumFractionDigits: 2 });
  function zumProfil(konto: string) {
    onschliessen();
    z.flaeche.zeige(profilseite(konto));
  }
</script>

{#snippet wer(p: Rangplatz, groesse: number)}
  {@const s = welt.von(p.konto)}
  {#snippet bildname()}<Profilbild {s} name={p.name} {groesse} /><strong>{p.name}</strong>{/snippet}
  {#if s}<button type="button" class="wer" title="Zum Profil" onclick={() => zumProfil(p.konto)}>{@render bildname()}</button>{:else}<span class="wer">{@render bildname()}</span>{/if}
  <span class="dazu"><Siegel konto={p.konto} />{#if p.konto === LEITUNG && p.name !== "Spielleitung"}<span class="marke">Spielleitung</span>{/if}{#if p.ich}<span class="marke">du</span>{/if}</span>
{/snippet}
{#snippet werte(p: Rangplatz)}
  <span class="werte"><span class="punkte"><b>{p.punkte}</b> {SPALTE[liste]}</span>{#if liste === "kaiserle"}<span><b>{p.geloest}</b> gelöst</span><span title="Versuche im Schnitt"><b>{p.versuche == null ? "–" : zahl(p.versuche)}</b> Versuche</span>{/if}</span>
{/snippet}

<Fenster titel={`Rangliste: ${titel}`} mittel {onschliessen}>
  {#snippet rechts()}<Knopf aria-label="Schließen" onclick={onschliessen}>×</Knopf>{/snippet}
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
      <div class="tafel">
      <ol class="vorn" aria-label="Die ersten drei">
        {#each zeilen.slice(0, VORN) as p (p.konto)}
          <li class="eins" data-platz={p.platz} class:ich={p.ich}><span class="platz"><span class="nurhoeren">Platz&nbsp;</span>{p.platz}</span>{@render wer(p, 96)}{@render werte(p)}</li>
        {/each}
      </ol>
      {#if zeilen.length > VORN}
        <ol class="rest" aria-label="Weitere Plätze">
          {#each zeilen.slice(VORN) as p, j (p.konto)}
            {@const i = j + VORN}
            {#if p.platz > zeilen[i - 1].platz + 1 && p.ich && i === zeilen.length - 1 && i >= 10}
              <li class="luecke" aria-hidden="true">⋮</li>
            {/if}
            <li class="zeile" class:ich={p.ich}><span class="platz"><span class="nurhoeren">Platz&nbsp;</span>{p.platz}</span>{@render wer(p, 56)}{@render werte(p)}</li>
          {/each}
        </ol>
      {/if}
      </div>
    {:else}
      <p>{zeit === "monat" ? "In diesem Monat hat noch niemand gepunktet." : "Noch hat niemand gepunktet."}</p>
    {/if}
  {/if}
  <p class="leise klein">{REGEL[liste]} Bei gleicher Leistung teilt man sich den Platz.</p>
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
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .tafel {
    container-type: inline-size;
    display: grid;
    gap: var(--abstand-3);
    font-variant-numeric: tabular-nums;
  }
  /* Der Erste steht in der Mitte und etwas höher. Vorgelesen wird trotzdem nach Platz. */
  .vorn {
    display: flex;
    align-items: stretch;
    justify-content: center;
    gap: var(--abstand-3);
  }
  .eins {
    display: grid;
    flex: 1 1 0;
    justify-items: center;
    align-content: start;
    gap: var(--abstand-2);
    min-width: 0;
    max-width: 15rem;
    padding: var(--abstand-3) var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    text-align: center;
  }
  .eins:first-child:not(:last-child) {
    order: 1;
  }
  .eins:last-child:nth-child(3) {
    order: 2;
  }
  /* Unten enden alle gleich, oben beginnt der Erste höher, egal wie viel auf den anderen Karten steht. */
  .eins:not([data-platz="1"]) {
    margin-top: var(--abstand-5);
  }
  .eins[data-platz="1"] {
    padding-block: var(--abstand-4) var(--abstand-5);
    border: 2px solid var(--akzent);
  }
  .platz {
    display: inline-grid;
    place-items: center;
    min-width: 1.8rem;
    height: 1.8rem;
    border-radius: var(--ecke-rund);
    font-weight: 700;
  }
  .eins .platz {
    border: 2px solid var(--akzent);
  }
  .eins[data-platz="1"] .platz {
    background: var(--akzent);
    color: var(--auf-akzent);
  }
  .nurhoeren {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .wer {
    display: flex;
    align-items: center;
    gap: var(--abstand-4);
    min-width: 0;
    overflow-wrap: anywhere;
  }
  /* Ein Rahmen steht über das Bild hinaus, vor allem oben. */
  .eins .wer {
    display: grid;
    justify-items: center;
    gap: var(--abstand-4);
    max-width: 100%;
    padding-top: var(--abstand-4);
    font-size: var(--text-gross);
  }
  .wer strong {
    min-width: 0;
    max-width: 100%;
  }
  .dazu {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-1);
  }
  .dazu:empty {
    display: none;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: 999px;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-3);
    padding: var(--abstand-3) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .werte {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--abstand-1) var(--abstand-4);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .zeile .werte {
    margin-left: auto;
  }
  .zeile .werte > span {
    display: grid;
    justify-items: center;
    min-width: 3.5rem;
  }
  .punkte b {
    color: var(--text);
    font-size: var(--text-gross);
  }
  .ich,
  .eins.ich {
    background: var(--flaeche-3);
  }
  .luecke {
    text-align: center;
  }
  button.wer {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .eins button.wer {
    font-size: var(--text-gross);
    text-align: center;
  }
  button.wer:hover strong {
    text-decoration: underline;
  }
  /* Ist es zu schmal für drei nebeneinander, werden auch sie zu Zeilen. */
  @container (max-width: 30rem) {
    .vorn {
      display: grid;
      justify-content: stretch;
    }
    .eins {
      order: 0 !important;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: var(--abstand-2) var(--abstand-3);
      width: 100%;
      max-width: none;
      margin-top: 0 !important;
      padding: var(--abstand-4) var(--abstand-3) !important;
      box-sizing: border-box;
    }
    .eins .wer {
      display: flex;
      padding-top: 0;
      text-align: left;
    }
    .eins .wer :global(.profilbild) {
      width: 4rem !important;
      height: 4rem !important;
    }
    .eins .werte {
      margin-left: auto;
    }
  }
</style>
