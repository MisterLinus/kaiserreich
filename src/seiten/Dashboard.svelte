<script lang="ts">
  import Angefangen from "../ansichten/Angefangen.svelte";
  // Die Startseite eines Arbeitsbereichs: Bestand, zuletzt geänderte
  // Artikel und fünf Plätze mit einem zufälligen Artikel. Ein Platz bleibt
  // frei, bis er in den Wiki-Einstellungen eine Kategorie bekommt.
  import { untrack } from "svelte";
  import Kachel from "../ansichten/Kachel.svelte";
  import Leseeckeinhalt from "../ansichten/Leseeckeinhalt.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeZufall, ladeZuletzt, type Kurz, type Zufallskarte } from "../lib/kern";
  import { bereichVon } from "../lib/seiten";
  import { artikelseite, besucht, kategoriename, ladeUebersicht, standart, uebersichten, weltjahr, wikieinstellungen, wikieinstellungenVon, zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { seite }: { seite: string } = $props();
  const z = holeZustand();
  const bereich = $derived(bereichVon(seite, z.bereiche));
  const id = $derived(bereich?.id ?? "");
  const uebersicht = $derived(id ? uebersichten[id] : undefined);
  const PLAETZE = 5;
  /** So viele holt die App. Gezeigt wird eine volle Reihe, mindestens die gewählten Plätze (0.6.16). */
  const HOECHSTENS_JE_REIHE = 24;
  let reihe = $state<HTMLElement | null>(null);
  let breite = $state(0);
  function misst(el: HTMLElement) {
    if (typeof ResizeObserver === "undefined") return;
    const b = new ResizeObserver(() => (breite = el.clientWidth));
    b.observe(el);
    return { destroy: () => b.disconnect() };
  }
  const spalten = $derived.by(() => (breite && reihe ? getComputedStyle(reihe).gridTemplateColumns.split(" ").length : 0));
  const SCHUB = 50;
  const HOECHSTENS = 500;

  let zuletzt = $state<Kurz[]>([]);
  let ende = $state(false);
  let laedt = $state(false);
  let zufall = $state<Zufallskarte[]>([]);
  let fehler = $state<string | null>(null);
  let fuss = $state<HTMLElement | null>(null);

  // Wer nichts einstellen darf, sieht nur die Plätze, für die es etwas gibt.
  const nurLesen = $derived(!z.darfVerwalten);
  const quellen = $derived(wikieinstellungenVon(bereich).zufall);
  /** Die gewählten Plätze, danach, was die Reihe füllt. */
  const vorne = $derived(nurLesen ? Math.min(zufall.length, PLAETZE) : PLAETZE);
  const plaetze = $derived.by(() => {
    const eigene = nurLesen ? vorne : Math.min(quellen.length, PLAETZE);
    const mehr = zufall.slice(eigene).filter((k) => k.artikel).slice(0, Math.max(0, spalten - vorne));
    return [...Array.from({ length: vorne }, (_, i) => ({ karte: i < eigene ? zufall[i] : undefined, frei: !nurLesen && !quellen[i]?.kategorie })), ...mehr.map((karte) => ({ karte, frei: false }))];
  });
  const kategorien = $derived(uebersicht?.kategorien.filter((k) => k.anzahl > 0).length ?? 0);
  const altstand = $derived(uebersicht?.staende.filter((s) => standart(s.name) === "alt").reduce((n, s) => n + s.anzahl, 0) ?? 0);
  const weiter = $derived(besucht.filter((b) => b.seite.startsWith(`artikel:${id}:`)).at(-1) ?? null);

  $effect(() => {
    if (!id) return;
    void weltjahr.stand;
    untrack(() => {
      ladeUebersicht(id).catch((e) => (fehler = fehlertext(e)));
      zuletzt = [];
      geholt = 0;
      ende = false;
      mehr();
      wuerfle();
    });
  });

  /** Wie viele Einträge schon geholt sind, doppelte mitgezählt. */
  let geholt = 0;

  async function mehr() {
    if (laedt || ende || !id) return;
    laedt = true;
    try {
      const neu = (await ladeZuletzt(id, geholt, SCHUB)) ?? [];
      geholt += neu.length;
      // Jeder Artikel steht nur einmal da, mit seiner letzten Änderung. Wurde
      // zwischendurch etwas geändert, rutscht er sonst ein zweites Mal herein.
      const da = new Set(zuletzt.map((k) => k.kennung));
      zuletzt = [...zuletzt, ...neu.filter((k) => !da.has(k.kennung) && (da.add(k.kennung), true))];
      if (neu.length < SCHUB || geholt >= HOECHSTENS) ende = true;
    } catch (e) {
      fehler = fehlertext(e);
      ende = true;
    } finally {
      laedt = false;
    }
  }

  async function wuerfle() {
    try {
      zufall = (await ladeZufall(id, HOECHSTENS_JE_REIHE)) ?? [];
    } catch (e) {
      fehler = fehlertext(e);
    }
  }

  // Wer bis unten liest, bekommt die nächsten 50, bis 500 erreicht sind.
  $effect(() => {
    if (!fuss || typeof IntersectionObserver === "undefined") return;
    const beobachter = new IntersectionObserver((e) => e.some((x) => x.isIntersecting) && untrack(mehr), { rootMargin: "300px" });
    beobachter.observe(fuss);
    return () => beobachter.disconnect();
  });

  function gehe(ziel: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }

  const datum = (iso: string) => {
    const d = new Date(iso);
    return Number.isNaN(d.getTime()) ? "" : d.toLocaleDateString("de-DE", { day: "numeric", month: "short", year: "numeric" });
  };

  /** Der Anfang des Artikels als reiner Text, ohne HTML. */
  function klartext(html: string): string {
    const doc = new DOMParser().parseFromString(html, "text/html");
    return [...doc.body.children].map((e) => e.textContent?.trim() ?? "").filter(Boolean).join(" ") || doc.body.textContent?.trim() || "";
  }
</script>

{#if bereich && id}
  <header class="kopf">
    <h2>{bereich.name}</h2>
    {#if uebersicht}
      <p class="bestand">
        {zahl(uebersicht.gesamt)} Artikel in {kategorien}
        {kategorien === 1 ? "Kategorie" : "Kategorien"}{#if altstand > 0}<span aria-hidden="true">{" · "}</span>Noch im Altstand: {zahl(altstand)}{/if}
      </p>
    {/if}
  </header>

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}

  {#if uebersicht && uebersicht.gesamt === 0}
    <Hinweis art="info">
      In diesem Arbeitsbereich steht noch kein Artikel. Den Kanka-Import findest du in den Wiki-Einstellungen.
    </Hinweis>
    <div><Knopf data-seite={wikieinstellungen(id)} onclick={() => z.flaeche.zeige(wikieinstellungen(id))}>Zu den Wiki-Einstellungen</Knopf></div>
  {:else}
    <Leseeckeinhalt bereich={id} ort="start" />
    {#if weiter}
      <p class="weiter">
        Weiterlesen:
        <a href="#{weiter.seite}" onclick={(e) => (e.preventDefault(), gehe(weiter.seite, e))}>{weiter.titel}</a>
      </p>
    {/if}

    {#if !nurLesen || zufall.length > 0}
    <section class="zufall" aria-labelledby="zufall-titel">
      <div class="abschnittkopf">
        <h3 id="zufall-titel">Aus dem Archiv</h3>
        {#if quellen.some((q) => q.kategorie)}<Knopf art="still" onclick={wuerfle}>Neu ziehen</Knopf>{/if}
      </div>
      <div class="plaetze" bind:this={reihe} use:misst>
        {#each plaetze as { karte, frei }, i (i)}
          <div class="platz">
            {#if !frei && !karte}
              <p class="leise klein">Lade …</p>
            {:else if !frei && karte}
              <h4 title={karte.frage ?? karte.quelle}>{karte.frage ?? karte.quelle}</h4>
              {#if karte.artikel}
                <Kachel bereich={id} artikel={karte.artikel} kategorie={kategoriename(id, karte.artikel.typ)} ohneTod />
                {#if karte.anriss}<p class="anriss">{klartext(karte.anriss)}</p>{/if}
              {:else}
                <p class="leise klein">In „{karte.quelle}“ steht noch kein Artikel.</p>
              {/if}
            {:else}
              <button type="button" class="frei" data-seite={wikieinstellungen(id)} onclick={() => z.flaeche.zeige(wikieinstellungen(id))}>
                <span>Freier Platz</span>
                <span class="klein">In den Wiki-Einstellungen eine Kategorie wählen</span>
              </button>
            {/if}
          </div>
        {/each}
      </div>
    </section>
    {/if}

    {#if !nurLesen}<Angefangen bereich={id} />{/if}

    <section aria-labelledby="zuletzt-titel">
      <h3 id="zuletzt-titel">Kürzlich geändert</h3>
      <ol class="zuletzt">
        {#each zuletzt as k (k.kennung)}
          {@const ziel = artikelseite(id, k.kennung)}
          <li>
            <a href="#{ziel}" onclick={(e) => (e.preventDefault(), gehe(ziel, e))} onauxclick={(e) => e.button === 1 && (e.preventDefault(), gehe(ziel, e))}>{k.titel}</a>
            <span class="zweite">
              {kategoriename(id, k.typ)}{#if k.unter}{` › ${k.unter}`}{/if}
              {#if k.stand}<span aria-hidden="true">{" · "}</span><span class="stand {standart(k.stand)}">{k.stand}</span>{/if}
              <span aria-hidden="true">{" · "}</span>{datum(k.geaendert)}
            </span>
          </li>
        {/each}
      </ol>
      <div bind:this={fuss} class="fuss">
        {#if laedt}
          <p class="leise klein">Lade …</p>
        {:else if !ende}
          <Knopf art="still" onclick={mehr}>Weitere anzeigen</Knopf>
        {:else if zuletzt.length >= HOECHSTENS}
          <p class="leise klein">Hier endet die Liste nach {HOECHSTENS} Artikeln.</p>
        {/if}
      </div>
    </section>
  {/if}
{:else}
  <Hinweis art="warnung">Diesen Arbeitsbereich gibt es nicht (mehr). Vielleicht liegt er im Papierkorb.</Hinweis>
{/if}

<style>
  .kopf h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  .bestand {
    margin: var(--abstand-1) 0 0;
    color: var(--text-leise);
  }
  .weiter {
    margin: 0;
  }
  .weiter a,
  .zuletzt a {
    color: var(--akzent-text);
    text-decoration-thickness: 1px;
    text-underline-offset: 0.18em;
  }
  h3 {
    margin: 0 0 var(--abstand-3);
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
    font-weight: 600;
    padding-bottom: var(--abstand-1);
    border-bottom: 2px solid var(--rand);
    box-shadow: 0 1px 0 var(--akzent);
  }
  .abschnittkopf {
    display: flex;
    align-items: end;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  .abschnittkopf h3 {
    flex: 1;
  }
  .plaetze {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--abstand-4);
  }
  .platz {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    min-width: 0;
  }
  h4 {
    margin: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    font-size: var(--text-klein);
    font-weight: 600;
    color: var(--akzent-text);
  }
  .anriss {
    margin: 0;
    font-size: var(--text-klein);
    color: var(--text-leise);
    display: -webkit-box;
    -webkit-line-clamp: 4;
    line-clamp: 4;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }
  .frei {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: var(--abstand-1);
    aspect-ratio: 1;
    padding: var(--abstand-3);
    border: 2px dashed var(--rand);
    border-radius: var(--ecke-2);
    background: transparent;
    color: var(--text-leise);
    font: inherit;
    text-align: center;
    cursor: pointer;
  }
  .frei:hover {
    border-color: var(--akzent);
    color: var(--text);
  }
  /* Auf breiten Fenstern in zwei oder mehr Spalten (0.6.11). */
  .zuletzt {
    list-style: none;
    margin: 0;
    padding: 0;
    columns: 26rem;
    column-gap: var(--abstand-6);
  }
  .zuletzt li {
    break-inside: avoid;
    display: flex;
    flex-direction: column;
    padding: var(--abstand-2) 0;
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .zweite {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .stand.alt {
    color: var(--warnung);
  }
  .stand.neu {
    color: var(--erfolg);
  }
  .stand.sonst {
    color: var(--info);
  }
  .fuss {
    display: flex;
    justify-content: center;
    padding: var(--abstand-3);
  }
</style>
