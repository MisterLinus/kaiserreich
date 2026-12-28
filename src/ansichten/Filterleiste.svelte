<script lang="ts">
  // Die Filterleiste über den Kacheln einer Kategorie oder Unter-Kategorie
  // (0.4.2), eingeklappt, bis man sie öffnet (0.4.3). Welche Filter es gibt und wie viele Artikel sie treffen, sagt
  // der Kern; Spielern zählt er nur, was sie sehen dürfen.
  import Auswahl from "../design/Auswahl.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { LEERE_SUCHE, merkmaleLeer, type Listenfilter, type Merkmale } from "../lib/kern";
  import { aendereWiki, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    bereich: string;
    kategorie: string;
    unter: string | null;
    filter: Listenfilter;
    merkmale: Merkmale;
    onwahl: (neu: Merkmale) => void;
  };
  let { bereich, kategorie, unter, filter, merkmale, onwahl }: Props = $props();
  const z = holeZustand();

  const OFFEN = "kaiserreich.filterleiste";
  const lies = () => {
    try {
      return localStorage.getItem(OFFEN) === "auf";
    } catch {
      return false;
    }
  };
  let offen = $state(lies());
  function schalte() {
    offen = !offen;
    try {
      localStorage.setItem(OFFEN, offen ? "auf" : "zu");
    } catch {
      // Ohne Speicher gilt die Wahl bis zum Schließen.
    }
  }

  const gewaehlt = $derived(Object.keys(merkmale.felder ?? {}).length + [merkmale.stand, merkmale.bild, merkmale.datum].filter((x) => x != null).length);

  function setzeFeld(kennung: string, wert: string) {
    const felder = { ...(merkmale.felder ?? {}) };
    if (wert) felder[kennung] = wert;
    else delete felder[kennung];
    onwahl({ ...merkmale, felder });
  }
  const wertVon = (e: Event) => (e.currentTarget as HTMLSelectElement).value;
  const jaNein = (w: string) => (w === "" ? null : w === "ja");
  const alsText = (b: boolean | null | undefined) => (b == null ? "" : b ? "ja" : "nein");

  // ---------- Als Suche merken ----------
  let name = $state<string | null>(null);
  const arbeitsbereich = $derived(z.bereiche.find((b) => b.id === bereich));

  async function merke(e: SubmitEvent) {
    e.preventDefault();
    const n = name?.trim();
    if (!n || !arbeitsbereich) return;
    const neu = { name: n, anfrage: { ...LEERE_SUCHE, kategorie, unter, merkmale: $state.snapshot(merkmale), anzahl: 0 }, alle_bereiche: false };
    const suchen = [...(wikieinstellungenVon(arbeitsbereich).suchen ?? []).filter((s) => s.name.toLowerCase() !== n.toLowerCase()), neu];
    const fehler = await aendereWiki(arbeitsbereich, { suchen });
    if (!fehler) name = null;
    z.melde(fehler ?? `Gemerkt als „${n}“. Du findest die Suche oben in der Seitenleiste.`, null, fehler ? "fehler" : "erfolg");
  }
</script>

<section class="filter" aria-label="Filter">
  <div class="kopf">
    <button type="button" class="auf" aria-expanded={offen} onclick={schalte}>
      <span class="winkel" class:offen aria-hidden="true">▸</span> Filter{gewaehlt ? ` · ${gewaehlt} gewählt` : ""}
    </button>
    {#if !merkmaleLeer(merkmale)}
      <Knopf art="still" onclick={() => onwahl({})}>Filter zurücksetzen</Knopf>
      {#if z.darfVerwalten}
        {#if name === null}
          <Knopf art="still" onclick={() => (name = "")}><Zeichen name="stern" /> Als Suche merken</Knopf>
        {:else}
          <form onsubmit={merke}>
            <!-- svelte-ignore a11y_autofocus -->
            <input type="text" bind:value={name} aria-label="Name der gemerkten Suche" placeholder="etwa „Lebende Elfen“" maxlength="60" autofocus />
            <Knopf type="submit" disabled={!name.trim()}>Merken</Knopf>
            <Knopf art="still" onclick={() => (name = null)}>Abbrechen</Knopf>
          </form>
        {/if}
      {/if}
    {/if}
  </div>
  {#if offen}
    <div class="felder">
      {#each filter.felder as f (f.kennung)}
        <Auswahl
          beschriftung={f.name}
          wert={merkmale.felder?.[f.kennung] ?? ""}
          onchange={(e) => setzeFeld(f.kennung, wertVon(e))}
          moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...f.werte.map((w) => ({ wert: w.wert, anzeige: `${w.text} (${w.anzahl})` }))]}
        />
      {/each}
      {#if z.darfVerwalten && (filter.staende.length > 0 || merkmale.stand)}
        <Auswahl
          beschriftung="Stand"
          wert={merkmale.stand ?? ""}
          onchange={(e) => onwahl({ ...merkmale, stand: wertVon(e) || null })}
          moeglichkeiten={[{ wert: "", anzeige: "Alle" }, ...filter.staende.map((s) => ({ wert: s.wert, anzeige: `${s.text} (${s.anzahl})` }))]}
        />
      {/if}
      {#if merkmale.bild != null || (filter.mit_bild > 0 && filter.ohne_bild > 0)}
        <Auswahl
          beschriftung="Bild"
          wert={alsText(merkmale.bild)}
          onchange={(e) => onwahl({ ...merkmale, bild: jaNein(wertVon(e)) })}
          moeglichkeiten={[{ wert: "", anzeige: "Alle" }, { wert: "ja", anzeige: `Mit Bild (${filter.mit_bild})` }, { wert: "nein", anzeige: `Ohne Bild (${filter.ohne_bild})` }]}
        />
      {/if}
      {#if merkmale.datum != null || (filter.mit_datum > 0 && filter.ohne_datum > 0)}
        <Auswahl
          beschriftung="Datum"
          wert={alsText(merkmale.datum)}
          onchange={(e) => onwahl({ ...merkmale, datum: jaNein(wertVon(e)) })}
          moeglichkeiten={[{ wert: "", anzeige: "Alle" }, { wert: "ja", anzeige: `Mit Datum (${filter.mit_datum})` }, { wert: "nein", anzeige: `Ohne Datum (${filter.ohne_datum})` }]}
        />
      {/if}
    </div>
  {/if}
</section>

<style>
  .filter {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .kopf,
  form {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  .auf {
    min-height: var(--ziel);
    padding: 0 var(--abstand-1);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .winkel {
    display: inline-block;
    transition: transform var(--tempo);
  }
  .winkel.offen {
    transform: rotate(90deg);
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10rem, 1fr));
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-2) 0;
  }
  .felder :global(select) {
    width: 100%;
    min-width: 0;
  }
  form input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
</style>
