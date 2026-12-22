<script lang="ts">
  // „Doppelte Artikel“ (0.4.3): mögliche Paare, die Gegenüberstellung und das
  // Zusammenführen. Von selbst geschieht nichts, und Strg+Z nimmt es ganz
  // zurück, solange die App offen ist.
  import { untrack } from "svelte";
  import Bilddoppel from "../ansichten/Bilddoppel.svelte";
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    dateiUrl,
    fehlertext,
    fuehreZusammen,
    ladeArtikelansicht,
    ladeDoppel,
    nimmZusammenfuehrenZurueck,
    zusammenfuehrenVorschau,
    type Doppelgrund,
    type Doppelpaar,
    type Doppelwahl,
    type Fuehrungsauftrag,
    type Fuehrungsseite,
    type Fuehrungsvorschau,
  } from "../lib/kern";
  import { ladeLeseecke } from "../lib/leseecke.svelte";
  import { aendereWiki, artikelseite, ladeUebersicht, stosseTextAn, wikieinstellungenVon, zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich, kennung = null }: { bereich: string; kennung?: string | null } = $props();
  const z = holeZustand();
  const welt = $derived(z.bereiche.find((b) => b.id === bereich));

  type Wer = { kennung: string; titel: string };
  let paare = $state<Doppelpaar[] | null>(null);
  let links = $state<Wer | null>(null);
  let rechts = $state<Wer | null>(null);
  let schau = $state<Fuehrungsvorschau | null>(null);
  let wahl = $state<Record<string, Doppelwahl>>({});
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  const GRUND: Record<Doppelgrund, string> = { gleicher_name: "gleicher Name", weiterer_name: "steht dort als weiterer Name", aehnlicher_name: "ähnlicher Name" };
  const abgehakt = $derived(wikieinstellungenVon(welt).keine_doppel ?? []);

  async function lade() {
    try {
      paare = await ladeDoppel(bereich);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }
  $effect(() => {
    void bereich;
    untrack(() => void lade());
  });
  // Aus dem Menü eines Artikels steht der schon links.
  $effect(() => {
    const k = kennung;
    if (!k) return;
    Promise.resolve(ladeArtikelansicht(bereich, k)).then(
      (a) => a && (links = { kennung: a.kennung, titel: a.titel }),
      () => {},
    );
  });

  // Die Gegenüberstellung folgt der Auswahl; `nummer` verwirft Überholtes.
  let nummer = 0;
  $effect(() => {
    const [a, b] = [links, rechts];
    const meine = ++nummer;
    schau = null;
    wahl = {};
    if (!a || !b) return;
    fehler = null;
    Promise.resolve(zusammenfuehrenVorschau(bereich, { bleibt: a.kennung, weg: b.kennung, wahl: {} })).then(
      (s) => {
        if (meine !== nummer || !s) return;
        wahl = Object.fromEntries(s.zeilen.map((x) => [x.schluessel, x.vorschlag]));
        schau = s;
      },
      (f) => meine === nummer && (fehler = fehlertext(f)),
    );
  });

  function waehle(p: Doppelpaar) {
    // Der längere Artikel bleibt als Vorschlag.
    const [a, b] = p.b.woerter > p.a.woerter ? [p.b, p.a] : [p.a, p.b];
    links = { kennung: a.kennung, titel: a.titel };
    rechts = { kennung: b.kennung, titel: b.titel };
  }
  function zurListe() {
    links = null;
    rechts = null;
  }

  const schluessel = (p: Doppelpaar) => [p.a.kennung, p.b.kennung].sort().join("+");
  async function keinDoppel(p: Doppelpaar) {
    if (!welt) return;
    const vorher = $state.snapshot(abgehakt) as string[];
    const setze = async (liste: string[]) => {
      fehler = await aendereWiki(welt, { keine_doppel: liste });
      await lade();
    };
    await setze([...vorher, schluessel(p)]);
    if (fehler) return;
    z.verlauf.merke({ name: `„${p.a.titel}“ und „${p.b.titel}“ als kein Doppel abgehakt`, zurueck: () => setze(vorher), wieder: () => setze([...vorher, schluessel(p)]) });
  }

  async function nachher(kennungen: string[]) {
    kennungen.forEach((k) => stosseTextAn(bereich, k));
    await Promise.allSettled([ladeUebersicht(bereich), ladeLeseecke(bereich), lade()]);
  }

  async function fuehre() {
    if (!schau || laeuft) return;
    const auftrag: Fuehrungsauftrag = { bleibt: schau.bleibt.kennung, weg: schau.weg.kennung, wahl: $state.snapshot(wahl) as Record<string, Doppelwahl> };
    const [bleibt, weg] = [schau.bleibt.titel, schau.weg.titel];
    const beide = [auftrag.bleibt, auftrag.weg];
    laeuft = true;
    fehler = null;
    try {
      let nr = await fuehreZusammen(bereich, auftrag);
      z.verlauf.merke({
        name: `„${weg}“ mit „${bleibt}“ zusammengeführt`,
        zurueck: async () => {
          await nimmZusammenfuehrenZurueck(nr);
          await nachher(beide);
        },
        wieder: async () => {
          nr = await fuehreZusammen(bereich, auftrag);
          await nachher(beide);
        },
      });
      z.melde(`„${weg}“ ist in „${bleibt}“ aufgegangen und liegt im Papierkorb. Strg+Z nimmt es zurück.`);
      zurListe();
      await nachher(beide);
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
  }

  const gehe = (k: string, e: MouseEvent) => {
    e.preventDefault();
    const s = artikelseite(bereich, k);
    if (e.ctrlKey || e.button === 1) z.flaeche.oeffne(s);
    else z.flaeche.zeige(s);
  };
</script>

{#snippet wer(s: { kennung: string; titel: string; kategorie: string; unter: string | null; woerter: number })}
  <a href="#{artikelseite(bereich, s.kennung)}" onclick={(e) => gehe(s.kennung, e)} onauxclick={(e) => e.button === 1 && gehe(s.kennung, e)}>{s.titel}</a>
  <span class="leise klein">{s.kategorie}{s.unter ? `, ${s.unter}` : ""} · {s.woerter === 1 ? "1 Wort" : `${zahl(s.woerter)} Wörter`}</span>
{/snippet}

{#snippet spalte(s: Fuehrungsseite, titel: string)}
  <section class="spalte" aria-label={titel}>
    <h3>{titel}</h3>
    <div class="wer">
      {#if s.bild}<img src={dateiUrl(s.bild, 240)} alt="" />{/if}
      <div>
        {@render wer(s)}
        {#if s.nur_spielleitung}<span class="klein geheim">Nicht für alle sichtbar</span>{/if}
      </div>
    </div>
    <p class="auszug">{s.auszug || "Kein Text."}</p>
  </section>
{/snippet}

<div class="doppelseite">
  <header>
    <h2>Doppeltes aufräumen</h2>
    <p class="leise klein">Aus zwei Artikeln wird einer. Alle Verweise, Beziehungen, Stammbäume und Lese-Ordner zeigen danach auf den, der bleibt. Der andere kommt in den Papierkorb.</p>
  </header>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  <div class="auswahl">
    <div class="feld">
      <span class="klein">Dieser bleibt</span>
      {#if links}
        <p class="gewaehlt"><strong>{links.titel}</strong> <Knopf art="still" aria-label="Anderen Artikel wählen, der bleibt" onclick={() => (links = null)}>Ändern</Knopf></p>
      {:else}
        <Artikelwahl {bereich} beschriftung="Artikel, der bleibt" ohne={rechts ? [rechts.kennung] : []} onwahl={(a) => (links = { kennung: a.kennung, titel: a.titel })} />
      {/if}
    </div>
    <Knopf art="neben" disabled={!links || !rechts || laeuft} onclick={() => ([links, rechts] = [rechts, links])}>Tauschen</Knopf>
    <div class="feld">
      <span class="klein">Dieser geht darin auf</span>
      {#if rechts}
        <p class="gewaehlt"><strong>{rechts.titel}</strong> <Knopf art="still" aria-label="Anderen Artikel wählen, der darin aufgeht" onclick={() => (rechts = null)}>Ändern</Knopf></p>
      {:else}
        <Artikelwahl {bereich} beschriftung="Artikel, der darin aufgeht" ohne={links ? [links.kennung] : []} onwahl={(a) => (rechts = { kennung: a.kennung, titel: a.titel })} />
      {/if}
    </div>
  </div>

  {#if schau}
    <div class="gegenueber">
      {@render spalte(schau.bleibt, "Bleibt")}
      {@render spalte(schau.weg, "Geht darin auf")}
    </div>
    {#if schau.hindernis}
      <Hinweis art="warnung">{schau.hindernis}</Hinweis>
    {:else}
      {#each schau.hinweise as h (h)}<Hinweis art="info">{h}</Hinweis>{/each}
      {#if schau.zeilen.length}
        <section aria-label="Unterschiede">
          <h3>Was soll gelten?</h3>
          <ul class="zeilen">
            {#each schau.zeilen as x (x.schluessel)}
              <li>
                <fieldset disabled={laeuft}>
                  <legend>{x.name}</legend>
                  <label class:an={wahl[x.schluessel] === "bleibt"}>
                    <input type="radio" name={x.schluessel} value="bleibt" bind:group={wahl[x.schluessel]} />
                    {#if x.bild_bleibt}<img src={dateiUrl(x.bild_bleibt, 160)} alt="Bild von {schau.bleibt.titel}" />{:else}<span>{x.bleibt || "Leer lassen"}</span>{/if}
                  </label>
                  {#if !x.fest}
                    <label class:an={wahl[x.schluessel] === "weg"}>
                      <input type="radio" name={x.schluessel} value="weg" bind:group={wahl[x.schluessel]} />
                      {#if x.bild_weg}<img src={dateiUrl(x.bild_weg, 160)} alt="Bild von {schau.weg.titel}" />{:else}<span>{x.weg}</span>{/if}
                    </label>
                  {:else}
                    <span class="leise klein">Beim anderen steht {x.bild_weg ? "ein eigenes Bild" : `„${x.weg}“`}. Das kommt nur in den Abschnitt für die Spielleitung.</span>
                  {/if}
                  {#if x.beide}
                    <label class:an={wahl[x.schluessel] === "beide"}>
                      <input type="radio" name={x.schluessel} value="beide" bind:group={wahl[x.schluessel]} />
                      <span>Beides behalten</span>
                    </label>
                  {/if}
                </fieldset>
              </li>
            {/each}
          </ul>
        </section>
      {/if}
      <p class="klein">
        Der Text von „{schau.weg.titel}“ kommt ans Ende unter „Aus dem Artikel …“, zuerst nur für die Spielleitung sichtbar. Dort steht auch, was du oben nicht übernimmst.
        {schau.betroffen === 0 ? "Kein anderer Artikel ändert sich." : schau.betroffen === 1 ? "Ein anderer Artikel zeigt danach auf den neuen." : `${zahl(schau.betroffen)} andere Artikel zeigen danach auf den neuen.`}
      </p>
    {/if}
    <div class="knoepfe">
      {#if !schau.hindernis}<Knopf art="haupt" disabled={laeuft} onclick={fuehre}>{laeuft ? "Führt zusammen …" : "Zusammenführen"}</Knopf>{/if}
      <Knopf art="still" disabled={laeuft} onclick={zurListe}>Abbrechen</Knopf>
    </div>
  {:else if links && rechts && !fehler}
    <p class="leise">Vergleicht …</p>
  {:else if paare}
    <section aria-label="Mögliche Doppel">
      <h3>Mögliche Doppel{paare.length ? ` (${zahl(paare.length)})` : ""}</h3>
      {#if paare.length === 0}
        <p class="leise">Keine gefunden. Oben kannst du trotzdem zwei Artikel wählen.</p>
      {/if}
      <ul class="paare">
        {#each paare as p (schluessel(p))}
          <li>
            <div class="paar">
              <span class="seite">{@render wer(p.a)}</span>
              <span class="seite">{@render wer(p.b)}</span>
              <span class="leise klein">{GRUND[p.grund]}</span>
            </div>
            <span class="knoepfe">
              <Knopf art="neben" aria-label="„{p.a.titel}“ und „{p.b.titel}“ vergleichen" onclick={() => waehle(p)}>Vergleichen</Knopf>
              <Knopf art="still" aria-label="„{p.a.titel}“ und „{p.b.titel}“ sind kein Doppel" onclick={() => keinDoppel(p)}>Kein Doppel</Knopf>
            </span>
          </li>
        {/each}
      </ul>
      {#if abgehakt.length}
        <p class="leise klein">
          {abgehakt.length === 1 ? "Ein Paar ist" : `${zahl(abgehakt.length)} Paare sind`} als kein Doppel abgehakt.
          <Knopf art="still" onclick={async () => welt && ((fehler = await aendereWiki(welt, { keine_doppel: [] })), await lade())}>Wieder zeigen</Knopf>
        </p>
      {/if}
    </section>
  {:else if !fehler}
    <p class="leise">Sucht …</p>
  {/if}

  {#if !links && !rechts}<Bilddoppel {bereich} />{/if}
</div>

<style>
  .doppelseite,
  .doppelseite section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  p,
  h2,
  h3 {
    margin: 0;
  }
  .auswahl {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .feld {
    flex: 1 1 16rem;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .gewaehlt {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .gegenueber {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(18rem, 100%), 1fr));
    gap: var(--abstand-4);
  }
  .spalte {
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .wer {
    display: flex;
    gap: var(--abstand-3);
  }
  .wer > div,
  .seite {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  img {
    width: 6rem;
    height: 6rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  .auszug {
    max-height: 14rem;
    overflow: auto;
    white-space: pre-line;
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .zeilen,
  .paare {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  fieldset {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    margin: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    padding: 0 var(--abstand-1);
    font-weight: 600;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  label.an {
    border-color: var(--akzent);
  }
  .paare li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .paar {
    flex: 1 1 24rem;
    display: grid;
    grid-template-columns: 1fr 1fr 11rem;
    align-items: center;
    gap: var(--abstand-3);
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .geheim {
    color: var(--akzent);
  }
</style>
