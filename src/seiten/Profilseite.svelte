<script lang="ts">
  // Das Profil eines Spielers (0.6.13). Seit 0.6.15 steht das Wichtigste auf
  // einem Blick, der Rest unter „Mehr“. Er richtet es selbst ein, mit Bildern,
  // die ihm die Spielleitung freigibt. Andere sehen nur, was der Kern schickt.
  import { untrack } from "svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Schreibfeld from "../ansichten/bogen/Schreibfeld.svelte";
  import Fenster from "../ansichten/bogen/Fenster.svelte";
  import Figur from "../ansichten/welt/Figur.svelte";
  import Freigabebild from "../ansichten/welt/Freigabebild.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, setzeProfil } from "../lib/kern";
  import { seitenblick } from "../lib/seitenblick.svelte";
  import { friedhofseite, SPIELER } from "../lib/seiten";
  import { alsBloecke, BESONDERS, besondersName, bloeckeVon, spielerwelt as welt } from "../lib/spielerwelt.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { konto }: { konto: string } = $props();
  const z = holeZustand();
  $effect(() => welt.oeffne());
  const s = $derived(welt.von(konto));
  const p = $derived(s?.profil);
  const bloecke = $derived(bloeckeVon(p?.bloecke ?? []));
  let richtet = $state(false);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const REITER = [["profil", "Profil"], ["mehr", "Mehr"]] as const;
  let reiter = $state<"profil" | "mehr">("profil");
  function reitertaste(e: KeyboardEvent) {
    if (e.key !== "ArrowRight" && e.key !== "ArrowLeft") return;
    e.preventDefault();
    reiter = reiter === "profil" ? "mehr" : "profil";
    (e.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-reiter="${reiter}"]`)?.focus();
  }
  const bereich = $derived(z.bereiche?.find((b) => b.art === "welt" && b.id)?.id ?? "");
  $effect(() => {
    for (const b of [p?.bilddatei, p?.banner, p?.seitenbild]) if (b) untrack(() => welt.holeBild(b === p?.bilddatei ? (p?.bildwer ?? "") : "", b));
    for (const a of [p?.bild, p?.hintergrund, ...(p?.angepinnt ?? []), ...(richtet ? (s?.bilderliste ?? []) : [])]) if (a) untrack(() => welt.holeArtikel(a));
  });
  const bildVon = (ziel: string | undefined) => (ziel ? (welt.artikel[ziel]?.bild ?? null) : null);
  /** Bis 0.6.14 kam das Bild oben aus einem Artikel. Wer so eins hat, behält es. */
  const banner = $derived(p?.banner ? welt.bild("", p.banner) : bildVon(p?.hintergrund));
  const seitenbild = $derived(welt.bild("", p?.seitenbild ?? ""));
  const auswahl = (art: string) => (s?.auswahl ?? []).filter((x) => x.art === art);
  const da = (id: string) => bloecke.some((b) => b.id === id && !b.aus);
  /** Wer selbst Anführungszeichen tippt, bekommt sie nicht doppelt. */
  const zitat = $derived((p?.zitat ?? "").trim().replace(/^[„“”"»«]+|[„“”"»«]+$/g, ""));
  async function setze(angaben: Record<string, string>) {
    laeuft = true;
    fehler = null;
    try {
      await setzeProfil(Object.entries(angaben).map(([id, wert]) => ({ id, wert })));
      await welt.lade();
      return true;
    } catch (e) {
      fehler = fehlertext(e);
      return false;
    } finally {
      laeuft = false;
    }
  }
  /** Diese beiden stehen im ersten Reiter immer an derselben Stelle. */
  const VORNE = ["angepinnt", "besondere"];
  function schiebe(id: string, um: number) {
    const hinten = bloecke.filter((x) => !VORNE.includes(x.id)).map((x) => ({ ...x }));
    const i = hinten.findIndex((x) => x.id === id);
    [hinten[i], hinten[i + um]] = [hinten[i + um], hinten[i]];
    void setze({ bloecke: alsBloecke([...bloecke.filter((x) => VORNE.includes(x.id)), ...hinten]) });
  }
  const schalte = (id: string) => setze({ bloecke: alsBloecke(bloecke.map((x) => (x.id === id ? { ...x, aus: !x.aus } : x))) });
  /** Alle, die er auswählen kann: Lebende, und Gefallene unter ihrem Bogen oder ihrer Akte. */
  const figuren = $derived([
    ...(s?.lebende ?? []).map((l) => ({ wert: l.person.bogen, anzeige: l.person.name })),
    ...(s?.graeber ?? []).map((g) => ({ wert: g.bogen || g.id, anzeige: `${g.name} †` })),
  ]);
  const gewaehlt = (i: number) => p?.besondere[i];
  const setzePins = (pins: string[]) => setze({ pin1: pins[0] ?? "", pin2: pins[1] ?? "", pin3: pins[2] ?? "" });
  function setzeBesonderen(i: number, art: string, wer: string) {
    const liste = [0, 1, 2].map((j) => (j === i ? { art, wer } : { art: gewaehlt(j)?.art ?? "", wer: gewaehlt(j)?.person.bogen ?? "" }));
    void setze(Object.fromEntries(liste.flatMap((x, j) => [[`besonders${j + 1}`, x.art], [`besonderer${j + 1}`, x.wer]])));
  }
  let entwurf = $state<Record<number, { art: string; wer: string }>>({});
  const jetzt = (i: number) => entwurf[i] ?? { art: gewaehlt(i)?.art ?? "", wer: gewaehlt(i)?.person.bogen ?? "" };
  function waehle(i: number, neu: { art?: string; wer?: string }) {
    const x = { ...jetzt(i), ...neu };
    entwurf = { ...entwurf, [i]: x };
    if ((x.art && x.wer) || (!x.art && !x.wer)) setzeBesonderen(i, x.art, x.wer);
  }
</script>

<div class="profil" class:mitgrund={!!seitenbild} style:background-image={seitenbild ? `url("${seitenbild}")` : null}>
  {#if welt.fehler ?? (richtet ? null : fehler)}<Hinweis art="fehler">{welt.fehler ?? fehler}</Hinweis>{/if}
  {#if !welt.stand}
    <p class="leise">Das Profil wird geladen …</p>
  {:else if !s || !p}
    <Hinweis art="warnung">Dieses Profil gibt es nicht (mehr).</Hinweis>
  {:else}
    <section class="kopf" class:mitbild={!!banner} style:background-image={banner ? `url("${banner}")` : null}>
      <div class="knoepfe">
        {#if s.mein}<Knopf onclick={() => (richtet = true)}>Profil einrichten</Knopf>{/if}
        <Knopf onclick={() => z.flaeche.zeige(SPIELER)}>Alle Spieler</Knopf>
      </div>
      <div class="fuss">
        <!-- Orden und Erfolge kommen später unter dieses Bild. Bis dahin steht dort nichts. -->
        <span class="bild">{#key `${p.bilddatei} ${p.bild}`}<Figur rund wer={p.bildwer ?? ""} name={s.name} bild={p.bilddatei} artikel={p.bild} />{/key}</span>
        <div class="wer">
          <h1>{s.name}</h1>
          {#if zitat}<blockquote>{zitat}{#if p.aktuell}<cite>{p.aktuell.person.name}</cite>{/if}</blockquote>{/if}
        </div>
      </div>
    </section>

    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div class="reiter" role="tablist" aria-label="Teile des Profils" onkeydown={reitertaste}>
      {#each REITER as [id, titel] (id)}<button type="button" role="tab" data-reiter={id} aria-selected={reiter === id} tabindex={reiter === id ? 0 : -1} onclick={() => (reiter = id)}>{titel}</button>{/each}
    </div>

    {#if reiter === "profil"}
      <div class="vorne">
        {#if da("angepinnt") && p.angepinnt.length}
          <section class="block" aria-label="Angepinnte Artikel">
            <h2>Angepinnte Artikel</h2>
            <div class="reihe">
              {#each p.angepinnt as a (a)}<button type="button" class="karte" onclick={() => seitenblick.zeige(a)}><span class="motiv"><Figur wer="" name={welt.artikel[a]?.titel ?? ""} artikel={a} /></span><strong>{welt.artikel[a]?.titel ?? "Artikel"}</strong></button>{/each}
            </div>
          </section>
        {/if}
        {#if da("besondere") && p.besondere.length}
          <section class="block portraets" aria-label="Besondere Charaktere">
            <h2>Besondere Charaktere</h2>
            <div class="reihe">
              {#each p.besondere as x, i (i)}
                {#snippet karte()}<span class="motiv"><Figur wer={x.person.bogen} name={x.person.name} bild={x.person.bild} artikel={x.artikel} /></span><strong>{x.person.name}</strong><span class="leise">{besondersName(x.art)}</span>{/snippet}
                {#if x.artikel}<button type="button" class="karte" onclick={() => seitenblick.zeige(x.artikel)}>{@render karte()}</button>{:else}<div class="karte">{@render karte()}</div>{/if}
              {/each}
            </div>
          </section>
        {/if}
        {#if !(da("angepinnt") && p.angepinnt.length) && !(da("besondere") && p.besondere.length)}
          <p class="block">{s.mein ? "Hier stehen deine angepinnten Artikel und deine besonderen Charaktere. Beides suchst du unter „Profil einrichten“ aus." : `${s.name} hat hier noch nichts ausgesucht.`}</p>
        {/if}
      </div>
    {:else}
      {#each bloecke.filter((b) => !b.aus) as b (b.id)}
        {#if b.id === "aktuell" && p.aktuell}
          {@const l = p.aktuell}
          <section class="block aktuell" aria-label={b.name}>
            <span class="gross"><Figur wer={l.person.bogen} name={l.person.name} bild={l.person.bild} artikel={l.artikel} /></span>
            <div>
              <p class="leise">Spielt gerade</p>
              <h2>{l.person.name}</h2>
              <p>{[l.person.volk, l.person.klasse, l.person.level ? `Level ${l.person.level}` : ""].filter(Boolean).join(", ")}</p>
              {#if l.artikel}<Knopf onclick={() => seitenblick.zeige(l.artikel)}>Artikel ansehen</Knopf>{/if}
            </div>
          </section>
        {:else if b.id === "notiz" && p.notiz}
          <section class="block" aria-label={b.name}><h2>{b.name}</h2><p class="notiz">{p.notiz}</p></section>
        {:else if b.id === "charaktere"}
          <section class="block" aria-label={b.name}>
            <h2>Charaktere</h2>
            <p>{s.lebende.length === 1 ? "Ein lebender Charakter" : `${s.lebende.length} lebende Charaktere`}, {s.graeber.length === 1 ? "ein Grab" : `${s.graeber.length} Gräber`}.</p>
            <div><Knopf onclick={() => z.flaeche.zeige(friedhofseite(konto))}>Zum Friedhof</Knopf></div>
          </section>
        {/if}
      {/each}
    {/if}

    {#if richtet && s.mein}
      <Fenster titel="Profil einrichten" breit onschliessen={() => (richtet = false)}>
        {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
        <p class="leise">Alle Spieler deiner Welt können dein Profil besuchen. Bögen, Notizen und deine Lesezeiten stehen nicht darin. Was du an Bögen, im Buch, im Blog und hier änderst, sieht die Spielleitung auf ihrer Seite „Spieler“ mit Zeitpunkt, dazu deine Lesezeit in Zahlen, aber nicht, welche Artikel du liest.</p>
        <h2>Bilder</h2>
        <fieldset disabled={laeuft}>
          <legend>Profilbild</legend>
          <div class="bilder">
            <button type="button" class="wahl klein" aria-pressed={!p.bild && !p.bilddatei} onclick={() => setze({ bild: "" })}>Keins</button>
            {#each s.bilderliste as a (a)}
              <button type="button" class="wahl klein" aria-pressed={p.bild === a} aria-label={`Profilbild: ${welt.artikel[a]?.titel ?? "Artikel"}`} onclick={() => setze({ bild: a })}><Freigabebild art="profilbild" artikel={a} /></button>
            {/each}
            {#each auswahl("profilbild") as x (x.id)}
              <button type="button" class="wahl klein" aria-pressed={p.bilddatei === x.bild} aria-label={`Profilbild: ${x.name || "Ohne Namen"}`} title={x.name} onclick={() => setze({ bild: x.id })}><Freigabebild art="profilbild" bild={x.bild} /></button>
            {/each}
          </div>
          <p class="leise">Hier stehen die Bilder deiner eigenen Charaktere von Tafel und Friedhof und alles, was dir die Spielleitung freigibt.</p>
        </fieldset>
        {#each [["hintergrund", "Banner", "banner", p.banner], ["seitenbild", "Hintergrund der Seite", "hintergrund", p.seitenbild]] as const as [id, titel, art, wahl] (id)}
          <fieldset disabled={laeuft}>
            <legend>{titel}</legend>
            <div class="bilder">
              <button type="button" class="wahl" aria-pressed={!wahl && !(art === "banner" && p.hintergrund)} onclick={() => setze({ [id]: "" })}>Keins</button>
              {#if art === "banner" && p.hintergrund}<button type="button" class="wahl" aria-pressed="true" aria-label={`Banner: ${welt.artikel[p.hintergrund]?.titel ?? "Artikel"}`}><Freigabebild {art} artikel={p.hintergrund} /></button>{/if}
              {#each auswahl(art) as x (x.id)}
                <button type="button" class="wahl" aria-pressed={wahl === x.bild} aria-label={`${titel}: ${x.name || "Ohne Namen"}`} title={x.name} onclick={() => setze({ [id]: x.id })}><Freigabebild {art} bild={x.bild} /></button>
              {/each}
            </div>
            {#if art === "banner" && p.hintergrund}<p class="leise">Dein jetziges Banner stammt noch aus einem Artikel. Wählst du ein anderes, steht es hier nicht mehr zur Wahl.</p>{/if}
            {#if !auswahl(art).length}<p class="leise">Die Spielleitung hat hierfür noch nichts für dich freigegeben.</p>{/if}
          </fieldset>
        {/each}
        <h2>Aktueller Charakter und Zitat</h2>
        <Auswahl beschriftung="Diesen Charakter spielst du gerade" bind:wert={() => p.aktuell?.person.bogen ?? "", (v) => void setze({ aktuell: v })} moeglichkeiten={[{ wert: "", anzeige: "Keiner" }, ...s.lebende.map((l) => ({ wert: l.person.bogen, anzeige: l.person.name }))]} />
        <Schreibfeld einzeilig beschriftung="Zitat von ihm" text={p.zitat} onfertig={(t: string) => setze({ zitat: t.trim() })} />
        <h2>Besondere Charaktere</h2>
        <p class="leise">Such dir bis zu drei aus. Gezeigt wird nur das Bild mit dem Namen.</p>
        {#each [0, 1, 2] as i (i)}
          <div class="paar">
            <Auswahl beschriftung={`Platz ${i + 1}`} bind:wert={() => jetzt(i).art, (v) => waehle(i, v ? { art: v } : { art: "", wer: "" })} moeglichkeiten={[{ wert: "", anzeige: "Leer" }, ...BESONDERS.map(([wert, anzeige]) => ({ wert, anzeige }))]} />
            {#if jetzt(i).art}<Auswahl beschriftung="Charakter" bind:wert={() => jetzt(i).wer, (v) => waehle(i, { wer: v })} moeglichkeiten={[{ wert: "", anzeige: "Bitte wählen" }, ...figuren]} />{/if}
          </div>
        {/each}
        <h2>Angepinnte Artikel</h2>
        {#each p.angepinnt as a (a)}<p class="zeile"><span>{welt.artikel[a]?.titel ?? "Artikel"}</span><Knopf art="still" onclick={() => setzePins(p.angepinnt.filter((x) => x !== a))}>Lösen</Knopf></p>{/each}
        {#if p.angepinnt.length < 3 && bereich}<Artikelwahl {bereich} beschriftung="Artikel anpinnen" ohne={p.angepinnt.map((a) => a.split("/")[1])} onwahl={(a) => void setzePins([...p.angepinnt, `${bereich}/${a.kennung}`])} />{/if}
        <h2>Notizblock</h2>
        <Schreibfeld beschriftung="Was andere hier lesen sollen" text={p.notiz} onfertig={(t: string) => setze({ notiz: t.trim() })} />
        <h2>Blöcke</h2>
        <p class="leise">Ausblenden geht bei jedem. Die Reihenfolge gilt für den Reiter „Mehr“.</p>
        {#each bloecke.filter((b) => !VORNE.includes(b.id)) as b, i (b.id)}
          <p class="zeile">
            <span class:aus={b.aus}>{b.name}{b.aus ? " (ausgeblendet)" : ""}</span>
            <Knopf art="still" disabled={laeuft || i === 0} aria-label={`${b.name} nach oben`} onclick={() => schiebe(b.id, -1)}>↑</Knopf>
            <Knopf art="still" disabled={laeuft || i === bloecke.length - VORNE.length - 1} aria-label={`${b.name} nach unten`} onclick={() => schiebe(b.id, 1)}>↓</Knopf>
            <Knopf art="still" disabled={laeuft} onclick={() => schalte(b.id)}>{b.aus ? "Einblenden" : "Ausblenden"}</Knopf>
          </p>
        {/each}
        {#each bloecke.filter((b) => VORNE.includes(b.id)) as b (b.id)}
          <p class="zeile"><span class:aus={b.aus}>{b.name}{b.aus ? " (ausgeblendet)" : ""}</span><Knopf art="still" disabled={laeuft} onclick={() => schalte(b.id)}>{b.aus ? "Einblenden" : "Ausblenden"}</Knopf></p>
        {/each}
        {#snippet fuss()}<Knopf art="haupt" onclick={() => (richtet = false)}>Fertig</Knopf>{/snippet}
      </Fenster>
    {/if}
  {/if}
</div>

<style>
  .profil {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-2);
    border-radius: var(--ecke-1);
    background: center / cover no-repeat;
  }
  /* Oben Name und Zitat. Bei weniger Platz wird zuerst das Banner niedriger. */
  .kopf {
    position: relative;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    box-sizing: border-box;
    border-radius: var(--ecke-1);
    overflow: hidden;
    background: var(--flaeche-1) center / cover;
  }
  .kopf .knoepfe {
    justify-content: flex-end;
    padding: var(--abstand-2);
  }
  .kopf:not(.mitbild) .fuss {
    margin-top: calc(-1 * var(--ziel));
  }
  .fuss {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-4);
    padding: var(--abstand-3) var(--abstand-4);
  }
  .mitbild {
    min-height: clamp(12rem, 30vh, 26rem);
  }
  /* Über einem Bild liegt immer dieselbe dunkle Schicht, damit der Text in jedem Stil lesbar bleibt. */
  .mitbild .fuss {
    padding-top: var(--abstand-5);
    background: linear-gradient(transparent, var(--rolle-schatten) 45%, var(--stern-schatten));
    color: var(--urkunde-papier);
  }
  .mitbild h1 {
    color: var(--urkunde-papier);
  }
  .bild {
    width: 8rem;
    height: 8rem;
    box-sizing: border-box;
    padding: 3px;
    border: 2px solid var(--rand);
    border-radius: 50%;
  }
  .wer {
    flex: 1;
    min-width: 12rem;
  }
  h1,
  h2 {
    margin: 0;
  }
  .block h2 {
    font-size: 1.2rem;
  }
  blockquote {
    margin: var(--abstand-1) 0 0;
    font-style: italic;
    overflow-wrap: anywhere;
  }
  blockquote::before {
    content: "„";
  }
  /* Das Schlusszeichen gehört hinter den Satz, nicht hinter den Namen. */
  blockquote:not(:has(cite))::after,
  cite::before {
    content: "“";
  }
  cite::before {
    margin-right: var(--abstand-2);
    font-style: italic;
  }
  cite {
    font-size: var(--text-klein);
    font-style: normal;
  }
  .reiter {
    display: flex;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-bottom: 3px solid transparent;
    border-radius: var(--ecke-1) var(--ecke-1) 0 0;
    background: var(--flaeche-1);
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .reiter button[aria-selected="true"] {
    border-bottom-color: var(--akzent-text);
  }
  .vorne {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .vorne .block {
    flex: 1;
    grid-template-rows: auto minmax(0, 1fr);
  }
  /* Porträts brauchen Höhe, Artikelbilder eher Breite. */
  .vorne .portraets {
    flex: 1.3;
  }
  .portraets .motiv {
    max-width: 13rem;
    min-height: 8rem;
  }
  .vorne p.block {
    flex: none;
  }
  .vorne .reihe {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    align-items: stretch;
  }
  .vorne .karte {
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  /* Das Bild füllt, was übrig bleibt, statt die Zeile hochzudrücken. */
  .motiv {
    position: relative;
    flex: 1;
    width: 100%;
    max-width: 22rem;
    min-height: 6rem;
  }
  .motiv > :global(.figur) {
    position: absolute;
    inset: 0;
  }
  .knoepfe,
  .paar,
  .bilder,
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
  .zeile {
    margin: 0;
  }
  .zeile > span:first-child {
    flex: 1;
    min-width: 10rem;
  }
  .aus {
    color: var(--text-leise);
  }
  .block {
    display: grid;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  /* Der Hintergrund bleibt zu ahnen, der Text steht trotzdem ruhig. */
  .mitgrund .block {
    background: color-mix(in oklab, var(--flaeche-1) 88%, transparent);
  }
  .aktuell {
    grid-template-columns: minmax(8rem, 16rem) 1fr;
    align-items: center;
    gap: var(--abstand-4);
  }
  .gross {
    aspect-ratio: 3 / 4;
  }
  .karte {
    gap: var(--abstand-1);
    padding: var(--abstand-1);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: center;
  }
  .karte strong {
    max-width: 100%;
    overflow-wrap: anywhere;
  }
  button.karte {
    cursor: pointer;
  }
  .wahl {
    width: 13rem;
    min-height: 4.5rem;
    padding: 2px;
    border: 3px solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .wahl.klein {
    width: 5.5rem;
    height: 5.5rem;
  }
  .wahl[aria-pressed="true"] {
    border-color: var(--akzent-text);
  }
  fieldset {
    margin: 0;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .notiz {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  .block p {
    margin: 0;
  }
  .leise {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
