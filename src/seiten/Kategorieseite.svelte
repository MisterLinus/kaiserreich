<script lang="ts">
  // Die Übersicht einer Kategorie oder Unter-Kategorie. Oben stehen die
  // Unter-Kategorien mit ihrer Zahl, darunter die Artikel als Kacheln.
  // Artikel mit Untereinträgen klappen ein Band unter ihrer Reihe auf.
  import Kachel from "../ansichten/Kachel.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, ladeWikiliste, type Kachel as KachelDaten, type Liste, type Sortierung } from "../lib/kern";
  import { kategorieseite, ladeUebersicht, symbol, uebersichten, wikieinstellungenVon, zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kategorie, unter }: { bereich: string; kategorie: string; unter: string | null } = $props();
  const z = holeZustand();

  const SORTIERUNGEN: { wert: Sortierung; anzeige: string }[] = [
    { wert: "name", anzeige: "Name A–Z" },
    { wert: "name_absteigend", anzeige: "Name Z–A" },
    { wert: "geaendert", anzeige: "Zuletzt geändert" },
    { wert: "beginn", anzeige: "Nach Weltdatum" },
  ];

  const einst = $derived(wikieinstellungenVon(z.bereiche.find((b) => b.id === bereich)));
  const info = $derived(uebersichten[bereich]?.kategorien.find((k) => k.kennung === kategorie));
  const staende = $derived(uebersichten[bereich]?.staende ?? []);
  const name = $derived(info?.name ?? kategorie);

  const jeSeite = $derived(einst.je_seite);
  let sortierung = $state<Sortierung>("name");
  let stand = $state("");
  let seite = $state(1);
  let liste = $state<Liste | null>(null);
  let kopf = $state<HTMLElement | null>(null);
  let fehler = $state<string | null>(null);
  /** Artikel, deren Untereinträge gerade aufgeklappt sind. */
  let offen = $state<Record<string, boolean>>({});

  // Die Sortierung beginnt mit der aus den Wiki-Einstellungen.
  const vorgabe = $derived(einst.sortierung);
  $effect.pre(() => {
    sortierung = vorgabe;
  });

  $effect(() => {
    if (!uebersichten[bereich]) ladeUebersicht(bereich).catch((e) => (fehler = fehlertext(e)));
  });

  $effect(() => {
    const anfrage = { kategorie, unter, stand: stand || null, sortierung, seite, je_seite: jeSeite };
    let aktuell = true;
    Promise.resolve(ladeWikiliste(bereich, anfrage))
      .then((l) => {
        if (!aktuell) return;
        liste = l;
        fehler = null;
      })
      .catch((e) => aktuell && (fehler = fehlertext(e)));
    return () => (aktuell = false);
  });

  /** Eine andere Seite der Kacheln beginnt wieder oben. */
  function blaettere(neu: number) {
    seite = neu;
    kopf?.scrollIntoView?.({ block: "start" });
  }

  function waehle(neu: () => void) {
    neu();
    seite = 1;
  }

  function gehe(ziel: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }

  const flach = (l: KachelDaten[]): KachelDaten[] => l.flatMap((c) => [c, ...flach(c.kinder)]);
  const zaehle = (k: KachelDaten): number => k.kinder.reduce((n, c) => n + 1 + zaehle(c), 0);
</script>

