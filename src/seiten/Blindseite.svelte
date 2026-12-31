<script lang="ts">
  // Blindranking (0.6.24): zufällige Artikel einzeln auf feste Plätze
  // setzen, ohne zu wissen, was noch kommt.
  import { untrack } from "svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import Blindliste from "../ansichten/spiele/Blindliste.svelte";
  import Spielbild from "../ansichten/spiele/Spielbild.svelte";
  import Spielkopf from "../ansichten/spiele/Spielkopf.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import bild from "../design/wiki/spiele/blind.webp";
  import { beginneBlind, beginneBlindMitCode, fehlertext, ladeBlind, loescheBlind, setzeBlind, verwirfBlind, zaehleBlind, type Blindansicht, type Blindgruppe, type Blindkategorie, type Blindliste as Liste } from "../lib/kern";
  import { beiNeuerWelt, tagInWorten } from "../lib/spiele.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();
  const HOECHSTENS = 6;
  let a = $state.raw<Blindansicht | null>(null);
  let kategorien = $state.raw<Blindkategorie[]>([]);
  let fehler = $state<string | null>(null);
  let laeuft = false;
  let nochmal = false;
  let ansage = $state("");

  async function tu(was: () => Promise<Blindansicht>): Promise<boolean> {
    if (laeuft) return false;
    laeuft = true;
    try {
      a = await was();
      fehler = null;
      return true;
    } catch (f) {
      fehler = fehlertext(f);
      return false;
    } finally {
      laeuft = false;
      if (nochmal) {
        nochmal = false;
        void lade();
      }
    }
  }
  const lade = () =>
    tu(async () => {
      const s = await ladeBlind(bereich);
      kategorien = s.kategorien;
      return s;
    });
  $effect(() => {
    void z.schutz;
    untrack(() => void lade());
  });
  // Kommt ein neuer Stand der Welt, während ein Zug läuft, wird danach geladen.
  $effect(() =>
    beiNeuerWelt(() => {
      if (laeuft) nochmal = true;
      else void lade();
    }),
  );

  // ---------- Auswahl ----------
  let gruppen = $state<Blindgruppe[]>([]);
  let anzahl = $state(10);
  let motto = $state("");
  let code = $state("");
  let zahl = $state(0);
  const gleich = (x: Blindgruppe, typ: string, unter: string | null) => x.typ === typ && x.unter === unter;
  const an = (typ: string, unter: string | null) => gruppen.some((g) => gleich(g, typ, unter));
  function schalte(typ: string, unter: string | null) {
    if (an(typ, unter)) gruppen = gruppen.filter((g) => !gleich(g, typ, unter));
    // Die ganze Kategorie umfasst ihre Unter-Kategorien.
    else gruppen = [...gruppen.filter((g) => g.typ !== typ || (unter !== null && g.unter !== null)), { typ, unter }];
  }
  let frage = 0;
  $effect(() => {
    const g = $state.snapshot(gruppen);
    const n = ++frage;
    if (!g.length) {
      zahl = 0;
      return;
    }
    zaehleBlind(bereich, g).then((x) => n === frage && (zahl = x), () => {});
  });
  const reicht = $derived(gruppen.length > 0 && zahl >= anzahl);

  let zeigeNeue = $state("");
  async function beginne() {
    zeigeNeue = "";
    await tu(() => beginneBlind(bereich, $state.snapshot(gruppen), anzahl, motto));
  }
  async function mitCode() {
    zeigeNeue = "";
    if (await tu(() => beginneBlindMitCode(bereich, code.trim()))) code = "";
  }
  async function setze(platz: number) {
    const l = a?.lauf;
    if (!l?.aktuell) return;
    const name = l.aktuell.titel;
    const davor = new Set(a!.listen.map((x) => x.id));
    if (!(await tu(() => setzeBlind(bereich, l.schritt, platz)))) return;
    ansage = a!.lauf?.aktuell ? `${name} liegt auf Platz ${platz + 1}. Als Nächstes: ${a!.lauf.aktuell.titel}.` : "Deine Liste ist fertig.";
    if (!a!.lauf) zeigeNeue = a!.listen.find((x) => !davor.has(x.id))?.id ?? "";
  }
  let abbruch = $state(false);
  let loesche = $state<Liste | null>(null);
  const name = (l: Liste) => l.motto || "Ohne Motto";
  function loescheListe(id: string) {
    loesche = null;
    void tu(() => loescheBlind(bereich, id));
  }
