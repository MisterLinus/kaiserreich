<script lang="ts">
  // Das Weltdatum und der laufende Monat klein neben dem Artikel eines
  // Kalenders (0.5.1). Punkte zeigen Feste und Ereignisse, ihr Name steht im
  // Hinweis; ein Klick öffnet die große Ansicht. Ohne Weltdatum steht nichts.
  import Mondzeichen from "./Mondzeichen.svelte";
  import { ladeKalenderblatt, type Blattjahr, type Blattmonat, type Kalenderblatt } from "../lib/kern";
  import { monatsfarbe, monatsraster } from "../lib/kalenderansicht";
  import { kalenderansicht, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung, stand }: { bereich: string; kennung: string; /** Wechselt mit dem Artikel, damit das Blatt neu lädt. */ stand?: unknown } = $props();
  const z = holeZustand();
  const einst = $derived(wikieinstellungenVon(z.bereiche.find((b) => b.id === bereich)));
  let blatt = $state<Kalenderblatt | null>(null);
  let jahr = $state<Blattjahr | null>(null);

  $effect(() => {
    const [b, k, sl] = [bereich, kennung, z.darfVerwalten];
    void [einst.gegenwart, stand];
    let aktuell = true;
    void (async () => {
      let neu = await ladeKalenderblatt(b, k, null, 1, true, sl);
      if (neu.jahr_heute !== null && !neu.jahre.some((j) => j.jahr === neu.jahr_heute)) neu = await ladeKalenderblatt(b, k, neu.jahr_heute, 1, true, sl);
      if (!aktuell) return;
      blatt = neu;
      jahr = neu.jahre.find((j) => j.jahr === neu.jahr_heute) ?? null;
    })().catch(() => aktuell && (blatt = null));
    return () => (aktuell = false);
  });

  const heute = $derived(blatt?.heute ?? null);
  const monat = $derived(heute === null ? null : (jahr?.monate.find((m) => heute >= m.start && heute < m.start + m.tage) ?? null));
  const tag = $derived(monat && heute !== null ? heute - monat.start + 1 : 0);
  const spalten = $derived(Math.max(1, blatt?.wochentage.length || 7));
  const wochentag = $derived(monat ? blatt?.wochentage[(monat.wochentag + tag - 1) % spalten] : undefined);
  /** Lange Wochen haben keinen Platz für Zahlen; dort steht nur die von heute. */
  const zahlen = $derived(spalten <= 10);

  const am = <T extends { tag: number | null }>(liste: T[], t: number) => liste.filter((x) => x.tag === t);
  const namen = (m: Blattmonat, t: number) => [
    ...am(m.jahreszeiten, t).map((x) => x.name),
    ...am(m.feste, t).map((x) => x.name),
    ...am(m.termine, t).map((x) => `${x.art}: ${x.titel}`),
    ...am(m.vollmonde, t).map((x) => `Vollmond ${blatt!.monde[x.mond].name}`),
  ];
  function oeffne(e: MouseEvent) {
    const ziel = kalenderansicht(bereich, kennung);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }
</script>

{#if blatt && jahr && monat}
  {@const m = monat}
  <section class="monatsblatt" aria-label="Weltdatum" style:--monat={monatsfarbe(m.farbe, m.nummer)}>
    <h2>Weltdatum</h2>
    <p class="datum">{#if wochentag}<span class="leise klein">{wochentag}</span>{/if}<strong>{tag}. {m.name} {jahr.text}</strong></p>
    <button type="button" class="blatt" aria-label={`${m.name} ${jahr.text} im Kalender öffnen`} data-seite={kalenderansicht(bereich, kennung)} onclick={oeffne} onauxclick={(e) => e.button === 1 && oeffne(e)}>
      <span class="raster" class:lang={!zahlen} style:--spalten={spalten}>
        {#each monatsraster(m.tage, m.wochentag, spalten).flat() as t, i (i)}
          {#if t === null || t < m.ab_tag}
            <span></span>
          {:else}
            {@const was = namen(m, t)}
            {@const mond = am(m.vollmonde, t)[0]}
            <span class="tag" class:heute={t === tag} class:fest={am(m.feste, t).length > 0} title={[`${t}. ${m.name}${t === tag ? " (heute)" : ""}`, ...was].join("\n")}>
              {#if zahlen || t === tag}<span class="zahl">{t}</span>{/if}
              {#if (zahlen || t !== tag) && (am(m.termine, t).length || am(m.feste, t).length || am(m.jahreszeiten, t).length)}<span class="punkt"></span>{/if}
              {#if mond && zahlen}<span class="mond" aria-hidden="true"><Mondzeichen name={blatt.monde[mond.mond].name} farbe={blatt.monde[mond.mond].farbe} bild={blatt.monde[mond.mond].bild} groesse="0.6rem" /></span>{/if}
            </span>
          {/if}
        {/each}
      </span>
    </button>
  </section>
{/if}

<style>
  .monatsblatt {
    margin-top: var(--abstand-4);
  }
  h2 {
    margin: 0 0 var(--abstand-1);
    font-family: var(--schrift-text);
    font-size: 0.75rem;
    letter-spacing: 0.12em;
    text-transform: uppercase;
    color: var(--akzent-text);
  }
  .datum {
    display: flex;
    flex-direction: column;
    margin: 0 0 var(--abstand-2);
  }
  .blatt {
    display: block;
    width: 100%;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-top: 0.35rem solid var(--monat);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--monat) 14%, var(--flaeche-1));
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .blatt:hover,
  .blatt:focus-visible {
    border-color: var(--akzent);
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(var(--spalten), minmax(0, 1fr));
    gap: 2px;
  }
  .tag {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 1;
    min-width: 0;
    border-radius: 2px;
    background: color-mix(in oklab, var(--monat) 22%, var(--flaeche-1));
    font-size: 0.7rem;
    line-height: 1;
  }
  .lang .tag {
    font-size: 0.6rem;
  }
  .tag.fest {
    background: color-mix(in oklab, var(--monat) 45%, var(--flaeche-1));
  }
  .tag.heute {
    outline: 2px solid var(--akzent);
    font-weight: 700;
  }
  .punkt {
    position: absolute;
    bottom: 8%;
    left: 50%;
    width: 0.3rem;
    height: 0.3rem;
    border-radius: 50%;
    background: var(--akzent);
    transform: translateX(-50%);
  }
  .mond {
    position: absolute;
    top: 0;
    right: 0;
    line-height: 0;
  }
</style>
