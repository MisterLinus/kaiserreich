<script lang="ts">
  // Der Friedhof eines Spielers (0.6.13): ein Park mit See und Bäumen, darin
  // bis zu zehn Steine je Seite. Ein Stein führt zum Wikiartikel, eine Blume
  // davor zum eingefrorenen Bogen. Die Tafel der Lebenden steht nur auf der
  // ersten Seite.
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import Sonderstein from "../ansichten/welt/Sonderstein.svelte";
  import { fehlertext, setzeBlume, type Grabsicht } from "../lib/kern";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { AKTEN, festseite, gedenkseite, profilseite } from "../lib/seiten";
  import { aufSeite, platzVon, seitenzahl, spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { konto }: { konto: string } = $props();
  const z = holeZustand();
  $effect(() => welt.oeffne());
  const s = $derived(welt.von(konto));
  let gewaehlt = $state(1);
  const seiten = $derived(s ? seitenzahl(s) : 1);
  const seite = $derived(Math.min(gewaehlt, seiten));
  const steine = $derived(s ? aufSeite(s, seite) : []);
  const JE_TAFEL = 6;
  let tafel = $state(0);
  const tafeln = $derived(Math.max(1, Math.ceil((s?.lebende.length ?? 0) / JE_TAFEL)));
  const lebende = $derived((s?.lebende ?? []).slice(Math.min(tafel, tafeln - 1) * JE_TAFEL, (Math.min(tafel, tafeln - 1) + 1) * JE_TAFEL));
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
    <div class="rollt">
      <section class="park" aria-label={`Friedhof von ${s.name}, Seite ${seite} von ${seiten}`}>
        {#if seite === 1}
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
                <div class="blaettern"><button type="button" aria-label="Tafel zurückblättern" disabled={tafel <= 0} onclick={() => tafel--}>‹</button><span>{Math.min(tafel, tafeln - 1) + 1} von {tafeln}</span><button type="button" aria-label="Tafel weiterblättern" disabled={tafel >= tafeln - 1} onclick={() => tafel++}>›</button></div>
              {/if}
            {:else}<p>Gerade niemand.</p>{/if}
            <span class="gras" aria-hidden="true"></span>
          </aside>
        {/if}
        {#each steine as g (g.id)}
          {@const p = platzVon(g.nr)}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div class="grab" oncontextmenu={(e) => rechts(e, g)} class:besonders={g.besonders} class:eigen={!!g.gedenken} style:left={`${p.x}%`} style:top={`${p.y}%`} style:--gross={p.gross} style:--licht={1.75 - p.gross} style:z-index={Math.round(p.y)}>
            {#snippet stein()}
              <span class="oval"><Figur rund wer={g.bogen || g.id} name={g.name} bild={g.bild} artikel={g.artikel} /></span>
              <span class="name" class:lang={g.name.length > 16}>{g.name}</span>
              {#if g.todestag}<span class="tag">† {g.todestag}</span>{/if}
            {/snippet}
            {#if g.gedenken}<button type="button" class="sonder" aria-label={`${g.name}: Gedenkseite öffnen`} title={g.gedenken.frei ? undefined : "Noch nicht freigegeben, nur du siehst diesen Stein"} onclick={() => z.flaeche.zeige(gedenkseite(konto, g.id))}><Sonderstein {g} d={g.gedenken} /></button>
            {:else if g.artikel}<button type="button" class="stein" aria-label={`${g.name}: Artikel öffnen`} onclick={() => seitenblick.zeige(g.artikel)}>{@render stein()}</button>{:else}<div class="stein">{@render stein()}</div>{/if}
            <span class="gras" aria-hidden="true"></span>
            {#if g.blume && (g.datei || g.fassung)}
              <button type="button" class="blume" aria-label={`Den Bogen von ${g.name} ansehen`} title="Den Bogen ansehen" onclick={() => z.flaeche.zeige(festseite(g.bogen, g.fassung, g.datei))}></button>
            {/if}
          </div>
        {/each}
        {#if !s.graeber.length}<p class="leer">Hier liegt noch niemand.</p>{/if}
        {#if seite > 1}<button type="button" class="pfeil links" aria-label="Vorige Seite" onclick={() => (gewaehlt = seite - 1)}>‹</button>{/if}
        {#if seite < seiten}<button type="button" class="pfeil rechts" aria-label="Nächste Seite" onclick={() => (gewaehlt = seite + 1)}>›</button>{/if}
      </section>
    </div>
    {#if seiten > 1}<p class="leise mitte">Seite {seite} von {seiten}</p>{/if}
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
  .rollt {
    overflow-x: auto;
  }
  .park {
    position: relative;
    /* Die Reihenfolge der Steine gilt nur im Park, nicht für Fenster darüber. */
    isolation: isolate;
    /* Der ganze Park passt ins Fenster, ohne dass unten Steine fehlen. */
    width: min(100%, (100vh - 19rem) * 16 / 9);
    min-width: 46rem;
    margin-inline: auto;
    aspect-ratio: 16 / 9;
    border-radius: var(--ecke-1);
    overflow: hidden;
    box-shadow: var(--schatten-2);
    container-type: inline-size;
    background: var(--friedhof-park) center / cover;
  }
  .grab {
    position: absolute;
    transform: translate(-50%, -100%) scale(var(--gross));
    transform-origin: 50% 100%;
    width: 11.5cqw;
  }
  /* Ein weicher Schatten, sonst schwebt der Stein über der Wiese. */
  .grab::before,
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
    filter: brightness(var(--licht, 0.8));
    background: var(--friedhof-gras) center / 100% 100% no-repeat;
    pointer-events: none;
  }
  .grab:nth-child(even) .gras {
    transform: scaleX(-1);
  }
  .eigen {
    width: 15cqw;
  }
  .sonder {
    position: relative;
    display: block;
    width: 100%;
    padding: 0;
    border: 0;
    background: none;
    cursor: pointer;
  }
  .sonder:hover,
  .sonder:focus-visible {
    outline: none;
    filter: brightness(1.08) drop-shadow(0 0 0.5cqw var(--rolle-gold));
  }
  .stein {
    position: relative;
    box-sizing: border-box;
    width: 100%;
    aspect-ratio: 993 / 1517;
    display: grid;
    justify-items: center;
    align-content: start;
    gap: 0.3cqw;
    padding: 1.2cqw 0.9cqw 0;
    border: 0;
    background: var(--friedhof-stein) center / 100% 100% no-repeat;
    color: var(--park-schrift);
    font-family: var(--schrift-titel);
    text-align: center;
  }
  button.stein {
    cursor: pointer;
  }
  button.stein:hover,
  button.stein:focus-visible {
    outline: none;
    filter: brightness(1.08) drop-shadow(0 0 0.4cqw var(--park-glanz));
  }
  .besonders .stein {
    filter: drop-shadow(0 0 0.5cqw var(--rolle-gold));
  }
  /* Die runde Vertiefung im Stein. */
  .oval {
    width: 4.7cqw;
    height: 4.7cqw;
    margin: 0.65cqw 0 0.9cqw;
  }
  .oval :global(.figur) {
    background: transparent;
    color: var(--park-schrift);
  }
  .name {
    font-size: 1.65cqw;
    font-weight: 600;
    line-height: 1.15;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  .name.lang {
    font-size: 1.4cqw;
  }
  .tag {
    font-size: max(0.7rem, 1.35cqw);
    line-height: 1.2;
  }
  .blume {
    position: absolute;
    /* Rechts am Fuß, damit sie weder Namen noch Datum verdeckt. */
    left: 82%;
    bottom: -0.9cqw;
    width: 4.2cqw;
    aspect-ratio: 1055 / 1223;
    padding: 0;
    border: 0;
    background: var(--friedhof-blume) center / contain no-repeat;
    transform-origin: 50% 100%;
    cursor: pointer;
  }
  .blume:hover,
  .blume:focus-visible {
    transform: scale(1.15);
    outline: none;
    filter: drop-shadow(0 0 0.5cqw var(--park-glanz));
  }
  p.mitte {
    text-align: center;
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
  /* Im kleinen Fenster reicht das Pergament nur für die Namen. */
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
  .blaettern button,
  .pfeil {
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
  .pfeil {
    position: absolute;
    top: 45%;
    z-index: 200;
    width: 4cqw;
    height: 6cqw;
    font-size: 4.5cqw;
    border-radius: var(--ecke-1);
    background: var(--urkunde-papier);
    color: var(--urkunde-tinte);
  }
  .links {
    left: 0.4cqw;
    top: 12%;
  }
  .rechts {
    right: 0.4cqw;
  }
  .leer {
    position: absolute;
    left: 50%;
    top: 68%;
    transform: translateX(-50%);
    color: var(--park-schrift);
    font-family: var(--schrift-titel);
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
