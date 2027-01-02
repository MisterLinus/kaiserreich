<script lang="ts">
  // „Präsentationen“ unter einem Artikel (0.6.28): von selbst die, deren
  // Folien auf ihn verweisen, dazu von Hand dazugelegte. Gibt es keine,
  // steht hier nichts.
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { fehlertext, ladePraesentationen, ladePraesentationenZu, legePraesentationBei, type Artikelpraesentation, type Praesentation } from "../lib/kern";
  import { lesestand, praesentationsseite, schmuckteil, stosseLesenAn, zurFolie } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung, lesemodus = false, waehlt = $bindable(false) }: { bereich: string; kennung: string; lesemodus?: boolean; waehlt?: boolean } = $props();
  const z = holeZustand();
  const aendern = $derived(z.darfVerwalten && !lesemodus);

  let hier = $state.raw<Artikelpraesentation[]>([]);
  let von = "";
  $effect(() => {
    void lesestand(bereich);
    const ziel = `${bereich}/${kennung}`;
    if (von !== ziel) hier = [];
    von = ziel;
    let aktuell = true;
    Promise.resolve(ladePraesentationenZu(bereich, kennung)).then(
      (l) => aktuell && (hier = l ?? []),
      () => aktuell && (hier = []),
    );
    return () => (aktuell = false);
  });

  let alle = $state.raw<Praesentation[] | null>(null);
  $effect(() => {
    if (!waehlt) return void (alle = null);
    Promise.resolve(ladePraesentationen(bereich)).then(
      (u) => (alle = [...u.ordner.flatMap((o) => o.praesentationen), ...u.ohne_ordner]),
      (f) => ((waehlt = false), z.melde(`Die Präsentationen ließen sich nicht laden: ${fehlertext(f)}`, null, "fehler")),
    );
  });
  const waehlbar = $derived((alle ?? []).filter((p) => !hier.some((h) => h.id === p.id)));

  async function lege(p: { id: string; name: string }, dabei: boolean) {
    const [b, k] = [bereich, kennung];
    const setze = async (an: boolean) => {
      await legePraesentationBei(b, p.id, k, an);
      stosseLesenAn(b);
    };
    waehlt = false;
    try {
      await setze(dabei);
      z.verlauf.merke({ name: dabei ? `„${p.name}“ zum Artikel gelegt` : `„${p.name}“ vom Artikel genommen`, zurueck: () => setze(!dabei), wieder: () => setze(dabei) });
    } catch (f) {
      z.melde(`Das ließ sich nicht ändern: ${fehlertext(f)}`, null, "fehler");
    }
  }

  function oeffne(p: Artikelpraesentation, e: MouseEvent) {
    e.preventDefault();
    if (p.folie !== null) zurFolie[p.id] = p.folie;
    const seite = praesentationsseite(bereich, p.id);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

{#if hier.length}
  <section class="praesentationen" aria-labelledby="praesentationen-titel">
    <span class="trennlinie" style:--bild={`url("${schmuckteil("trennlinie")}")`} aria-hidden="true"></span>
    <h2 id="praesentationen-titel">Präsentationen <span class="leise zahl">{`· ${hier.length}`}</span></h2>
    <ul>
      {#each hier as p (p.id)}
        <li>
          <a class="verweis" href="#{praesentationsseite(bereich, p.id)}" onclick={(e) => oeffne(p, e)} onauxclick={(e) => e.button === 1 && oeffne(p, e)}>{p.name}</a>
          {#if p.folie !== null}<span class="leise klein">ab Folie {p.folie + 1}</span>{/if}
          {#if p.nur_spielleitung && z.darfVerwalten}<span class="leise klein"><Zeichen name="schloss" /> Nicht für alle</span>{/if}
          {#if aendern && p.beigelegt}<Knopf art="still" aria-label={`„${p.name}“ vom Artikel nehmen`} title={p.folie === null ? "Vom Artikel nehmen" : "Nicht mehr von Hand dazulegen. Sie bleibt hier, weil eine Folie auf den Artikel verweist."} onclick={() => void lege(p, false)}><Zeichen name="schliessen" /></Knopf>{/if}
        </li>
      {/each}
    </ul>
    {#if aendern}<Knopf art="still" onclick={() => (waehlt = true)}><Zeichen name="plus" /> Weitere dazulegen …</Knopf>{/if}
  </section>
{/if}

{#if waehlt && alle}
  <div class="hintergrund" use:dialogfokus={() => (waehlt = false)}>
    <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="beilegen-titel">
      <h2 id="beilegen-titel">Präsentation dazulegen</h2>
      <p class="leise">Wer sie hier sieht, richtet sich nach der Freigabe der Präsentation selbst.</p>
      {#if waehlbar.length}
        <ul class="wahl">
          {#each waehlbar as p (p.id)}<li><Knopf art="still" onclick={() => void lege(p, true)}>{p.name}</Knopf>{#if p.nur_spielleitung}<span class="leise klein">Nicht für alle</span>{/if}</li>{/each}
        </ul>
      {:else}<p>{alle.length ? "Alle Präsentationen stehen schon bei diesem Artikel." : "In diesem Wiki gibt es noch keine Präsentationen."}</p>{/if}
      <div class="knoepfe"><Knopf art="still" onclick={() => (waehlt = false)}>Abbrechen</Knopf></div>
    </div>
  </div>
{/if}

<style>
  .trennlinie {
    display: block;
    mask: var(--bild) center / contain no-repeat;
    width: min(20rem, 80%);
    height: 1.4rem;
    margin: var(--abstand-6) auto var(--abstand-3);
    background: var(--text-leise);
  }
  /* Wie „Wird erwähnt in“ gleich darunter. */
  .praesentationen h2 {
    margin: var(--abstand-6) 0 var(--abstand-3);
    padding-bottom: var(--abstand-1);
    font-family: var(--schrift-titel);
    font-size: 1.45em;
    font-weight: 600;
    border-bottom: 2px solid var(--rand);
    box-shadow: 0 1px 0 var(--akzent);
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .verweis {
    color: var(--akzent-text, var(--akzent));
  }
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  .fenster {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    width: min(32rem, 100%);
    max-height: 100%;
    overflow: auto;
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  .fenster h2,
  p {
    margin: 0;
  }
  .wahl {
    max-height: 50vh;
    overflow: auto;
  }
  .knoepfe {
    display: flex;
    justify-content: flex-end;
  }
  .zahl {
    font-family: var(--schrift-text);
    font-size: var(--text-normal);
    font-weight: 400;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
