<script lang="ts">
  // Ein Kalender zum Durchblättern. Die Jahresansicht zeigt je Jahr alle
  // Monate als kleine Raster und lädt beim Scrollen zehn Jahre nach; ein
  // Klick auf einen Monat öffnet die Monatsansicht mit Wochentagen,
  // Vollmonden, Festen und den Artikeln, die an einem Tag beginnen oder
  // enden. Daneben steht der Artikel des Kalenders. Nichts hier ändert eine
  // Datei.
  import Mondzeichen from "../ansichten/Mondzeichen.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, ladeArtikelansicht, ladeKalenderblatt, ladeWikiuebersicht, liesKalenderdatum, type Ansicht, type Bezug, type Blattjahr, type Blattmonat, type Kalenderblatt, type Termin } from "../lib/kern";
  import { leseVorlieben, merkeVorlieben, monatsfarbe, monatsraster } from "../lib/kalenderansicht";
  import { artikelseite, kalenderansicht, wikieinstellungenVon } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();
  const z = holeZustand();
  const einst = $derived(wikieinstellungenVon(z.bereiche.find((b) => b.id === bereich)));
  /** Zehn Jahre je Schub, wie gewünscht. */
  const SCHUB = 10;

  const vorlieben = $state(leseVorlieben());
  let blatt = $state<Kalenderblatt | null>(null);
  let jahre = $state<Blattjahr[]>([]);
  let fehler = $state<string | null>(null);
  let laedt = $state(false);
  let ende = $state(false);
  let kalender = $state<Bezug[]>([]);
  let artikel = $state<Ansicht | null>(null);
  /** Der offene Monat: Jahr (durchgezählt) und Nummer; null zeigt die Jahresansicht. */
  let monat = $state<{ jahr: number; nummer: number; tag: number | null } | null>(null);
  let monatsblatt = $state<Blattjahr | null>(null);
  let sprung = $state("");
  let fuss = $state<HTMLElement | null>(null);

  const spielleitung = $derived(z.darfVerwalten);
  const monde = $derived(blatt?.monde ?? []);

  async function lade(ab: number | null, anzahl: number) {
    return ladeKalenderblatt(bereich, kennung, ab, anzahl, vorlieben.termine, spielleitung);
  }

  // Neu laden, wenn der Kalender, die Rolle, die Gegenwart oder der Schalter für Ereignisse wechselt.
  $effect(() => {
    void [kennung, spielleitung, vorlieben.termine, einst.gegenwart];
    let aktuell = true;
    fehler = null;
    ende = false;
    lade(null, SCHUB)
      .then((b) => {
        if (!aktuell) return;
        blatt = b;
        jahre = b.jahre;
        if (monat) zeigeMonat(monat.jahr, monat.nummer, monat.tag);
      })
      .catch((f) => aktuell && (fehler = fehlertext(f)));
    return () => (aktuell = false);
  });

  $effect(() => {
    let aktuell = true;
    ladeWikiuebersicht(bereich)
      .then((u) => aktuell && (kalender = u.kalender.filter((k) => spielleitung || !k.nur_spielleitung)))
      .catch(() => {});
    ladeArtikelansicht(bereich, kennung)
      .then((a) => aktuell && (artikel = a))
      .catch(() => aktuell && (artikel = null));
    return () => (aktuell = false);
  });

  async function weiter() {
    if (laedt || ende || !jahre.length) return;
    laedt = true;
    try {
      const b = await lade(jahre[jahre.length - 1].jahr, SCHUB + 1);
      const neu = b.jahre.filter((j) => !jahre.some((x) => x.jahr === j.jahr));
      if (!neu.length) ende = true;
      jahre = [...jahre, ...neu];
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laedt = false;
    }
  }

  async function frueher() {
    if (laedt || !jahre.length) return;
    laedt = true;
    try {
      const b = await lade(jahre[0].jahr, -SCHUB);
      jahre = [...b.jahre.filter((j) => !jahre.some((x) => x.jahr === j.jahr)), ...jahre];
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laedt = false;
    }
  }

  // Am Ende der Liste kommen die nächsten zehn Jahre von selbst.
  $effect(() => {
    if (!fuss || monat || typeof IntersectionObserver === "undefined") return;
    const beobachter = new IntersectionObserver((e) => e.some((x) => x.isIntersecting) && weiter(), { rootMargin: "400px" });
    beobachter.observe(fuss);
    return () => beobachter.disconnect();
  });

  async function zeigeMonat(jahr: number, nummer: number, tag: number | null = null) {
    monat = { jahr, nummer, tag };
    const schon = jahre.find((j) => j.jahr === jahr);
    if (schon) {
      monatsblatt = schon;
      return;
    }
    try {
      monatsblatt = (await lade(jahr, 1)).jahre[0] ?? null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  /** Der Monat vor oder nach dem offenen, über Jahresgrenzen hinweg. */
  async function blaettere(schritt: number) {
    if (!monat || !monatsblatt) return;
    const i = monatsblatt.monate.findIndex((m) => m.nummer === monat!.nummer) + schritt;
    if (i >= 0 && i < monatsblatt.monate.length) return zeigeMonat(monat.jahr, monatsblatt.monate[i].nummer);
    const b = await lade(monat.jahr, schritt > 0 ? 2 : -1).catch(() => null);
    const nachbar = b?.jahre.find((j) => (schritt > 0 ? j.jahr > monat!.jahr : j.jahr < monat!.jahr));
    if (!nachbar?.monate.length) return;
    monatsblatt = nachbar;
    monat = { jahr: nachbar.jahr, nummer: nachbar.monate[schritt > 0 ? 0 : nachbar.monate.length - 1].nummer, tag: null };
  }

  async function springe(e: SubmitEvent) {
    e.preventDefault();
    if (!sprung.trim()) return;
    try {
      const [jahr, nummer, tag] = await liesKalenderdatum(bereich, kennung, sprung);
      await zeigeMonat(jahr, nummer, /\d+\s*\./.test(sprung.trim()) ? tag : null);
    } catch (f) {
      z.melde(fehlertext(f));
    }
  }

  async function heute() {
    if (!blatt?.jahr_heute) return;
    const j = (await lade(blatt.jahr_heute, 1)).jahre[0];
    const m = j?.monate.find((x) => blatt!.heute! >= x.start && blatt!.heute! < x.start + x.tage);
    if (m) await zeigeMonat(j.jahr, m.nummer, blatt.heute! - m.start + 1);
  }

  function setzeVorliebe(teil: Partial<typeof vorlieben>) {
    Object.assign(vorlieben, teil);
    merkeVorlieben({ ...vorlieben });
  }

  function gehe(ziel: string, e: MouseEvent) {
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(ziel);
    else z.flaeche.zeige(ziel);
  }

  const offenerMonat = $derived(monat && monatsblatt ? (monatsblatt.monate.find((m) => m.nummer === monat!.nummer) ?? null) : null);
  const spalten = $derived(Math.max(1, blatt?.wochentage.length ?? 7));
  const istHeute = (m: Blattmonat, tag: number) => blatt?.heute === m.start + tag - 1;
  const amTag = <T extends { tag: number | null }>(liste: T[], tag: number) => liste.filter((x) => x.tag === tag);
  const ohneTag = (m: Blattmonat): Termin[] => m.termine.filter((t) => t.tag === null);
</script>

<div class="kalenderansicht" class:mit-artikel={vorlieben.artikel && artikel}>
  <section class="haupt" aria-label="Kalender">
    <header class="kopf">
      <h1>{blatt?.name ?? artikel?.titel ?? "Kalender"}</h1>
      <div class="werkzeuge">
        {#if kalender.length > 1}
          <label class="feld">
            <span>Kalender</span>
            <select value={kennung} onchange={(e) => z.flaeche.zeige(kalenderansicht(bereich, (e.target as HTMLSelectElement).value))}>
              {#each kalender as k (k.kennung)}
                <option value={k.kennung}>{k.titel}</option>
              {/each}
            </select>
          </label>
        {/if}
        <form class="sprung" onsubmit={springe}>
          <label class="feld">
            <span>Zum Datum springen</span>
            <input bind:value={sprung} placeholder="etwa 3. Demes 788 oder 22.3.1252" />
          </label>
          <Knopf type="submit" art="still">Springen</Knopf>
        </form>
        {#if blatt?.jahr_heute}<Knopf art="still" onclick={heute}>Heute</Knopf>{/if}
        <Schalter beschriftung="Ereignisse zeigen" an={vorlieben.termine} onchange={(an) => setzeVorliebe({ termine: an })} />
        {#if artikel}<Schalter beschriftung="Artikel daneben" an={vorlieben.artikel} onchange={(an) => setzeVorliebe({ artikel: an })} />{/if}
      </div>
      {#if monde.length}
        <p class="legende">
          {#each monde as m (m.name)}
            <span class="mondname"><Mondzeichen name={m.name} farbe={m.farbe} />{m.name}{#if m.nur_spielleitung}<span class="leise"> (nur Spielleitung)</span>{/if}</span>
          {/each}
        </p>
      {/if}
    </header>

    {#if fehler}
      <Hinweis art="fehler">{fehler}</Hinweis>
    {:else if !blatt}
      <p class="leise">Der Kalender wird geladen …</p>
    {:else if monat && offenerMonat && monatsblatt}
      {@const m = offenerMonat}
      <section class="monatsansicht" aria-label={`${m.name} ${monatsblatt.text}`} style:--monat={monatsfarbe(m.farbe, m.nummer)}>
        <div class="monatskopf">
          <Knopf art="still" onclick={() => blaettere(-1)} aria-label="Voriger Monat">‹</Knopf>
          <h2>{m.name} {monatsblatt.text}</h2>
          <Knopf art="still" onclick={() => blaettere(1)} aria-label="Nächster Monat">›</Knopf>
          <Knopf art="neben" onclick={() => ((monat = null), (monatsblatt = null))}>Zur Jahresansicht</Knopf>
        </div>
        {#if monatsblatt.jahresname || monatsblatt.rhythmen.length}
          <p class="jahreszusatz leise">{[monatsblatt.jahresname, ...monatsblatt.rhythmen].filter(Boolean).join(" · ")}</p>
        {/if}
        <div class="raster gross" role="grid" style:--spalten={spalten}>
          {#if blatt.wochentage.length}
            <div class="zeile" role="row">
              {#each blatt.wochentage as w, i (i)}<div class="wochentag" role="columnheader">{w}</div>{/each}
            </div>
          {/if}
          {#each monatsraster(m.tage, m.wochentag, spalten) as zeile, z_ (z_)}
            <div class="zeile" role="row">
              {#each zeile as tag, i (i)}
                {#if tag === null || tag < m.ab_tag}
                  <div class="tag leer" role="gridcell"></div>
                {:else}
                  <div class="tag" role="gridcell" class:heute={istHeute(m, tag)} class:gewaehlt={monat.tag === tag} aria-label={`${tag}. ${m.name}`}>
                    <span class="zahl">{tag}</span>
                    {#each amTag(m.vollmonde, tag) as v (v.mond)}
                      <Mondzeichen name={monde[v.mond].name} farbe={monde[v.mond].farbe} />
                    {/each}
                    {#each amTag(m.jahreszeiten, tag) as j (j.name)}<span class="eintrag jahreszeit">{j.name}</span>{/each}
                    {#each amTag(m.feste, tag) as f (f.name)}<span class="eintrag fest">{f.name}</span>{/each}
                    {#each amTag(m.termine, tag) as t (t.kennung + t.art)}
                      <a class="eintrag termin" href={`#${artikelseite(bereich, t.kennung)}`} onclick={(e) => (e.preventDefault(), gehe(artikelseite(bereich, t.kennung), e))}>
                        <span class="art">{t.art}:</span> {t.titel}{#if t.nur_spielleitung}<span class="leise"> (geheim)</span>{/if}
                      </a>
                    {/each}
                  </div>
                {/if}
              {/each}
            </div>
          {/each}
        </div>
        {#if ohneTag(m).length}
          <h3>In diesem Monat</h3>
          <ul class="ohnetag">
            {#each ohneTag(m) as t (t.kennung + t.art)}
              <li>
                <a href={`#${artikelseite(bereich, t.kennung)}`} onclick={(e) => (e.preventDefault(), gehe(artikelseite(bereich, t.kennung), e))}>{t.titel}</a>
                <span class="leise">{t.art}</span>
              </li>
            {/each}
          </ul>
        {/if}
      </section>
    {:else}
      <div class="jahresansicht">
        {#if blatt.erstes_jahr === null || (jahre[0] && jahre[0].jahr > blatt.erstes_jahr)}
          <Knopf art="still" onclick={frueher}>Frühere Jahre</Knopf>
        {/if}
        {#each jahre as j (j.jahr)}
          <section class="jahr" aria-label={j.text}>
            <h2>
              {j.text}
              {#if j.jahr === blatt.jahr_heute}<span class="marke">Gegenwart</span>{/if}
            </h2>
            {#if j.jahresname || j.rhythmen.length}<p class="jahreszusatz leise">{[j.jahresname, ...j.rhythmen].filter(Boolean).join(" · ")}</p>{/if}
            <div class="monate">
              {#each j.monate as m (m.nummer)}
                <button type="button" class="kleinmonat" style:--monat={monatsfarbe(m.farbe, m.nummer)} onclick={() => zeigeMonat(j.jahr, m.nummer)} aria-label={`${m.name} ${j.text} öffnen`}>
                  <span class="monatsname">{m.name}</span>
                  <span class="raster klein" style:--spalten={spalten} aria-hidden="true">
                    {#each monatsraster(m.tage, m.wochentag, spalten).flat() as tag, i (i)}
                      {@const voll = tag !== null ? amTag(m.vollmonde, tag) : []}
                      <span
                        class="punkt"
                        class:leer={tag === null || tag < m.ab_tag}
                        class:heute={tag !== null && istHeute(m, tag)}
                        class:fest={tag !== null && amTag(m.feste, tag).length > 0}
                        class:termin={tag !== null && amTag(m.termine, tag).length > 0}
                        class:voll={voll.length > 0}
                        style:--mondfarbe={voll.length ? monde[voll[0].mond].farbe || "var(--flaeche-1)" : undefined}
                      ></span>
                    {/each}
                  </span>
                  {#if m.termine.length}<span class="anzahl leise">{m.termine.length} {m.termine.length === 1 ? "Eintrag" : "Einträge"}</span>{/if}
                </button>
              {/each}
            </div>
          </section>
        {/each}
        <div class="fuss" bind:this={fuss}>
          {#if laedt}<span class="leise">Weitere Jahre werden geladen …</span>{:else if !ende}<Knopf art="still" onclick={weiter}>Weitere zehn Jahre</Knopf>{/if}
        </div>
      </div>
    {/if}
  </section>

  {#if vorlieben.artikel && artikel}
    <aside class="artikel" aria-label={`Artikel ${artikel.titel}`}>
      <div class="artikelkopf">
        <h2>{artikel.titel}</h2>
        <Knopf art="still" onclick={(e: MouseEvent) => gehe(artikelseite(bereich, kennung), e)}>Artikel öffnen</Knopf>
      </div>
      <div class="koerper">
        {#each artikel.absaetze.filter((x) => !x.beitrag) as x, i (i)}
          {@html x.html}
        {/each}
      </div>
    </aside>
  {/if}
</div>

<style>
  .kalenderansicht {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--abstand-5);
    align-items: start;
  }
  .kalenderansicht.mit-artikel {
    grid-template-columns: minmax(0, 1fr) minmax(16rem, 24rem);
  }
  @media (width < 60rem) {
    .kalenderansicht.mit-artikel {
      grid-template-columns: minmax(0, 1fr);
    }
  }
  .kopf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin-bottom: var(--abstand-4);
  }
  h1 {
    margin: 0;
    font-size: var(--text-haupttitel);
  }
  .werkzeuge {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .sprung {
    display: flex;
    align-items: end;
    gap: var(--abstand-2);
  }
  .legende {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    margin: 0;
    font-size: var(--text-klein);
  }
  .mondname {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
  }
  .jahr {
    margin-bottom: var(--abstand-5);
  }
  .jahr h2 {
    display: flex;
    align-items: baseline;
    gap: var(--abstand-3);
    margin: 0 0 var(--abstand-1);
    font-size: var(--text-titel);
  }
  .marke {
    font-size: var(--text-klein);
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-1);
    background: var(--akzent);
    color: var(--auf-akzent);
  }
  .jahreszusatz {
    margin: 0 0 var(--abstand-2);
    font-size: var(--text-klein);
  }
  .monate {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
    gap: var(--abstand-3);
  }
  .kleinmonat {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-2);
    font: inherit;
    color: var(--text);
    text-align: left;
    cursor: pointer;
    border: var(--rahmen) solid var(--rand);
    border-top: 0.35rem solid var(--monat);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--monat) 14%, var(--flaeche-1));
  }
  .kleinmonat:hover,
  .kleinmonat:focus-visible {
    border-color: var(--akzent);
  }
  .monatsname {
    font-weight: 600;
  }
  .raster.klein {
    display: grid;
    grid-template-columns: repeat(var(--spalten), 1fr);
    gap: 2px;
  }
  .punkt {
    aspect-ratio: 1;
    border-radius: 2px;
    background: color-mix(in oklab, var(--monat) 45%, var(--flaeche-1));
  }
  .punkt.leer {
    background: transparent;
  }
  .punkt.fest {
    background: var(--monat);
  }
  .punkt.termin {
    box-shadow: inset 0 0 0 1.5px var(--text-leise);
  }
  .punkt.voll {
    border-radius: 50%;
    background: var(--mondfarbe);
    box-shadow: 0 0 0 1px var(--mond-rand);
  }
  .punkt.heute {
    outline: 2px solid var(--akzent);
  }
  .anzahl {
    font-size: var(--text-klein);
  }
  .fuss {
    display: flex;
    justify-content: center;
    padding: var(--abstand-4);
  }
  .monatskopf {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
  }
  .monatskopf h2 {
    margin: 0;
    padding-left: var(--abstand-2);
    border-left: 0.4rem solid var(--monat);
  }
  .raster.gross {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-top: var(--abstand-3);
  }
  .zeile {
    display: grid;
    grid-template-columns: repeat(var(--spalten), minmax(0, 1fr));
    gap: 2px;
  }
  .wochentag {
    padding: var(--abstand-1);
    font-size: var(--text-klein);
    text-align: center;
    color: var(--text-leise);
    overflow-wrap: anywhere;
  }
  .tag {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    min-height: 4.5rem;
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: color-mix(in oklab, var(--monat) 10%, var(--flaeche-1));
    font-size: var(--text-klein);
    overflow: hidden;
  }
  .tag.leer {
    background: transparent;
    border-color: transparent;
  }
  .tag.heute {
    outline: 2px solid var(--akzent);
  }
  .tag.gewaehlt {
    box-shadow: inset 0 0 0 2px var(--monat);
  }
  .zahl {
    font-weight: 600;
  }
  .eintrag {
    display: block;
    max-width: 100%;
    overflow-wrap: anywhere;
    line-height: 1.25;
  }
  .fest {
    font-style: italic;
  }
  .jahreszeit {
    color: var(--text-leise);
  }
  .termin .art {
    color: var(--text-leise);
  }
  .ohnetag {
    padding-left: var(--abstand-4);
  }
  .artikel {
    position: sticky;
    top: var(--abstand-3);
    max-height: calc(100vh - 8rem);
    overflow: auto;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  .artikelkopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .artikelkopf h2 {
    margin: 0;
    font-size: var(--text-gross);
  }
</style>
