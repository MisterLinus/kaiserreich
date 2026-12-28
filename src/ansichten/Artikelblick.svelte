<script lang="ts">
  // Ein Wikiartikel rechts neben dem Bogen oder dem Regelbuch (0.6.5), nur
  // zum Lesen. Verweise darin öffnen sich im selben Feld, damit links alles
  // stehen bleibt. Der Kern gibt nur heraus, was der Betrachter sehen darf.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import { bogenordner } from "../lib/bogenordner.svelte";
  import { dateiUrl, fehlertext, ladeArtikelansicht, oeffneAdresse, type Ansicht } from "../lib/kern";
  import { seitenblick, zerlegeZiel } from "../lib/seitenblick.svelte";
  import { leseBogenseite } from "../lib/seiten";
  import { artikelseite, lesestand } from "../lib/wiki.svelte";
  import { zuCharakter } from "../lib/zucharakter.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const [bereich, kennung] = $derived(zerlegeZiel(seitenblick.ziel ?? "/"));
  let a = $state.raw<Ansicht | null>(null);
  let fehler = $state<string | null>(null);
  let rolle = $state<HTMLElement>();
  let gezeigt = "";
  $effect(() => {
    void lesestand(bereich);
    let gilt = true;
    const ziel = `${bereich}/${kennung}`;
    ladeArtikelansicht(bereich, kennung).then(
      (x) => {
        if (!gilt) return;
        a = x;
        fehler = null;
        if (gezeigt !== ziel) rolle?.scrollTo?.(0, 0);
        gezeigt = ziel;
      },
      (e) => gilt && ((a = null), (fehler = fehlertext(e))),
    );
    return () => (gilt = false);
  });
  const bogen = $derived(leseBogenseite(z.flaeche.aktiveSeite)?.id);
  function klick(e: MouseEvent) {
    const link = (e.target as HTMLElement).closest?.("a");
    if (!link) return;
    e.preventDefault();
    if (link.dataset.artikel) {
      if (!link.classList.contains("fehlt") && !link.classList.contains("im-papierkorb")) seitenblick.zeige(`${bereich}/${link.dataset.artikel}`);
    } else if (link.dataset.extern) oeffneAdresse(link.getAttribute("href") ?? "").catch((f) => z.melde(fehlertext(f), null, "fehler"));
  }
</script>

<aside aria-label="Wikiartikel" data-welt={bereich}>
  <header>
    <Knopf art="still" disabled={!seitenblick.kannZurueck} aria-label="Zum vorigen Artikel" title="Zum vorigen Artikel" onclick={() => seitenblick.zurueck()}><Zeichen name="links" /></Knopf>
    <span class="platz"></span>
    {#if a}
      <Knopf onclick={() => zuCharakter.frage(bereich, [{ kennung: a!.kennung, titel: a!.titel }], bogen)}><Zeichen name="nadel" /> Anpinnen</Knopf>
      <Knopf onclick={() => z.flaeche.zeige(artikelseite(bereich, a!.kennung))}>Im Wiki öffnen</Knopf>
    {/if}
    <Knopf art="still" aria-label="Artikel schließen" title="Schließen" onclick={() => seitenblick.schliesse()}><Zeichen name="schliessen" /></Knopf>
  </header>
  <div class="rolle" bind:this={rolle}>
    {#if fehler}<Hinweis art="warnung">{fehler}</Hinweis>
    {:else if !a}<p class="leise">Lädt …</p>
    {:else}
      <h2>{a.titel}</h2>
      <p class="leise klein">{[a.kategorie, a.unter].filter(Boolean).join(" › ")}{#if a.verschlossen}{" · "}noch kein Spieler sieht ihn{/if}</p>
      {#if a.bild}<img src={dateiUrl(a.bild, 640)} alt="" />{/if}
      {#if a.felder.some((f) => f.werte.length)}
        <dl>
          {#each a.felder.filter((f) => f.werte.length) as f (f.kennung)}
            <div><dt>{f.name}</dt><dd>{#each f.werte as w, i (i)}{i ? ", " : ""}{#if w.verweis}<button type="button" onclick={() => seitenblick.zeige(`${bereich}/${w.verweis!.kennung}`)}>{w.text}</button>{:else}{w.text}{/if}{#if w.rolle}{" "}({w.rolle}){/if}{/each}</dd></div>
          {/each}
        </dl>
      {/if}
      <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
      <div class="text" onclick={klick}>
        {#each a.absaetze as x, i (x.id ?? i)}
          <div class:geheim={x.nur_spielleitung} title={x.nur_spielleitung ? "Nur für die Spielleitung" : undefined}>
            {#if x.liste}<p class="leise">Hier steht im Wiki eine Liste. Öffne den Artikel dort, um sie zu sehen.</p>{:else}{@html x.html}{/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex: 0 0 clamp(20rem, 32vw, 42rem);
    flex-direction: column;
    min-width: 0;
    border-left: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--abstand-1);
    padding: var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .platz {
    flex: 1;
  }
  .rolle {
    flex: 1;
    padding: var(--abstand-4);
    overflow-y: auto;
    overflow-wrap: anywhere;
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  img {
    max-width: 100%;
    max-height: 18rem;
    border-radius: var(--ecke-1);
  }
  dl > div {
    display: flex;
    gap: var(--abstand-2);
  }
  dt {
    min-width: 7rem;
    color: var(--text-leise);
  }
  dd {
    margin: 0;
  }
  dd button {
    padding: 0;
    border: 0;
    background: none;
    color: var(--akzent-text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .text {
    line-height: 1.6;
  }
  .text :global(:is(p, ul, ol, table, blockquote)) {
    margin: 0 0 var(--abstand-3);
  }
  .text :global(a) {
    color: var(--akzent-text);
  }
  .text :global(img) {
    max-width: 100%;
  }
  .geheim {
    padding-left: var(--abstand-2);
    border-left: 3px solid var(--akzent);
  }
  @media (max-width: 60rem) {
    aside {
      flex-basis: 50%;
    }
  }
</style>
