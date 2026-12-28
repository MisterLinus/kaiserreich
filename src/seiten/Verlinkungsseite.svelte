<script lang="ts">
  import { angefangen } from "../lib/angefangen.svelte";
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
    erzeugeSchlagworte,
    fehlertext,
    ladeAngefangene,
    ladeUnverlinkte,
    ladeVerlinkung,
    pruefeSchlagworte,
    speichereVerlinkung,
    uebernimmSchlagworte,
    verlinke,
    wechsleVerweise,
    type Erwaehnungen,
    type Kurz,
    type Schlagwortplan,
    type Setzung,
    type Verlinkung,
  } from "../lib/kern";
  import { artikelseite, zahl } from "../lib/wiki.svelte";
  import { nacheinander } from "../lib/reihe";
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

  /** Ändert, was jetzt gespeichert ist, nicht was hier steht: Das kann älter sein. */
  async function aendere(aendern: (da: Verlinkung) => Verlinkung) {
    try {
      await nacheinander(`verlinkung:${bereich}`, async () => {
        const { titel: _, ...ohne } = aendern(await ladeVerlinkung(bereich));
        verlinkung = await speichereVerlinkung(bereich, ohne);
      });
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  function ausnahmeDazu(name: string) {
    const n = name.trim();
    if (!verlinkung || !n) return Promise.resolve();
    return aendere((da) => ({ ...da, ausnahmen: [...(da.ausnahmen ?? []), n] }));
  }

  async function legeAusnahmeAn(e: SubmitEvent) {
    e.preventDefault();
    await ausnahmeDazu(neueAusnahme);
    neueAusnahme = "";
  }

  function umleitungDazu(e: SubmitEvent) {
    e.preventDefault();
    if (!verlinkung || !neuerName.trim() || !neuesZiel) return;
    const dazu = { name: neuerName.trim(), ziel: neuesZiel.kennung };
    void aendere((da) => ({ ...da, umleitung: [...(da.umleitung ?? []), dazu] }));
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
    const alle = setzungen(liste);
    if (alle.length === 0) return;
    try {
      // An einem Artikel mit Entwurf ändert hier nichts mit: Sonst passte der Entwurf nicht mehr (0.6.10).
      // Lässt sich die Liste nicht lesen, wird gar nichts gesetzt (0.6.11).
      let offen: Awaited<ReturnType<typeof ladeAngefangene>>;
      try {
        offen = await ladeAngefangene(bereich);
      } catch (f) {
        return void (fehler = `Es ist kein Verweis gesetzt, weil sich die Liste der offenen Entwürfe nicht lesen ließ. ${fehlertext(f)}`);
      }
      void angefangen.lade(bereich);
      const s = alle.filter((x) => !offen.some((a) => a.kennung === x.artikel));
      const aus = offen.filter((a) => alle.some((x) => x.artikel === a.kennung)).map((a) => `„${a.titel}“`);
      const dazu = aus.length ? ` Ausgelassen, weil dort ein Entwurf offen ist: ${aus.join(", ")}.` : "";
      if (s.length === 0) return void z.melde(`Kein Verweis gesetzt.${dazu}`);
      const { anzahl: n, wechsel } = await verlinke(bereich, s);
      // Zurück und wieder vor geht Absatz für Absatz: Was inzwischen geändert wurde, bleibt (0.6.11).
      const drehe = (zurueck: boolean) => async () => {
        const e = await wechsleVerweise(bereich, wechsel, zurueck);
        if (e.ausgelassen) z.melde(`${e.ausgelassen === 1 ? "Eine Stelle ließ" : `${e.ausgelassen} Stellen ließen`} sich nicht ${zurueck ? "zurücknehmen" : "wieder setzen"}, weil der Absatz inzwischen geändert wurde. Er bleibt, wie er ist.`, null, "fehler");
        await pruefe();
      };
      z.verlauf.merke({ name: `${n === 1 ? "Ein Verweis" : `${n} Verweise`} gesetzt`, zurueck: drehe(true), wieder: drehe(false) });
      z.melde(`${n === 1 ? "Ein Verweis ist" : `${n} Verweise sind`} gesetzt. Strg+Z nimmt sie zurück.${dazu}`);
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

  // ---------- Schlagworte aus Dateien (etwa von ChatGPT) ----------

  let plan = $state<Schlagwortplan | null>(null);
  let liest = $state(false);
  let nurAbweichende = $state(false);
  /** Artikel, deren Name in der Datei nicht zum Titel passt, sind erst abgewählt. */
  let ohneHaken = $state<Record<string, boolean>>({});

  async function dateienWaehlen() {
    liest = true;
    try {
      const neu = await pruefeSchlagworte(bereich);
      if (neu) {
        const o: Record<string, boolean> = {};
        neu.uebernahmen.forEach((u) => (o[u.kennung] = !u.name_passt));
        ohneHaken = o;
        nurAbweichende = false;
        plan = neu;
      }
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      liest = false;
    }
  }

  const gewaehlt = $derived(plan ? plan.uebernahmen.filter((u) => !ohneHaken[u.kennung]) : []);
  const abweichend = $derived(plan ? plan.uebernahmen.filter((u) => !u.name_passt).length : 0);

  async function schlagworteUebernehmen() {
    const liste = gewaehlt;
    if (liste.length === 0) return;
    try {
      const n = await uebernimmSchlagworte(bereich, liste, false);
      z.verlauf.merke({
        name: `Schlagworte für ${zahl(n)} Artikel eingelesen`,
        zurueck: async () => void (await uebernimmSchlagworte(bereich, liste, true)),
        wieder: async () => void (await uebernimmSchlagworte(bereich, liste, false)),
      });
      z.melde(`${n === 1 ? "Ein Artikel hat" : `${zahl(n)} Artikel haben`} jetzt festgeschriebene Schlagworte. Strg+Z nimmt das zurück.`);
      plan = null;
    } catch (f) {
      fehler = fehlertext(f);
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
              onclick={() => aendere((da) => ({ ...da, ausnahmen: (da.ausnahmen ?? []).filter((x) => x !== a) }))}>×</button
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
                    onclick={() => aendere((da) => ({ ...da, umleitung: (da.umleitung ?? []).filter((x) => x.name !== u.name || x.ziel !== u.ziel) }))}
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
    <p class="leise klein">
      Schlagworte aus Dateien, etwa von ChatGPT, im Format JSON Lines mit <code>entity_id</code>, <code>name</code> und <code>schlagworte</code> je Zeile.
      Zugeordnet wird über die Kanka-Nummer. Eingelesene Schlagworte sind festgeschrieben.
    </p>
    <div class="reihe">
      <Knopf art="neben" disabled={liest} onclick={dateienWaehlen}>{liest ? "Liest …" : "Schlagworte aus Datei einlesen"}</Knopf>
    </div>
    {#if plan}
      <div class="plan" role="region" aria-label="Vorschau der eingelesenen Schlagworte">
        <p>
          {zahl(plan.uebernahmen.length)} Artikel gefunden{#if abweichend > 0}, bei {zahl(abweichend)} weicht der Name ab. Diese sind erst nicht angehakt{/if}.
        </p>
        {#if plan.ohne_artikel.length > 0}
          <p class="klein">
            Ohne passenden Artikel ({zahl(plan.ohne_artikel.length)}): {plan.ohne_artikel
              .slice(0, 20)
              .map(([n, name]) => `${name || "ohne Namen"} (${n})`)
              .join(", ")}{plan.ohne_artikel.length > 20 ? " …" : ""}
          </p>
        {/if}
        {#if plan.doppelt.length > 0}<p class="klein">Mehrfach in den Dateien, es gilt die letzte Zeile: {plan.doppelt.join(", ")}</p>{/if}
        {#if plan.fehlerhaft.length > 0}
          <details class="klein">
            <summary>{zahl(plan.fehlerhaft.length)} Zeilen ließen sich nicht lesen</summary>
            <ul>{#each plan.fehlerhaft.slice(0, 50) as f (f)}<li>{f}</li>{/each}</ul>
          </details>
        {/if}
        {#if abweichend > 0}
          <label class="haken klein"><input type="checkbox" bind:checked={nurAbweichende} /> Nur Artikel mit abweichendem Namen zeigen</label>
        {/if}
        <div class="planliste">
          <table>
            <thead><tr><th><span class="unsichtbar">Übernehmen</span></th><th>Artikel</th><th>Neue Schlagworte</th><th>Bisher</th></tr></thead>
            <tbody>
              {#each plan.uebernahmen.filter((u) => !nurAbweichende || !u.name_passt) as u (u.kennung)}
                <tr>
                  <td>
                    <input
                      type="checkbox"
                      aria-label={`Schlagworte für ${u.titel} übernehmen`}
                      checked={!ohneHaken[u.kennung]}
                      onchange={(e) => (ohneHaken = { ...ohneHaken, [u.kennung]: !e.currentTarget.checked })}
                    />
                  </td>
                  <td>{u.titel}{#if !u.name_passt}<span class="abweichung"> · in der Datei „{u.name}“</span>{/if}</td>
                  <td>{u.schlagworte.join(", ") || "keine"}</td>
                  <td class="leise">{u.alt.join(", ")}{#if u.alt_fest} <Zeichen name="schloss" />{/if}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        <div class="reihe">
          <Knopf art="haupt" disabled={gewaehlt.length === 0} onclick={schlagworteUebernehmen}>Für {zahl(gewaehlt.length)} Artikel übernehmen</Knopf>
          <Knopf art="still" onclick={() => (plan = null)}>Verwerfen</Knopf>
        </div>
      </div>
    {/if}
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
  .plan {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .plan p {
    margin: 0;
  }
  .planliste {
    max-height: 24rem;
    overflow: auto;
  }
  .abweichung {
    color: var(--warnung);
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
