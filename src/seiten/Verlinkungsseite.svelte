<script lang="ts">
  // „Verlinkung“: der Prüflauf über das ganze Wiki, die Ausnahmen, die
  // Umschreibliste und die Schlagworte aller Artikel. Der Prüflauf listet
  // jede Nennung eines Artikelnamens, die noch kein Verweis ist, nach Namen
  // gruppiert. Verlinkt wird nur, was man anhakt und bestätigt; Strg+Z nimmt
  // es zurück.
  import Artikelwahl from "../ansichten/Artikelwahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Zeichen from "../design/Zeichen.svelte";
  import {
    entlinke,
    erzeugeSchlagworte,
    fehlertext,
    ladeUnverlinkte,
    ladeVerlinkung,
    speichereVerlinkung,
    verlinke,
    type Erwaehnungen,
    type Kurz,
    type Setzung,
    type Verlinkung,
  } from "../lib/kern";
  import { artikelseite, zahl } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  let fehler = $state<string | null>(null);

  // ---------- Ausnahmen und Umschreibliste ----------

  let verlinkung = $state<Verlinkung | null>(null);
  let neueAusnahme = $state("");
  let neuerName = $state("");
  let neuesZiel = $state<Kurz | null>(null);

  $effect(() => {
    ladeVerlinkung(bereich).then(
      (v) => (verlinkung = v),
      (f) => (fehler = fehlertext(f)),
    );
  });

  async function speichere(neu: Verlinkung) {
    try {
      const { titel: _, ...ohne } = neu;
      verlinkung = await speichereVerlinkung(bereich, ohne);
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  function ausnahmeDazu(name: string) {
    const n = name.trim();
    if (!verlinkung || !n) return Promise.resolve();
    return speichere({ ...verlinkung, ausnahmen: [...(verlinkung.ausnahmen ?? []), n] });
  }

  async function legeAusnahmeAn(e: SubmitEvent) {
    e.preventDefault();
    await ausnahmeDazu(neueAusnahme);
    neueAusnahme = "";
  }

  function umleitungDazu(e: SubmitEvent) {
    e.preventDefault();
    if (!verlinkung || !neuerName.trim() || !neuesZiel) return;
    void speichere({ ...verlinkung, umleitung: [...(verlinkung.umleitung ?? []), { name: neuerName.trim(), ziel: neuesZiel.kennung }] });
    neuerName = "";
    neuesZiel = null;
  }

  // ---------- Prüflauf ----------

  let gruppen = $state<Erwaehnungen[] | null>(null);
  let sucht = $state(false);
  /** Angehakte Stellen, nach Schlüssel. */
  let haken = $state<Record<string, boolean>>({});
  /** Gewähltes Ziel je Gruppe, wenn Artikel gleich heißen. */
  let wahl = $state<Record<string, string>>({});
  let sichtbar = $state(30);

  const schluessel = (g: Erwaehnungen, i: number) => `${g.name}#${i}`;

  async function pruefe() {
    sucht = true;
    try {
      const neu = await ladeUnverlinkte(bereich);
      const h: Record<string, boolean> = {};
      // Eindeutige Namen sind angehakt, bei gleichen Namen wählt man erst das Ziel.
      neu.forEach((g) => g.stellen.forEach((_, i) => (h[schluessel(g, i)] = g.ziele.length === 1)));
      haken = h;
      wahl = {};
      gruppen = neu;
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      sucht = false;
    }
  }

  const zielVon = (g: Erwaehnungen) => (g.ziele.length === 1 ? g.ziele[0].kennung : (wahl[g.name] ?? ""));

  function setzungen(liste: Erwaehnungen[]): Setzung[] {
    return liste.flatMap((g) => {
      const ziel = zielVon(g);
      if (!ziel) return [];
      return g.stellen
        .map((s, i) => ({ s, i }))
        .filter(({ i }) => haken[schluessel(g, i)])
        .map(({ s }) => ({ artikel: s.artikel.kennung, absatz: s.absatz, start: s.start, ende: s.ende, text: s.text, ziel }));
    });
  }
  const alleGesetzt = $derived(gruppen ? setzungen(gruppen).length : 0);

  async function verlinkeAuswahl(liste: Erwaehnungen[]) {
    const s = setzungen(liste);
    if (s.length === 0) return;
    try {
      const n = await verlinke(bereich, s);
      z.verlauf.merke({
        name: `${n === 1 ? "Ein Verweis" : `${n} Verweise`} gesetzt`,
        zurueck: async () => {
          await entlinke(bereich, s);
          await pruefe();
        },
        wieder: async () => {
          await verlinke(bereich, s);
          await pruefe();
        },
      });
      z.melde(`${n === 1 ? "Ein Verweis ist" : `${n} Verweise sind`} gesetzt. Strg+Z nimmt sie zurück.`);
      await pruefe();
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  async function nieVorschlagen(g: Erwaehnungen) {
    await ausnahmeDazu(g.name);
    gruppen = gruppen?.filter((x) => x !== g) ?? null;
  }

  function schalteGruppe(g: Erwaehnungen, an: boolean) {
    const h = { ...haken };
    g.stellen.forEach((_, i) => (h[schluessel(g, i)] = an));
    haken = h;
  }

  function oeffne(a: Kurz, e: MouseEvent) {
    e.preventDefault();
    z.flaeche.oeffne(artikelseite(bereich, a.kennung));
  }

  // ---------- Schlagworte ----------

  let erzeugt = $state<number | null>(null);
  let erzeugt_laeuft = $state(false);

  async function schlagworteErzeugen() {
    erzeugt_laeuft = true;
    try {
      erzeugt = await erzeugeSchlagworte(bereich);
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      erzeugt_laeuft = false;
    }
  }
</script>

<div class="verlinkung">
  <header>
    <h2>Verlinkung</h2>
    <p class="leise klein">
      Die App erkennt Artikelnamen ab drei Buchstaben, auch gebeugt („des Kaiserreiches“), und schlägt je Artikel die erste Nennung vor. Von selbst ändert
      sie keinen Text.
    </p>
  </header>

  {#if fehler}
    <Hinweis art="fehler">{fehler}</Hinweis>
  {/if}

  <section aria-labelledby="pruef-titel">
    <h3 id="pruef-titel">Unverlinkte Erwähnungen</h3>
    <div class="reihe">
      <Knopf art="haupt" disabled={sucht} onclick={pruefe}>{sucht ? "Sucht …" : gruppen ? "Neu durchsuchen" : "Wiki durchsuchen"}</Knopf>
      {#if gruppen && gruppen.length > 0}
        <Knopf art="neben" disabled={alleGesetzt === 0} onclick={() => verlinkeAuswahl(gruppen!)}>Alle angehakten verlinken ({zahl(alleGesetzt)})</Knopf>
      {/if}
    </div>
    {#if gruppen && gruppen.length === 0}
      <p class="leise">Keine unverlinkten Erwähnungen gefunden.</p>
    {:else if gruppen}
      <p class="leise klein">{zahl(gruppen.length)} Namen mit {zahl(gruppen.reduce((n, g) => n + g.stellen.length, 0))} Stellen.</p>
      <ol class="gruppen">
        {#each gruppen.slice(0, sichtbar) as g (g.name)}
          <li class="gruppe">
            <div class="gruppenkopf">
              <label class="haken">
                <input
                  type="checkbox"
                  aria-label={`Alle Stellen zu ${g.name}`}
                  checked={g.stellen.every((_, i) => haken[schluessel(g, i)])}
                  onchange={(e) => schalteGruppe(g, e.currentTarget.checked)}
                />
                <strong>{g.name}</strong>
              </label>
              <span class="leise klein">{g.stellen.length === 1 ? "1 Stelle" : `${zahl(g.stellen.length)} Stellen`}</span>
              {#if g.ziele.length === 1}
                <span class="leise klein">verweist auf {g.ziele[0].titel}</span>
              {:else}
                <label class="ziel">
                  <span class="klein">Gleiche Namen, Ziel wählen:</span>
                  <select bind:value={wahl[g.name]} aria-label={`Ziel für ${g.name}`}>
                    <option value="">bitte wählen</option>
                    {#each g.ziele as ziel (ziel.kennung)}<option value={ziel.kennung}>{ziel.titel} ({ziel.unter ?? ziel.typ})</option>{/each}
                  </select>
                </label>
              {/if}
              <span class="knoepfe">
                <Knopf art="still" disabled={setzungen([g]).length === 0} onclick={() => verlinkeAuswahl([g])}>Verlinken</Knopf>
                <Knopf art="still" onclick={() => nieVorschlagen(g)}>Nie vorschlagen</Knopf>
              </span>
            </div>
            <ul class="stellen">
              {#each g.stellen as s, i (schluessel(g, i))}
                <li>
                  <label class="haken">
                    <input type="checkbox" bind:checked={haken[schluessel(g, i)]} aria-label={`${g.name} in ${s.artikel.titel}`} />
                    <a href="#{artikelseite(bereich, s.artikel.kennung)}" onclick={(e) => oeffne(s.artikel, e)}>{s.artikel.titel}</a>
                  </label>
                  {#if s.geheim}<span class="geheim" title="Absatz nur für die Spielleitung"><Zeichen name="schloss" /></span>{/if}
                  <span class="ausschnitt">{@html s.ausschnitt}</span>
                </li>
              {/each}
            </ul>
          </li>
        {/each}
      </ol>
      {#if gruppen.length > sichtbar}
        <Knopf art="still" onclick={() => (sichtbar += 30)}>Weitere {Math.min(30, gruppen.length - sichtbar)} Namen zeigen</Knopf>
      {/if}
    {/if}
  </section>

  <section aria-labelledby="ausnahmen-titel">
    <h3 id="ausnahmen-titel">Ausnahmen</h3>
    <p class="leise klein">Diese Namen schlägt die App nie als Verweis vor, etwa Allerweltswörter, die zufällig wie ein Artikel heißen.</p>
    {#if verlinkung}
      {#if (verlinkung.ausnahmen ?? []).length === 0}<p class="leise klein">Noch keine.</p>{/if}
      <ul class="marken">
        {#each verlinkung.ausnahmen ?? [] as a (a)}
          <li>
            {a}
            <button
              type="button"
              aria-label={`${a} wieder vorschlagen`}
              onclick={() => speichere({ ...verlinkung!, ausnahmen: (verlinkung!.ausnahmen ?? []).filter((x) => x !== a) })}>×</button
            >
          </li>
        {/each}
      </ul>
      <form class="neu" onsubmit={legeAusnahmeAn}>
        <input bind:value={neueAusnahme} aria-label="Neue Ausnahme" placeholder="Name" />
        <Knopf art="neben" type="submit" disabled={!neueAusnahme.trim()}><Zeichen name="plus" /> Hinzufügen</Knopf>
      </form>
    {/if}
  </section>

  <section aria-labelledby="umschreib-titel">
    <h3 id="umschreib-titel">Umschreibliste</h3>
    <p class="leise klein">Ein Name hier zeigt immer auf den gewählten Artikel, etwa „Leandro di Lorenzo“ auf „Leandro di Lorenzo-Larag“. Im Text bleibt der Name, wie er ist.</p>
    {#if verlinkung}
      {#if (verlinkung.umleitung ?? []).length > 0}
        <table>
          <thead><tr><th>Name im Text</th><th>Verweist auf</th><th><span class="unsichtbar">Entfernen</span></th></tr></thead>
          <tbody>
            {#each verlinkung.umleitung ?? [] as u, i (`${u.name}-${i}`)}
              <tr>
                <td>{u.name}</td>
                <td>{verlinkung.titel?.[u.ziel] ?? u.ziel}</td>
                <td>
                  <button
                    type="button"
                    class="weg"
                    aria-label={`${u.name} aus der Umschreibliste nehmen`}
                    onclick={() => speichere({ ...verlinkung!, umleitung: (verlinkung!.umleitung ?? []).filter((_, j) => j !== i) })}
                  >
                    <Zeichen name="papierkorb" />
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="leise klein">Noch leer.</p>
      {/if}
      <form class="neu" onsubmit={umleitungDazu}>
        <input bind:value={neuerName} aria-label="Name im Text" placeholder="Name im Text" />
        {#if neuesZiel}
          <span class="gewaehlt">→ {neuesZiel.titel} <button type="button" aria-label="Ziel ändern" onclick={() => (neuesZiel = null)}>×</button></span>
        {:else}
          <Artikelwahl {bereich} beschriftung="Verweist auf" platzhalter="Artikel suchen" onwahl={(a) => (neuesZiel = a)} />
        {/if}
        <Knopf art="neben" type="submit" disabled={!neuerName.trim() || !neuesZiel}><Zeichen name="plus" /> Hinzufügen</Knopf>
      </form>
    {/if}
  </section>

  <section aria-labelledby="schlagworte-titel">
    <h3 id="schlagworte-titel">Schlagworte</h3>
    <p class="leise klein">
      Jeder Artikel bekommt beim Speichern bis zu fünf Schlagworte, unter denen die Suche ihn findet. Hier entstehen sie für alle Artikel auf einmal.
      Festgeschriebene bleiben, wie sie sind, und der Änderungszeitpunkt der Artikel bleibt gleich.
    </p>
    <div class="reihe">
      <Knopf art="neben" disabled={erzeugt_laeuft} onclick={schlagworteErzeugen}>{erzeugt_laeuft ? "Läuft …" : "Schlagworte für alle Artikel erzeugen"}</Knopf>
      {#if erzeugt !== null}<span class="leise klein" role="status">{erzeugt === 1 ? "1 Artikel hat" : `${zahl(erzeugt)} Artikel haben`} neue Schlagworte.</span>{/if}
    </div>
  </section>
</div>

<style>
  .verlinkung {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    max-width: 60rem;
  }
  h2,
  h3 {
    margin: 0 0 var(--abstand-2);
    font-family: var(--schrift-titel);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .reihe,
  .neu {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: center;
  }
  ol,
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  .gruppen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .gruppe {
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .gruppenkopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
    align-items: center;
  }
  .knoepfe {
    display: inline-flex;
    gap: var(--abstand-1);
    margin-left: auto;
  }
  .stellen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin-top: var(--abstand-2);
  }
  .stellen li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    align-items: baseline;
    font-size: var(--text-klein);
  }
  .ausschnitt {
    flex: 1 1 20rem;
    color: var(--text-leise);
  }
  .ausschnitt :global(mark) {
    background: none;
    color: var(--text);
    font-weight: 600;
    text-decoration: underline dotted var(--akzent);
  }
  .geheim {
    color: var(--warnung);
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    cursor: pointer;
  }
  .ziel {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .marken {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .marken li {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
    padding: 0.1rem var(--abstand-1) 0.1rem var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: var(--text-klein);
  }
  .marken button,
  .gewaehlt button,
  .weg {
    min-width: 1.6rem;
    min-height: 1.6rem;
    border: 0;
    border-radius: var(--ecke-rund);
    background: none;
    color: var(--text-leise);
    cursor: pointer;
  }
  input,
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  input[type="checkbox"] {
    min-height: 0;
    width: 1.1rem;
    height: 1.1rem;
    accent-color: var(--akzent);
  }
  table {
    border-collapse: collapse;
    font-size: var(--text-klein);
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-3) var(--abstand-1) 0;
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
  }
  .unsichtbar {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
