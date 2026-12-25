<script lang="ts">
  // Ein Fund mit seinen Fundstellen und Vorschlägen (0.5.0, Schritt 3). Was
  // die KI schreibt, steht hier nur als Text, nie als HTML.
  import { tick, type Snippet } from "svelte";
  import { artikelseite, kiseite } from "../../lib/wiki.svelte";
  import type { Kiakte, Kiaktenansicht, Kifund, Kipunkt, Kivorschlag } from "../../lib/kern";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Ablehnen from "./Ablehnen.svelte";
  import { angefangene, punktschluessel } from "./Entscheidungsformular.svelte";
  import { geheZu, ohneZiele, WORT } from "./texte";
  import Vorschlag from "./Vorschlag.svelte";

  let { bereich, akte, fund = null, vorschlaege = [], lagen = [], neuschreiber = null, klappbar = false, onansicht, ongeaendert, nachher }: {
    bereich: string;
    akte: Kiakte;
    /** Fehlt bei Vorschlägen, die zu keinem Fund gehören. */
    fund?: Kifund | null;
    vorschlaege?: Kivorschlag[];
    lagen?: Kiaktenansicht["lagen"];
    neuschreiber?: Kiaktenansicht["neuschreiber"];
    /** Ist er erledigt, bleibt eine Zeile mit Titel und Entscheidung (0.5.8). */
    klappbar?: boolean;
    onansicht: (neu: Kiaktenansicht, punkt: Kipunkt) => void;
    ongeaendert: (punkt: Kipunkt) => void;
    /** Steht direkt unter jedem Vorschlag, mit seiner Nummer. */
    nachher?: Snippet<[number]>;
  } = $props();
  const z = holeZustand();

  const STUFE: Record<Kifund["stufe"], string> = { widerspruch: "Widerspruch", unklar: "Unklar", hinweis: "Hinweis" };
  const archiv = $derived(kiseite(bereich, "entscheidungen"));
  /** Die Artikel der Fundstellen. Kommt der Fund wieder, sind sie dabei, und mit ihnen die Entscheidung. */
  const beteiligt = $derived.by(() => {
    const alle = new Map((fund?.stellen ?? []).filter((s) => s.ort !== "entscheidung").map((s) => [s.kennung, s.titel]));
    const geprueft = akte.artikel.find((a) => a.kennung === akte.wunsch.artikel);
    if (!alle.size && geprueft) alle.set(geprueft.kennung, geprueft.titel);
    return [...alle].map(([kennung, titel]) => ({ kennung, titel }));
  });
  const lage = (nr: number) => lagen.find((l) => l.nr === nr);
  const abgelehnt = (b: Kifund["bescheid"]) => !["offen", "zurueckgestellt"].includes(b);
  /** Zählt wie der Kern: Ist jeder Vorschlag angenommen oder abgelehnt, wartet nichts mehr. */
  const erledigt = $derived(fund?.bescheid === "offen" && vorschlaege.length > 0 && vorschlaege.every((v) => ["angenommen", "neu_geschrieben"].includes(lage(v.nr)?.lage ?? "") || abgelehnt(v.bescheid)));
  /** Ein angefangenes Formular bleibt, auch wenn der Fund inzwischen erledigt ist. */
  const formular = $derived(!!fund && angefangene.has(punktschluessel(bereich, { akte: akte.id, was: "fund", nr: fund.nr })));
  /** In diesem Fund oder einem seiner Vorschläge schreibt gerade jemand eine Entscheidung. */
  const angefangen = $derived(formular || vorschlaege.some((v) => angefangene.has(punktschluessel(bereich, { akte: akte.id, was: "vorschlag", nr: v.nr }))));
  /** Was aus dem Fund wurde, in wenigen Worten. */
  const ausgang = $derived.by(() => {
    if (!fund) return null;
    if (WORT[fund.bescheid]) return `Abgelehnt: ${WORT[fund.bescheid]}`;
    if (!erledigt) return null;
    const genommen = vorschlaege.filter((v) => ["angenommen", "neu_geschrieben"].includes(lage(v.nr)?.lage ?? "")).length;
    if (vorschlaege.length === 1) return genommen ? (lage(vorschlaege[0].nr)?.lage === "neu_geschrieben" ? "Neu geschrieben" : "Vorschlag angenommen") : "Vorschlag abgelehnt";
    if (!genommen) return "Alle Vorschläge abgelehnt";
    return genommen === vorschlaege.length ? "Alle Vorschläge angenommen" : `${genommen} von ${vorschlaege.length} Vorschlägen angenommen`;
  });
  const klappt = $derived(klappbar && !!ausgang && !angefangen);
  let auf = $state(false);
  let zeile = $state<HTMLButtonElement>();
  // Eben erledigt: Der gedrückte Knopf ist weg, der Fokus geht auf die Zeile.
  let vorher: boolean | null = null;
  $effect(() => {
    const jetzt = klappt;
    if (jetzt && vorher === false) {
      auf = false;
      void tick().then(() => {
        const hier = document.activeElement;
        if (!hier || hier === document.body) zeile?.focus({ preventScroll: true });
      });
    }
    vorher = jetzt;
  });