</script>

<div class="seite">
  <Spielkopf {bereich} {bild} titel="Blindranking">
    <p>Setze jeden Artikel sofort auf einen festen Platz. Was noch kommt, siehst du nicht.</p>
  </Spielkopf>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p class="unsichtbar" aria-live="polite">{ansage}</p>

  {#if a?.lauf}
    {@const l = a.lauf}
    <section>
      <div class="oben">
        <h2>{l.motto || "Deine Rangfolge"}</h2>
        <span class="leise">{l.schritt + 1} von {l.plaetze.length}{l.gegen ? `, danach der Vergleich mit ${l.gegen}` : ""}</span>
        <Knopf art="still" onclick={() => (abbruch = true)}>Runde abbrechen</Knopf>
      </div>
      {#if l.aktuell}
        <div class="lauf">
          <div class="aktuell">
            <Spielbild {bereich} kennung={l.aktuell.kennung} />
            <strong>{l.aktuell.titel}</strong>
            <span class="leise klein">Auf welchen Platz?</span>
          </div>
          <ol aria-label="Plätze">
            {#each l.plaetze as p, i (i)}
              <li>
                {#if p}<span class="belegt"><b>{i + 1}</b><span class="klein-bild"><Spielbild {bereich} kennung={p.kennung} /></span><span>{p.titel}</span></span>
                {:else}<button type="button" aria-label={`Auf Platz ${i + 1} setzen`} onclick={() => setze(i)}><b>{i + 1}</b><span class="leise" aria-hidden="true">hierhin</span></button>{/if}
              </li>
            {/each}
          </ol>
        </div>
      {/if}
    </section>
  {:else if a}
    {@const neue = a.listen.find((l) => l.id === zeigeNeue)}
    {#if neue}
      <section>
        <h2>Fertig: {name(neue)}</h2>
        <Blindliste {bereich} l={neue} onloeschen={() => (loesche = neue)} />
      </section>
    {/if}
    <section>
      <h2>Neue Runde</h2>
      <fieldset>
        <legend>Woraus? Eine bis sechs Kategorien oder Unter-Kategorien</legend>
        <div class="kategorien">
          {#each kategorien as k (k.typ)}
            <div class="kategorie">
              <label><input type="checkbox" checked={an(k.typ, null)} disabled={!an(k.typ, null) && gruppen.filter((g) => g.typ !== k.typ).length >= HOECHSTENS} onchange={() => schalte(k.typ, null)} /> <b>{k.name}</b> <span class="leise klein">{k.anzahl}</span></label>
              {#if k.unter.length}
                <details>
                  <summary>Unter-Kategorien{gruppen.some((g) => g.typ === k.typ && g.unter !== null) ? ` (${gruppen.filter((g) => g.typ === k.typ).length} gewählt)` : ""}</summary>
                  {#each k.unter as [u, n] (u)}
                    <label><input type="checkbox" checked={an(k.typ, u)} disabled={!an(k.typ, u) && gruppen.filter((g) => !gleich(g, k.typ, null)).length >= HOECHSTENS} onchange={() => schalte(k.typ, u)} /> {u} <span class="leise klein">{n}</span></label>
                  {/each}
                </details>
              {/if}
            </div>
          {/each}
        </div>
      </fieldset>
      <fieldset>
        <legend>Wie viele Artikel?</legend>
        <div class="reihe">
          {#each [5, 10, 20] as n (n)}<label><input type="radio" name="anzahl" value={n} bind:group={anzahl} /> {n}</label>{/each}
        </div>
      </fieldset>
      <Textfeld beschriftung="Motto, wenn du magst" placeholder="Mit wem würdest du auf Reisen gehen?" maxlength={120} bind:wert={motto} />
      <div class="reihe">
        <Knopf art="haupt" disabled={!reicht} onclick={beginne}>Beginnen</Knopf>
        <span class="leise" aria-live="polite">{!gruppen.length ? "Wähle zuerst eine Kategorie." : reicht ? `${zahl} Artikel zur Auswahl` : `Deine Auswahl hat nur ${zahl} Artikel. Nimm mehr Kategorien dazu oder weniger Artikel.`}</span>
      </div>
      <hr />
      <form class="reihe code" onsubmit={(e) => (e.preventDefault(), code.trim() && mitCode())}>
        <Textfeld beschriftung="Code von jemand anderem" placeholder="BLIND-…" bind:wert={code} />
        <Knopf type="submit" disabled={!code.trim()}>Mit Code beginnen</Knopf>
      </form>
      <p class="leise klein">Mit einem Code ordnest du dieselben Artikel. Die fremde Liste siehst du erst am Ende.</p>
    </section>
    {#if a.listen.some((l) => l !== neue)}
      <section>
        <h2>Deine Listen</h2>
        <p class="leise klein">Sie liegen nur auf diesem PC.</p>
        {#each a.listen.filter((l) => l !== neue) as l (l.id)}
          <details>
            <summary>{name(l)} <span class="leise klein">{l.plaetze.length} Artikel, {tagInWorten(l.tag)}</span></summary>
            <Blindliste {bereich} {l} onloeschen={() => (loesche = l)} />
          </details>
        {/each}
      </section>
    {/if}
  {/if}
</div>

{#if abbruch}
  <Rueckfrage titel="Runde abbrechen?" text="Was du schon gesetzt hast, geht verloren." knopf="Abbrechen" nein="Weiterspielen" gefahr onja={() => ((abbruch = false), tu(() => verwirfBlind(bereich)))} onnein={() => (abbruch = false)} />
{/if}
{#if loesche}
  {@const l = loesche}
  <Rueckfrage titel="Liste löschen?" text={`„${name(l)}“ wird auf diesem PC gelöscht.`} knopf="Löschen" gefahr onja={() => loescheListe(l.id)} onnein={() => (loesche = null)} />
{/if}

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
  p {
    margin: 0;
  }
  .oben,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-4);
  }
  .oben > :global(button) {
    margin-left: auto;
  }
  .code {
    align-items: end;
  }
  .code > :global(label) {
    flex: 1 1 14rem;
  }
  fieldset {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }
  legend {
    margin-bottom: var(--abstand-2);
    padding: 0;
    font-weight: 600;
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: 2.2rem;
    cursor: pointer;
  }
  .kategorien {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 15rem), 1fr));
    align-items: start;
    gap: var(--abstand-2);
  }
  .kategorie {
    padding: var(--abstand-1) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  summary {
    min-height: 2.2rem;
    align-content: center;
    cursor: pointer;
  }
  hr {
    width: 100%;
    margin: 0;
    border: 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  .lauf {
    display: grid;
    grid-template-columns: minmax(10rem, 18rem) 1fr;
    align-items: start;
    gap: var(--abstand-5);
  }
  .aktuell {
    position: sticky;
    top: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: 2px solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
    text-align: center;
    overflow-wrap: anywhere;
  }
  .lauf ol {
    display: grid;
    gap: var(--abstand-1);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .lauf button,
  .belegt {
    display: grid;
    grid-template-columns: 2rem 2.4rem 1fr;
    align-items: center;
    gap: var(--abstand-2);
    box-sizing: border-box;
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
  }
  .lauf button {
    grid-template-columns: 2rem 1fr;
    border: 2px dashed var(--akzent);
    background: none;
    cursor: pointer;
  }
  .lauf button:hover,
  .lauf button:focus-visible {
    border-style: solid;
    background: var(--flaeche-3);
  }
  b {
    font-variant-numeric: tabular-nums;
  }
  @container (max-width: 34rem) {
    section {
      padding: var(--abstand-3);
    }
    .lauf {
      grid-template-columns: 1fr;
      gap: var(--abstand-3);
    }
    .aktuell {
      z-index: 2;
      display: grid;
      grid-template-columns: 5rem 1fr;
      align-items: center;
      column-gap: var(--abstand-3);
    }
    .aktuell > :global(:first-child) {
      grid-row: 1 / 3;
    }
  }
</style>
