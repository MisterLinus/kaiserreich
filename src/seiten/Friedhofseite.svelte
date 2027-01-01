<script lang="ts">
  // Der Friedhof eines Spielers (0.6.13): ein Park mit See und Bäumen, darin
  // bis zu zehn Steine je Seite. Ein Stein führt zum Wikiartikel, eine Blume
  // davor zum eingefrorenen Bogen. Die Tafel der Lebenden steht nur auf der
  // ersten Seite.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Park from "../ansichten/welt/Park.svelte";
  import { fehlertext, setzeBlume, type Grabsicht } from "../lib/kern";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { AKTEN, festseite, profilseite } from "../lib/seiten";
  import { spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { konto }: { konto: string } = $props();
  const z = holeZustand();
  $effect(() => welt.oeffne());
  const s = $derived(welt.von(konto));
  let steine = $state.raw<Grabsicht[]>([]);
  const JE_TAFEL = 6;
  let blatt = $state(0);
  const tafeln = $derived(Math.max(1, Math.ceil((s?.lebende.length ?? 0) / JE_TAFEL)));
  const lebende = $derived((s?.lebende ?? []).slice(Math.min(blatt, tafeln - 1) * JE_TAFEL, (Math.min(blatt, tafeln - 1) + 1) * JE_TAFEL));
  let fehler = $state<string | null>(null);
  let legt = false;
  async function blume(g: Grabsicht, an: boolean) {
    if (legt) return;
    legt = true;
    fehler = null;
    try {
      await setzeBlume(g.bogen, an);
      await welt.lade();
      z.melde(an ? `Vor dem Stein von „${g.name}“ liegt eine Blume. Wer sie anklickt, sieht den ganzen Bogen, so wie du ihn damals sahst, auch deine Notizen.` : `Die Blume ist weg. Den Bogen von „${g.name}“ sehen nur noch du und die Spielleitung.`);
    } catch (e) {
      fehler = fehlertext(e);
    }
    legt = false;
  }
  /** Rechtsklick auf das eigene Grab, bei Berührung langes Drücken (0.6.15). */
  function rechts(e: MouseEvent, g: Grabsicht) {
    if (!s?.mein || !g.fassung) return;
    e.preventDefault();
    // Sonst ginge darüber noch das Menü der App auf.
    e.stopPropagation();
    void blume(g, !g.blume);
  }
  const eigene = $derived(s?.mein ? steine.filter((g) => g.fassung) : []);
</script>

<div class="seite">
  {#if welt.fehler ?? fehler}<Hinweis art="fehler">{fehler ?? welt.fehler}</Hinweis>{/if}
  {#if !welt.stand}
    <p class="leise">Der Friedhof wird geladen …</p>
  {:else if !s}
    <Hinweis art="warnung">Diesen Friedhof gibt es nicht (mehr).</Hinweis>
  {:else}
    <header>
      <h1>Friedhof von {s.name}</h1>
      <div class="knoepfe">
        {#if !s.ohne_konto}<Knopf art="still" onclick={() => z.flaeche.zeige(profilseite(konto))}>Zum Profil</Knopf>{/if}
        {#if z.darfRegeln}<Knopf art="still" onclick={() => z.flaeche.zeige(AKTEN)}>Akten pflegen</Knopf>{/if}
      </div>
    </header>
    <Park name={`Friedhof von ${s.name}`} graeber={s.graeber} konto={() => konto} {rechts} onseite={(x) => (steine = x)}>
      {#snippet tafel()}
        <aside class="tafel" aria-label="Tafel der Lebenden">
          <h2>Die Lebenden</h2>
          {#if s.lebende.length}
            <ul>
              {#each lebende as l (l.person.bogen)}
                <li>
                  {#if l.artikel}<button type="button" onclick={() => seitenblick.zeige(l.artikel)}>{l.person.name}</button>{:else}<span>{l.person.name}</span>{/if}
                  <small>{[l.ruhestand ? "Im Ruhestand" : "", l.person.volk, l.person.level ? `Level ${l.person.level}` : ""].filter(Boolean).join(", ")}</small>
                </li>
              {/each}
            </ul>
            {#if tafeln > 1}
              <div class="blaettern"><button type="button" aria-label="Tafel zurückblättern" disabled={blatt <= 0} onclick={() => blatt--}>‹</button><span>{Math.min(blatt, tafeln - 1) + 1} von {tafeln}</span><button type="button" aria-label="Tafel weiterblättern" disabled={blatt >= tafeln - 1} onclick={() => blatt++}>›</button></div>
            {/if}
          {:else}<p>Gerade niemand.</p>{/if}
          <span class="gras" aria-hidden="true"></span>
        </aside>
      {/snippet}
    </Park>
    {#if eigene.length}
      <section class="blumen" aria-label="Blumen legen">
        <h2>Deine Blumen</h2>
        <p class="leise">Eine Blume gibt den eingefrorenen Bogen für alle frei, die deinen Friedhof besuchen. Sie sehen ihn, wie du ihn damals sahst, auch deine Notizen. Hinlegen und wegnehmen geht auch mit einem Rechtsklick auf den Stein, bei Berührung mit langem Drücken.</p>
        <ul>
          {#each eigene as g (g.id)}
            <li><span>{g.name}</span><Knopf art="still" onclick={() => z.flaeche.zeige(festseite(g.bogen, g.fassung, g.datei))}>Bogen ansehen</Knopf><Knopf onclick={() => blume(g, !g.blume)}>{g.blume ? "Blume wegnehmen" : "Blume hinlegen"}</Knopf></li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</div>

<style>
  .seite {
    display: grid;
    gap: var(--abstand-3);
    padding: var(--abstand-4);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  h1,
  h2 {
    margin: 0;
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
  }
  /* Ein weicher Schatten, sonst schwebt der Stein über der Wiese. */
  .tafel::before {
    content: "";
    position: absolute;
    left: 0;
    bottom: -0.7cqw;
    width: 116%;
    height: 1.8cqw;
    background: radial-gradient(closest-side, var(--park-schatten), transparent);
  }
  /* Gemaltes Gras vor dem Fuß (0.6.17): Kein Stein endet mit gerader Kante. */
  .gras {
    position: absolute;
    left: -14%;
    bottom: -0.6cqw;
    width: 128%;
    aspect-ratio: 1000 / 190;
    /* Hinten liegt mehr Licht auf der Wiese als vorn. */
    filter: brightness(0.8);
    background: var(--friedhof-gras) center / 100% 100% no-repeat;
    pointer-events: none;
  }
  .tafel {
    position: absolute;
    left: 0.7cqw;
    bottom: 6%;
    width: 17.6cqw;
    aspect-ratio: 1008 / 1511;
    /* Dach, Pfosten und Beine sind gemalt; beschrieben wird nur das Pergament. */
    padding: 3.4cqw 2.3cqw 3.4cqw;
    box-sizing: border-box;
    z-index: 60;
    background: var(--friedhof-tafel) center / 100% 100% no-repeat;
    color: var(--urkunde-tinte);
    font-family: var(--schrift-titel);
    font-size: max(0.7rem, 1.15cqw);
  }
  .tafel h2 {
    font-size: 1.5cqw;
    text-align: center;
    color: var(--urkunde-tinte);
  }
  .tafel ul,
  .blumen ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .tafel li {
    display: grid;
    padding: 0;
    border-top: 1px solid var(--urkunde-rand);
  }
  .tafel li > * {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  @container (max-width: 56rem) {
    .tafel small {
      display: none;
    }
  }
  .tafel li button {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    text-decoration: underline;
    cursor: pointer;
  }
  .tafel small {
    font-size: max(0.7rem, 0.95cqw);
    color: var(--urkunde-tinte);
  }
  .blaettern {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .blaettern button {
    border: 0;
    background: none;
    color: inherit;
    font-size: 2cqw;
    line-height: 1;
    cursor: pointer;
  }
  .blaettern button:disabled {
    opacity: 0.3;
    cursor: default;
  }
  .blumen li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    padding: var(--abstand-1) 0;
  }
  .blumen li span {
    flex: 1;
    min-width: 8rem;
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
  }
</style>