</script>

{#snippet verweis(kennung: string, titel: string, absatz: string | null)}<a href="#{artikelseite(bereich, kennung)}" data-artikel={kennung} onclick={(e) => geheZu(z, bereich, kennung, e, absatz)}>{titel}</a>{/snippet}

<article data-welt={bereich} class={fund?.stufe} class:erledigt={klappt}>
  {#if klappt && fund}
    <h3 class="klappe">
      <button type="button" aria-expanded={auf} bind:this={zeile} onclick={() => (auf = !auf)}>
        <span class="pfeil" aria-hidden="true">▸</span><span class="name">{ohneZiele(fund.titel)}</span> <span class="marke">{ausgang}</span>
      </button>
    </h3>
  {/if}
  {#if !klappt || auf}
  {#if fund}
    {#if !klappt}<h3><span class="marke">{STUFE[fund.stufe]}</span> {ohneZiele(fund.titel)}</h3>{:else}<p><span class="marke">{STUFE[fund.stufe]}</span></p>{/if}
    <p class="text">{ohneZiele(fund.erklaerung)}</p>
    {#if fund.stellen.length}
      <ul aria-label="Fundstellen">
        {#each fund.stellen as s, i (i)}
          <li>
            <p class="ort">
              {#if s.ort === "entscheidung"}Entscheidung <a href="#{archiv}" data-seite={archiv} onclick={(e) => (e.preventDefault(), z.flaeche.zeige(archiv))}>„{s.titel}“</a>{:else}{@render verweis(s.kennung, s.titel, s.absatz)}{s.ort === "angaben" ? ", Steckbrief" : ""}{/if}
              {#if s.geheim}<span class="marke">geheim</span>{/if}
            </p>
            <blockquote>{ohneZiele(s.zitat)}</blockquote>
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
  {#each vorschlaege as v, i (v.nr)}
    {#if i}<hr />{/if}
    <Vorschlag {bereich} {akte} {v} lage={lage(v.nr)?.lage} bearbeitet={lage(v.nr)?.eigener ?? null} neuerBericht={lage(v.nr)?.neuer_bericht ?? null} gesperrt={!!fund && abgelehnt(fund.bescheid)} {neuschreiber} {onansicht} {ongeaendert} />
    {@render nachher?.(v.nr)}
  {/each}
  <!-- Was jetzt kommt, gilt dem ganzen Fund. -->
  {#if fund && vorschlaege.length}<hr />{/if}
  {#if erledigt}
    <p class="leise">Fund erledigt</p>
  {/if}
  {#if fund && (!erledigt || formular)}
    <Ablehnen {bereich} punkt={{ akte: akte.id, was: "fund", nr: fund.nr }} bescheid={fund.bescheid} wozu={`Fund „${ohneZiele(fund.titel)}“`} vorlage={{ thema: ohneZiele(fund.titel), erklaerung: ohneZiele(fund.erklaerung), artikel: beteiligt }} ganz {onansicht} />
  {/if}
  {/if}
</article>

<style>
  article {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3) var(--abstand-4);
    border-left: var(--abstand-1) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  article.widerspruch {
    border-left-color: var(--warnung);
  }
  h3,
  p {
    margin: 0;
  }
  article.erledigt {
    border-left-color: var(--rand);
  }
  .klappe button {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
    width: 100%;
    min-height: var(--ziel);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .klappe .name {
    flex: 1 1 10rem;
    min-width: 0;
    overflow-wrap: anywhere;
  }
  .pfeil {
    transition: rotate 120ms;
  }
  [aria-expanded="true"] .pfeil {
    rotate: 90deg;
  }
  .text,
  blockquote {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  hr {
    width: 100%;
    margin: var(--abstand-3) 0;
    border: 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  blockquote {
    margin: var(--abstand-1) 0 0;
    padding-left: var(--abstand-3);
    border-left: var(--rahmen) solid var(--rand);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
</style>
