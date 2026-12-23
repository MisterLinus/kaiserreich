<script lang="ts">
  // Ein aufgeklapptes Band mit den direkten Untereinträgen eines Artikels,
  // aus allen Kategorien. Jeder Untereintrag mit eigenen Untereinträgen
  // klappt darunter wieder ein eigenes Band auf, Stufe für Stufe.
  import Kachel from "./Kachel.svelte";
  import Unterband from "./Unterband.svelte";
  import { fehlertext, ladeKinder, type Kurz } from "../lib/kern";
  import { lesestand, uebersichten, zahl } from "../lib/wiki.svelte";

  type Props = {
    bereich: string;
    kennung: string;
    titel: string;
    /** Im Auswählmodus öffnet ein Klick keinen Artikel. */
    gesperrt?: boolean;
    tiefe?: number;
  };
  let { bereich, kennung, titel, gesperrt = false, tiefe = 1 }: Props = $props();

  let kinder = $state<Kurz[] | null>(null);
  let fehler = $state<string | null>(null);
  let offen = $state<Record<string, boolean>>({});

  $effect(() => {
    let aktuell = true;
    void lesestand(bereich);
    ladeKinder(bereich, kennung)
      .then((k) => aktuell && (kinder = k))
      .catch((e) => aktuell && (fehler = fehlertext(e)));
    return () => (aktuell = false);
  });

  const kategorieName = (typ: string) => uebersichten[bereich]?.kategorien.find((k) => k.kennung === typ)?.name ?? typ;
</script>

<section class="band" class:tief={tiefe > 1} aria-label={`Untereinträge von ${titel}`}>
  <h3>Zu {titel}</h3>
  {#if fehler}
    <p class="leise">Die Untereinträge ließen sich nicht laden: {fehler}</p>
  {:else if !kinder}
    <p class="leise">Lade …</p>
  {:else if kinder.length === 0}
    <p class="leise">Keine Untereinträge.</p>
  {:else}
    <div class="raster">
      {#each kinder as k (k.kennung)}
        {@const name = kategorieName(k.typ)}
        <div class="platz">
          <Kachel {bereich} artikel={k} kategorie={name} zusatz={k.unter ? `${name} › ${k.unter}` : name} klein {gesperrt} />
          {#if k.untereintraege > 0}
            <button type="button" class="aufklapper" aria-expanded={!!offen[k.kennung]} onclick={() => (offen[k.kennung] = !offen[k.kennung])}>
              {offen[k.kennung] ? "Zuklappen" : `${zahl(k.untereintraege)} ${k.untereintraege === 1 ? "Untereintrag" : "Untereinträge"}`}
            </button>
          {/if}
        </div>
        {#if offen[k.kennung]}
          <div class="voll">
            <Unterband {bereich} kennung={k.kennung} titel={k.titel} {gesperrt} tiefe={tiefe + 1} />
          </div>
        {/if}
      {/each}
    </div>
  {/if}
</section>

<style>
  .band {
    padding: var(--abstand-4);
    border-radius: var(--ecke-2);
    border-left: 3px solid var(--akzent);
    background: var(--flaeche-2);
  }
  .band.tief {
    background: var(--flaeche-1);
  }
  h3 {
    margin: 0 0 var(--abstand-3);
    font-family: var(--schrift-titel);
    font-size: var(--text-normal);
    color: var(--text-leise);
  }
  p {
    margin: 0;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
    grid-auto-flow: dense;
    gap: var(--abstand-3);
  }
  .platz {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    min-width: 0;
  }
  .voll {
    grid-column: 1 / -1;
  }
  .aufklapper {
    min-height: 2rem;
    border: var(--rahmen) dashed var(--rand);
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--akzent-text);
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .aufklapper[aria-expanded="true"] {
    border-style: solid;
    background: var(--flaeche-2);
  }
</style>
