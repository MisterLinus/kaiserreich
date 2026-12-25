<script lang="ts">
  // Eine Kachel im Wiki: oben das Bild im Format 1:1, darunter der Titel
  // auf einer Fläche. Fehlt das Bild, steht das Platzhalterbild der
  // Kategorie da. Stand und Sichtbarkeit stehen als Wort und Farbe darauf.
  import Geheimtruhe from "./Geheimtruhe.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import Kachelmenue from "./Kachelmenue.svelte";
  import aufgeloest from "../design/wiki/bilder/siegel-aufgeloest.webp";
  import ausgeloescht from "../design/wiki/bilder/siegel-ausgeloescht.webp";
  import vergangenheit from "../design/wiki/bilder/siegel-vergangenheit.webp";
  import verschollen from "../design/wiki/bilder/siegel-verschollen.webp";
  import zerstoert from "../design/wiki/bilder/siegel-zerstoert.webp";
  import { bildbreite, bildlage } from "../lib/bildlage";
  import { dateiUrl, type Kachelzeichen, type Kurz } from "../lib/kern";
  import { artikelseite, platzhalterbild, standart, uebersichten } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const SIEGEL: Record<Kachelzeichen, string> = { aufgeloest, ausgeloescht, vergangenheit, verschollen, zerstoert };

  type Props = {
    bereich: string;
    artikel: Kurz;
    /** Name der Kategorie, für das Platzhalterbild. */
    kategorie: string;
    /** Eine Zeile unter dem Titel, etwa „gehört zu …“. */
    zusatz?: string;
    klein?: boolean;
    /** Im Auswählmodus öffnet ein Klick den Artikel nicht. */
    gesperrt?: boolean;
    /** Statt zu öffnen: was ein Klick im Auswählmodus tut. */
    onwahl?: (ereignis: MouseEvent) => void;
    /** Tote nicht ausgrauen, etwa in „Aus dem Archiv“. */
    ohneTod?: boolean;
  };
  let { bereich, artikel, kategorie, zusatz = "", klein = false, gesperrt = false, onwahl, ohneTod = false }: Props = $props();
  const z = holeZustand();

  const seite = $derived(artikelseite(bereich, artikel.kennung));
  /** 0.4.1: Lange Namen werden kleiner, damit jede Kachel einzeilig bleibt. */
  const laenge = $derived(artikel.titel.length > 26 ? "sehr-lang" : artikel.titel.length > 18 ? "lang" : "");
  const platzhalter = $derived(platzhalterbild(kategorie, uebersichten[bereich]?.kategorien.find((k) => k.name === kategorie)?.symbol));
  let kaputt = $state(false);

  function gehe(ereignis: MouseEvent) {
    if (gesperrt) return onwahl?.(ereignis);
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

<div class="huelle">
<a
  class="kachel"
  class:klein
  class:gesperrt
  class:tot={artikel.tot && !ohneTod}
  class:ausser-zeit={!!artikel.zeithinweis}
  title={[artikel.titel + (artikel.tot && !ohneTod ? " (verstorben)" : ""), artikel.zeichen?.text ?? "", zusatz].filter(Boolean).join("\n")}
  href="#{seite}"
  onclick={(e) => {
    e.preventDefault();
    gehe(e);
  }}
  onauxclick={(e) => {
    if (e.button === 1) {
      e.preventDefault();
      gehe(e);
    }
  }}
>
  <span class="bild">
    {#if artikel.bild && !kaputt}
      <img src={dateiUrl(artikel.bild, bildbreite(480, artikel.bildmitte))} alt="" loading="lazy" style={bildlage(artikel.bildmitte)} onerror={() => (kaputt = true)} />
    {:else if platzhalter}
      <span class="platzhalter" style:--bild={`url("${platzhalter}")`} aria-hidden="true"></span>
    {/if}
    {#if zusatz}<span class="zusatz" class:neben={!!artikel.zeichen}>{zusatz}</span>{/if}
    {#if artikel.zeichen && !gesperrt}
      <span class="zustand" title={artikel.zeichen.text}><img src={SIEGEL[artikel.zeichen.zeichen]} alt="" draggable="false" /><span class="unsichtbar">{artikel.zeichen.text}</span></span>
    {/if}
    <span class="plaketten">
      {#if artikel.nur_spielleitung}
        <span class="plakette geheim"><Zeichen name="schloss" /> Nur Spielleitung</span>
      {:else if artikel.teils_geheim}
        <span class="plakette teils">teils geheim</span>
      {/if}
      {#if artikel.stand}
        <span class="plakette stand {standart(artikel.stand)}">{artikel.stand}</span>
      {/if}
    </span>
  </span>
  <span class="text">
    <span class="titel {laenge}">{artikel.titel}<Geheimtruhe {artikel} /></span>
    {#if artikel.zeithinweis}<span class="zeithinweis">{artikel.zeithinweis}</span>{/if}
  </span>
</a>
<!-- Neben dem Verweis, nicht darin: Ein Klick auf die Punkte öffnet den Artikel nie. -->
{#if !gesperrt}<Kachelmenue {bereich} kennung={artikel.kennung} titel={artikel.titel} />{/if}
</div>

<style>
  .huelle {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  /* Verstorbene Charaktere stehen grau und blass da. */
  .kachel.tot .bild {
    filter: grayscale(1);
    opacity: 0.6;
  }
  .kachel.tot .titel {
    color: var(--text-leise);
  }
  /* Zeitfilter: Artikel, die es im gewählten Weltjahr nicht gibt, stehen blass da. */
  .kachel.ausser-zeit {
    opacity: 0.5;
  }
  .zeithinweis {
    font-size: var(--text-klein);
    font-style: italic;
    color: var(--text-leise);
  }
  /* Im Auswählmodus zeigt der Zeiger, dass ein Klick nur auswählt. */
  .kachel.gesperrt {
    cursor: copy;
  }
  .kachel {
    display: flex;
    flex-direction: column;
    min-width: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    overflow: hidden;
    background: var(--flaeche-1);
    color: var(--text);
    text-decoration: none;
    box-shadow: var(--schatten-1);
    transition:
      transform var(--tempo),
      border-color var(--tempo);
  }
  .kachel:hover {
    border-color: var(--akzent);
    transform: translateY(-2px);
  }
  .bild {
    position: relative;
    display: block;
    aspect-ratio: 1;
    overflow: hidden;
    background: var(--flaeche-3);
  }
  img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .platzhalter {
    position: absolute;
    inset: 18%;
    background: var(--text-leise);
    mask: var(--bild) center / contain no-repeat;
    opacity: 0.55;
  }
  .plaketten {
    position: absolute;
    left: var(--abstand-2);
    right: var(--abstand-2);
    bottom: var(--abstand-2);
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .plakette {
    padding: 0.1rem var(--abstand-2);
    border-radius: var(--ecke-rund);
    border: var(--rahmen) solid currentColor;
    background: color-mix(in oklab, var(--flaeche-0) 82%, transparent);
    font-size: 0.75rem;
    font-weight: 600;
    line-height: 1.4;
  }
  .plakette {
    display: inline-flex;
    align-items: center;
    gap: 0.2rem;
  }
  .plakette :global(svg) {
    width: 0.8rem;
    height: 0.8rem;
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
  .geheim {
    color: var(--warnung);
  }
  .teils {
    color: var(--text-leise);
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 0.1rem;
    /* Rechts bleibt Platz für die drei Punkte. */
    padding: var(--abstand-2) 2.1rem var(--abstand-2) var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  /* 0.4.1: Der Name steht in einer Zeile, lange Namen kleiner und notfalls
     mit „…“; der ganze Name steht im Hinweis beim Drüberfahren. */
  .titel {
    font-family: var(--schrift-titel);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .titel.lang {
    font-size: 0.88em;
  }
  .titel.sehr-lang {
    font-size: 0.78em;
  }
  /* „gehört zu …“ erscheint erst beim Drüberfahren, oben im Bild. */
  .zusatz {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    padding: var(--abstand-1) var(--abstand-2);
    font-size: var(--text-klein);
    color: var(--text);
    background: color-mix(in oklab, var(--flaeche-0) 82%, transparent);
    opacity: 0;
    transition: opacity var(--tempo);
  }
  .zusatz.neben {
    padding-left: 3.25rem;
  }
  /* Aufgelöst, zerstört, ausgelöscht … als Metallsiegel oben links (0.4.2, gemalt seit 0.4.4). */
  .zustand {
    position: absolute;
    z-index: 1;
    top: var(--abstand-2);
    left: var(--abstand-2);
    width: max(2.25rem, 32px);
    height: max(2.25rem, 32px);
    filter: drop-shadow(0 1px 3px var(--schatten-farbe));
  }
  .zustand img {
    object-fit: contain;
  }
  .unsichtbar {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .kachel:hover .zusatz,
  .kachel:focus-visible .zusatz {
    opacity: 1;
  }
  .klein .titel {
    font-size: var(--text-klein);
  }
</style>