<header class="kopf" bind:this={kopf}>
  <span class="symbol" style:--bild={`url("${symbol(name, unter)}")`} aria-hidden="true"></span>
  <div>
    {#if unter}
      <p class="oben">
        <a href="#{kategorieseite(bereich, kategorie)}" onclick={(e) => (e.preventDefault(), gehe(kategorieseite(bereich, kategorie), e))}>{name}</a>
      </p>
    {/if}
    <h2>{unter ?? name}</h2>
    {#if liste}
      <p class="leise klein">{zahl(liste.artikel)} Artikel</p>
    {/if}
  </div>
</header>

{#if !unter && einst.unterkategorien && info && info.unter.some((u) => u.anzahl > 0)}
  <nav class="verzeichnis" aria-label="Unter-Kategorien">
    {#each info.unter.filter((u) => u.anzahl > 0) as u (u.name)}
      {@const ziel = kategorieseite(bereich, kategorie, u.name)}
      <a href="#{ziel}" onclick={(e) => (e.preventDefault(), gehe(ziel, e))} onauxclick={(e) => e.button === 1 && (e.preventDefault(), gehe(ziel, e))}>
        <span class="symbol klein" style:--bild={`url("${symbol(name, u.name)}")`} aria-hidden="true"></span>
        <span class="name">{u.name}</span>
        <span class="zahl">{zahl(u.anzahl)}</span>
      </a>
    {/each}
    {#if info.ohne_unter > 0}
      <span class="ohne leise klein">Ohne Unter-Kategorie: {zahl(info.ohne_unter)}</span>
    {/if}
  </nav>
{/if}

<div class="werkzeuge">
  <Auswahl beschriftung="Sortierung" wert={sortierung} moeglichkeiten={SORTIERUNGEN} onchange={(e) => waehle(() => (sortierung = (e.currentTarget as HTMLSelectElement).value as Sortierung))} />
  {#if staende.length > 0}
    <Auswahl
      beschriftung="Stand"
      wert={stand}
      moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...staende.map((s) => ({ wert: s.name, anzeige: s.name }))]}
      onchange={(e) => waehle(() => (stand = (e.currentTarget as HTMLSelectElement).value))}
    />
  {/if}
</div>

{#if fehler}
  <Hinweis art="fehler">{fehler}</Hinweis>
{:else if liste && liste.kacheln.length === 0}
  <p class="leer leise">In dieser Auswahl steht noch kein Artikel.</p>
{:else if liste}
  <div class="raster">
    {#each liste.kacheln as k (k.artikel.kennung)}
      {@const n = zaehle(k)}
      <div class="platz">
        <Kachel {bereich} artikel={k.artikel} kategorie={name} zusatz={k.gehoert_zu ? `gehört zu ${k.gehoert_zu.titel}` : ""} />
        {#if n > 0}
          <button type="button" class="aufklapper" aria-expanded={!!offen[k.artikel.kennung]} onclick={() => (offen[k.artikel.kennung] = !offen[k.artikel.kennung])}>
            {offen[k.artikel.kennung] ? "Untereinträge zuklappen" : `${zahl(n)} ${n === 1 ? "Untereintrag" : "Untereinträge"}`}
          </button>
        {/if}
      </div>
      {#if offen[k.artikel.kennung]}
        {@const alle = flach(k.kinder)}
        <section class="band" aria-label={`Untereinträge von ${k.artikel.titel}`}>
          <h3>Zu {k.artikel.titel}</h3>
          <div class="raster innen">
            {#each alle as c (c.artikel.kennung)}
              <Kachel {bereich} artikel={c.artikel} kategorie={name} klein />
            {/each}
          </div>
        </section>
      {/if}
    {/each}
  </div>

  {#if liste.seiten > 1}
    <nav class="blaettern" aria-label="Seiten">
      <Knopf art="still" disabled={liste.seite <= 1} onclick={() => blaettere(liste!.seite - 1)}>Zurück</Knopf>
      <span>Seite {liste.seite} von {liste.seiten}</span>
      <Knopf art="still" disabled={liste.seite >= liste.seiten} onclick={() => blaettere(liste!.seite + 1)}>Weiter</Knopf>
    </nav>
  {/if}
{:else}
  <p class="leise">Lade …</p>
{/if}

<style>
  .kopf {
    display: flex;
    align-items: center;
    gap: var(--abstand-4);
  }
  .kopf h2 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-haupttitel);
    font-weight: 600;
  }
  .kopf p {
    margin: 0;
  }
  .oben a {
    color: var(--akzent-text);
  }
  .symbol {
    flex: none;
    width: 3rem;
    height: 3rem;
    background: var(--akzent);
    mask: var(--bild) center / contain no-repeat;
  }
  .symbol.klein {
    width: 1.25rem;
    height: 1.25rem;
  }
  .verzeichnis {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
    gap: var(--abstand-2);
  }
  .verzeichnis a {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text);
    text-decoration: none;
  }
  .verzeichnis a:hover {
    border-color: var(--akzent);
  }
  .verzeichnis .name {
    flex: 1;
    min-width: 0;
  }
  .zahl {
    font-size: var(--text-klein);
    color: var(--text-leise);
    font-variant-numeric: tabular-nums;
  }
  .ohne {
    align-self: center;
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: end;
  }
  .raster {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10.5rem, 1fr));
    grid-auto-flow: dense;
    gap: var(--abstand-4);
  }
  .raster.innen {
    grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr));
    gap: var(--abstand-3);
  }
  .platz {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    min-width: 0;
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
  .band {
    grid-column: 1 / -1;
    padding: var(--abstand-4);
    border-radius: var(--ecke-2);
    border-left: 3px solid var(--akzent);
    background: var(--flaeche-2);
  }
  .band h3 {
    margin: 0 0 var(--abstand-3);
    font-family: var(--schrift-titel);
    font-size: var(--text-normal);
    color: var(--text-leise);
  }
  .blaettern {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--abstand-4);
  }
  .leer {
    text-align: center;
    padding: var(--abstand-6);
  }
</style>
