<script lang="ts">
  // Wiki-Wettlauf (0.6.25): nur über Verweise im Text vom Start zum Ziel.
  // Gezeigt wird die Fassung für alle, auch der Spielleitung.
  import { onMount, tick, untrack } from "svelte";
  import Andere from "../ansichten/spiele/Andere.svelte";
  import Artikelverweis from "../ansichten/spiele/Artikelverweis.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { ladeWettlauf, laufeWeiter, type Laufschritt, type Laufseite } from "../lib/kern";
  import { medienbilder } from "../lib/medienbilder";
  import { SPIELBILD, tagInWorten, Tagesspiel } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const t = untrack(() => new Tagesspiel<Laufseite>(bereich, () => ladeWettlauf(bereich)));
  $effect(() => {
    void z.schutz;
    untrack(() => t.lade());
  });
  onMount(() => t.wache());

  const s = $derived(t.seite?.spiel);
  let meldung = $state<string | null>(null);
  let fragt = $state(false);
  let titel = $state<HTMLElement>();

  async function laufe(schritt: Laufschritt) {
    if (!t.seite || t.laeuft || !s) return;
    const { tag } = t.seite;
    fragt = false;
    meldung = await t.zug(() => laufeWeiter(bereich, tag, s.stufen, schritt));
    await tick();
    // Wie beim Öffnen eines Artikels beginnt das Lesen oben.
    titel?.focus({ preventScroll: true });
    titel?.scrollIntoView?.({ block: "nearest" });
  }
  /** Im Spiel führt nur weiter, was der Kern als Verweis kennt. */
  function klick(e: MouseEvent) {
    const link = (e.target as HTMLElement).closest?.("a");
    if (!link) return;
    e.preventDefault();
    if (e.button === 0 && link.dataset.artikel) void laufe({ zu: link.dataset.artikel });
  }
  const stufen = (n: number) => `${n} ${n === 1 ? "Stufe" : "Stufen"}`;
</script>

