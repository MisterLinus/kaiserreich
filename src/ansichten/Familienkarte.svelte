<script lang="ts">
  // Familien einlesen: eine Datei (JSON Lines, etwa von ChatGPT), die je
  // Person Eltern und Ehepartner nennt. Erst kommt die Vorschau, dann setzt
  // ein Klick die Linien bei den Charakteren und legt je Familie einen
  // Stammbaum an, nach Generationen geordnet. Unsichere Zeilen landen im
  // Lese-Ecke-Ordner „Familien prüfen“. Strg+Z nimmt alles zurück.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    fehlertext,
    ladeStammbaum,
    loescheArtikel,
    nimmFamilienZurueck,
    pruefeFamilien,
    speichereStammbaum,
    uebernimmFamilien,
    type Bezugsperson,
    type Familienperson,
    type Familienplan,
    type Familienprotokoll,
    type LeseEcke,
  } from "../lib/kern";
  import { aendereLeseecke, setzeLeseecke } from "../lib/leseecke.svelte";
  import { UNVERAENDERT } from "../lib/reihe";
  import { ordneNachGenerationen } from "../lib/stammbaum";
  import { ladeUebersicht } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  const z = holeZustand();

  /** Der Lese-Ecke-Ordner für unsichere Zeilen. */
  const PRUEFORDNER = "Familien prüfen";

  let plan = $state<Familienplan | null>(null);
  let liest = $state(false);
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  let filter = $state<"alle" | "unsicher" | "name">("alle");
  /** Abgewählte Personen kommen nicht mit. */
  let ohneHaken = $state<Record<string, boolean>>({});

  const zahl = (n: number) => n.toLocaleString("de-DE");
  const alle = $derived(plan?.personen ?? []);
  const unsicher = $derived(alle.filter((p) => !p.sicher));
  const abweichend = $derived(alle.filter((p) => !p.name_passt));
  const gewaehlt = $derived(alle.filter((p) => !ohneHaken[p.kennung]));
  const gezeigt = $derived((filter === "unsicher" ? unsicher : filter === "name" ? abweichend : alle).slice(0, 400));
  const namen = (l: Bezugsperson[]) => l.map((b) => (b.kennung ? b.name : `${b.name} (ohne Artikel)`)).join(", ");

  async function waehle() {
    liest = true;
    fehler = null;
    try {
      const neu = await pruefeFamilien(bereich);
      if (neu) {
        plan = neu;
        ohneHaken = {};
        filter = neu.personen.some((p) => !p.sicher) ? "unsicher" : "alle";
      }
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      liest = false;
    }
  }

  function mitPruefordner(e: LeseEcke, kennungen: string[]): LeseEcke {
    const ordner = [...(e.ordner ?? [])];
    const i = ordner.findIndex((o) => o.name === PRUEFORDNER);
    const alt = i >= 0 ? ordner[i].artikel : [];
    const neu = { name: PRUEFORDNER, artikel: [...alt, ...kennungen.filter((k) => !alt.includes(k))] };
    if (i >= 0) ordner[i] = { ...ordner[i], ...neu };
    else ordner.push(neu);
    return { ...e, ordner };
  }

  /** Ordnet die neuen Bäume gleich nach Generationen. */
  async function ordneBaeume(baeume: string[]) {
    for (const k of baeume) {
      const b = await ladeStammbaum(bereich, k);
      const neu = new Map(ordneNachGenerationen(b.roh.personen ?? [], b.linien).map((p) => [p.id, p]));
      await speichereStammbaum(bereich, k, { ...b.roh, personen: (b.roh.personen ?? []).map((p) => neu.get(p.id) ?? p) });
    }
  }

  async function einlesen(personen: Familienperson[]): Promise<Familienprotokoll> {
    const protokoll = await uebernimmFamilien(bereich, personen);
    await ordneBaeume(protokoll.neue_baeume);
    return protokoll;
  }

  async function zuruecknehmen(protokoll: Familienprotokoll) {
    await nimmFamilienZurueck(bereich, protokoll);
    for (const k of protokoll.neue_baeume) await loescheArtikel(bereich, k).catch(() => {});
  }

  async function uebernimm() {
    if (!plan || laeuft || gewaehlt.length === 0) return;
    const personen = $state.snapshot(gewaehlt) as Familienperson[];
    const zuPruefen = personen.filter((p) => !p.sicher).map((p) => p.kennung);
    laeuft = true;
    fehler = null;
    try {
      let protokoll = await einlesen(personen);
      let eckeVorher: LeseEcke | null = null;
      if (zuPruefen.length) eckeVorher = await aendereLeseecke(bereich, (e) => mitPruefordner(e, zuPruefen));
      z.verlauf.merke({
        name: `Familien für ${zahl(personen.length)} Personen eingelesen`,
        zurueck: async () => {
          await zuruecknehmen(protokoll);
          // Die Familien sind zurück, auch wenn der Prüfordner inzwischen anders aussieht.
          if (eckeVorher)
            await setzeLeseecke(bereich, eckeVorher).catch((f) => {
              if (f !== UNVERAENDERT) throw f;
            });
          await ladeUebersicht(bereich);
        },
        wieder: async () => {
          protokoll = await einlesen(personen);
          if (zuPruefen.length) await aendereLeseecke(bereich, (e) => mitPruefordner(e, zuPruefen));
          await ladeUebersicht(bereich);
        },
      });
      await ladeUebersicht(bereich).catch(() => {});
      const baeume = protokoll.neue_baeume.length;
      z.melde(
        `Familien eingelesen: ${zahl(protokoll.linien.length)} neue Linien${baeume ? `, ${baeume === 1 ? "ein neuer Stammbaum" : `${baeume} neue Stammbäume`} unter Familien › Stammbäume` : ""}${zuPruefen.length ? `, ${zahl(zuPruefen.length)} unsichere in der Lese-Ecke unter „${PRUEFORDNER}“` : ""}. Strg+Z nimmt das zurück.`,
      );
      plan = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
  }
</script>

<Karte titel="Familien einlesen">
  <p class="leise">
    Liest eine Familien-Datei (JSON Lines, etwa von ChatGPT) mit Eltern und Ehepartnern je Person. Zugeordnet wird über die Kanka-Nummer. Die Linien
    kommen zu den Charakteren und gelten in jedem Stammbaum. Für jede Familie entsteht ein Stammbaum unter Familien › Stammbäume, nach Generationen
    geordnet, mit Platzhaltern für alle ohne eigenen Artikel. Unsichere Zeilen kommen in die Lese-Ecke unter „{PRUEFORDNER}“.
  </p>
  <div><Knopf art="neben" disabled={liest || laeuft} onclick={waehle}>{liest ? "Liest …" : "Familien-Datei wählen …"}</Knopf></div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if plan}
    <div class="plan" role="region" aria-label="Vorschau der Familien">
      <p>
        <strong>{zahl(alle.length)} Personen</strong> gefunden, {zahl(plan.neue_linien)} Linien kommen neu dazu. {zahl(unsicher.length)} Zeilen sind unsicher.
      </p>
      <ul class="baeume klein">
        {#each plan.baeume as b (b.familie)}
          <li>
            <strong>{b.familie}</strong>: {b.vorhanden ? "vorhandener Baum wird ergänzt" : "neuer Stammbaum"}, {zahl(b.personen)} Personen und {zahl(b.platzhalter)} Platzhalter{#if !b.artikel}
              <span class="abweichung"> · keinen Familienartikel „{b.familie}“ gefunden, der Baum bekommt kein Wappen</span>{/if}
          </li>
        {/each}
      </ul>
      {#if plan.ohne_artikel.length}
        <p class="klein">
          Ohne passenden Artikel ({zahl(plan.ohne_artikel.length)}): {plan.ohne_artikel
            .slice(0, 20)
            .map(([n, name]) => `${name || "ohne Namen"} (${n})`)
            .join(", ")}{plan.ohne_artikel.length > 20 ? " …" : ""}
        </p>
      {/if}
      {#if plan.doppelt.length}<p class="klein">Mehrfach in der Datei, es gilt die letzte Zeile: {plan.doppelt.join(", ")}</p>{/if}
      {#if plan.fehlerhaft.length}
        <details class="klein">
          <summary>{zahl(plan.fehlerhaft.length)} Zeilen ließen sich nicht lesen</summary>
          <ul>{#each plan.fehlerhaft.slice(0, 50) as f (f)}<li>{f}</li>{/each}</ul>
        </details>
      {/if}
      <div class="filter" role="radiogroup" aria-label="Welche Personen zeigen">
        {#each [["unsicher", `Unsicher (${zahl(unsicher.length)})`], ["name", `Name weicht ab (${zahl(abweichend.length)})`], ["alle", `Alle (${zahl(alle.length)})`]] as [wert, text] (wert)}
          <label class="haken klein"><input type="radio" name="familienfilter-{bereich}" value={wert} bind:group={filter} /> {text}</label>
        {/each}
      </div>
      <div class="planliste">
        <table>
          <thead><tr><th><span class="unsichtbar">Übernehmen</span></th><th>Person</th><th>Eltern</th><th>Ehe</th><th>Begründung</th></tr></thead>
          <tbody>
            {#each gezeigt as p (p.kennung)}
              <tr>
                <td>
                  <input
                    type="checkbox"
                    aria-label={`${p.titel} übernehmen`}
                    checked={!ohneHaken[p.kennung]}
                    onchange={(e) => (ohneHaken = { ...ohneHaken, [p.kennung]: !e.currentTarget.checked })}
                  />
                </td>
                <td>
                  {p.titel}<span class="leise"> · {p.familie}</span>{#if !p.name_passt}<span class="abweichung"> · in der Datei „{p.name}“</span>{/if}
                  {#if !p.sicher}<span class="marke">unsicher</span>{/if}
                </td>
                <td>{namen(p.eltern) || "–"}{#if p.adoptiv_eltern.length}<span class="leise"> · Zieheltern: {namen(p.adoptiv_eltern)}</span>{/if}</td>
                <td>{namen(p.ehepartner) || "–"}</td>
                <td class="leise klein">{p.begruendung}</td>
              </tr>
            {:else}
              <tr><td colspan="5" class="leise">Keine.</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="reihe">
        <Knopf art="haupt" disabled={laeuft || gewaehlt.length === 0} onclick={uebernimm}>{laeuft ? "Läuft …" : `Für ${zahl(gewaehlt.length)} Personen übernehmen`}</Knopf>
        <Knopf art="still" disabled={laeuft} onclick={() => (plan = null)}>Verwerfen</Knopf>
      </div>
    </div>
  {/if}
</Karte>

<style>
  .plan {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-2);
  }
  p,
  ul.baeume {
    margin: 0;
  }
  ul.baeume {
    padding-left: 1.2em;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
  .filter,
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-4);
    align-items: center;
  }
  .haken {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
  .planliste {
    max-height: 24rem;
    overflow: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-klein);
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--rand);
    text-align: left;
    vertical-align: top;
  }
  .abweichung {
    color: var(--warnung);
  }
  .marke {
    margin-left: var(--abstand-1);
    padding: 0 var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: 0.75rem;
    color: var(--akzent-text);
  }
  .unsichtbar {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