<div class="seite">
  <Spielkopf {bereich} bild={SPIELBILD.wettlauf} titel="Wiki-Wettlauf" liste="wettlauf">
    {#if t.seite}<p>{tagInWorten(t.seite.tag)}</p>{/if}
    <p>Vom Start zum Ziel, nur über die Verweise im Text.</p>
  </Spielkopf>
  {#if t.fehler}<Hinweis art="fehler">{t.fehler}</Hinweis>{/if}
  {#if meldung}<Hinweis art="warnung">{meldung}</Hinweis>{/if}

  {#if s?.lage === "fehlt"}
    <Hinweis>Für heute ist kein Weg da. Er kommt mit dem nächsten Abgleich.</Hinweis>
  {:else if s && !s.start}
    <section><p class="ausgang">Du hast heute schon gespielt: {s.punkte} {s.punkte === 1 ? "Punkt" : "Punkte"}. Der Weg ist inzwischen nicht mehr für alle da.</p></section>
  {:else if s}
    <section class="auftrag">
      <p><span class="leise">Start</span><strong>{s.start!.titel}</strong></p>
      <p><span class="leise">Ziel</span><strong>{s.ziel!.titel}</strong></p>
      <p class="anfang">{t.seite!.zielanfang}</p>
    </section>

    {#if s.lage === "fertig"}
      <section>
        <p class="ausgang">
          {#if s.geloest}Am Ziel nach {stufen(s.stufen)}! Das gibt {s.punkte} {s.punkte === 1 ? "Punkt" : "Punkte"}.{:else if s.aufgegeben}Aufgegeben nach {stufen(s.stufen)}. Morgen gibt es einen neuen Weg.{:else}Nach {s.hoechstens} Stufen ist Schluss. Morgen gibt es einen neuen Weg.{/if}
        </p>
        <div class="wege">
          <div>
            <h3>Dein Weg: {stufen(s.stufen)}</h3>
            <ol start="0">
              <li><Artikelverweis {bereich} kennung={s.start!.kennung} titel={s.start!.titel} /></li>
              {#each s.weg as w, i (i)}
                <li>{#if !w.artikel}<span class="leise">zurück</span>{:else if w.artikel.kennung}<Artikelverweis {bereich} kennung={w.artikel.kennung} titel={w.artikel.titel} />{:else}{w.artikel.titel}{/if}</li>
              {/each}
            </ol>
          </div>
          {#if s.kuerzester.length}
            <div>
              <h3>Ein kürzester Weg: {stufen(s.kuerzester.length - 1)}</h3>
              <ol start="0">{#each s.kuerzester as w (w.kennung)}<li><Artikelverweis {bereich} kennung={w.kennung} titel={w.titel} /></li>{/each}</ol>
            </div>
          {/if}
        </div>
        <Andere andere={t.andere?.wettlauf ?? (t.andere ? [] : null)} ohneServer={t.ohneServer} wort={(x) => (x.geloest ? `am Ziel, ${x.punkte} ${x.punkte === 1 ? "Punkt" : "Punkte"}` : "nicht am Ziel")} />
      </section>
    {:else if s.hier}
      <section>
        <div class="leiste">
          <strong aria-live="polite">{stufen(s.stufen)}</strong>
          <Knopf disabled={!s.zurueck} onclick={() => laufe("zurueck")}>Zurück (zählt als Stufe)</Knopf>
          {#if fragt}
            <span>Wirklich aufgeben?</span>
            <Knopf art="gefahr" onclick={() => laufe("aufgeben")}>Ja, aufgeben</Knopf>
            <Knopf onclick={() => (fragt = false)}>Weiterspielen</Knopf>
          {:else}
            <Knopf art="still" onclick={() => (fragt = true)}>Aufgeben</Knopf>
          {/if}
        </div>
        <h2 bind:this={titel} tabindex="-1">{s.hier.titel}</h2>
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="artikel" onclick={klick} onauxclick={klick} use:medienbilder={t.seite!.text}>
          {#each t.seite!.text as absatz, i (`${s.stufen}-${i}`)}{@html absatz}{:else}<p class="leise">Dieser Artikel hat keinen Text. Geh zurück.</p>{/each}
        </div>
      </section>
      {#if s.weg.length}
        <p class="leise klein">Bisher: {s.start!.titel}{#each s.weg as w, i (i)}{" → "}{w.artikel?.titel ?? "zurück"}{/each}</p>
      {/if}
    {/if}
    <p class="leise klein mitte">Der kürzeste Weg bringt 10 Punkte, jede Stufe mehr kostet einen, das Ziel bringt immer mindestens einen. Alle sehen hier denselben Text und dieselben Verweise.</p>
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    container-type: inline-size;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-1);
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: var(--text-normal);
  }
  /* Überschrift und Text stehen mittig, rechts bleibt nichts einseitig leer (0.6.26). */
  h2,
  .artikel {
    width: min(100%, 46rem);
    margin-inline: auto;
  }
  h2:focus {
    outline: none;
  }
  .mitte,
  .ausgang {
    text-align: center;
  }
  .ausgang {
    font-size: var(--text-gross);
  }
  .auftrag {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--abstand-3) var(--abstand-5);
  }
  .auftrag p:not(.anfang) {
    display: flex;
    flex-direction: column;
    overflow-wrap: anywhere;
  }
  .auftrag strong {
    font-family: var(--schrift-titel);
    font-size: var(--text-gross);
  }
  .anfang {
    grid-column: 1 / -1;
  }
  .leiste {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
  }
  .artikel {
    box-sizing: border-box;
    line-height: 1.6;
    overflow-wrap: anywhere;
  }
  .artikel > :global(* + *) {
    margin-block-start: 0.8em;
  }
  .artikel :global(a) {
    color: var(--akzent-text);
    text-decoration: underline;
  }
  .artikel :global(img) {
    max-width: 100%;
    height: auto;
  }
  .wege {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: var(--abstand-5);
  }
  ol {
    margin: 0;
    padding-left: 1.6rem;
  }
  li {
    padding: var(--abstand-1) 0;
    overflow-wrap: anywhere;
  }
  @container (max-width: 34rem) {
    section {
      padding: var(--abstand-3);
    }
  }
</style>
