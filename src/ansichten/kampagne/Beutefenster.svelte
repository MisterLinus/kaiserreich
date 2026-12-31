<script lang="ts">
  // „Beute verteilen“ (0.6.23): eintragen, zuordnen, Übersicht, verteilen.
  // Gegenstände entstehen im selben Fenster wie am Bogen.
  import { untrack } from "svelte";
  import { SvelteMap } from "svelte/reactivity";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { anteile, beutefenster, dingsatz, empfaenger, fehlt, geldteile, istLeer, leer, neueVerteilung, teileGleich, vereinzele, type Entwurf } from "../../lib/beute.svelte";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { muenzenAus } from "../../lib/geld";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, liesBogen, nimmBeuteZurueck, pruefeBeute, verteileBeute, waehleKampagnendatei, type Bogen, type Quest, type Rechnung } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";
  import Gegenstandsfenster from "../bogen/Gegenstandsfenster.svelte";

  let { blatt, quest = null, onschliessen }: { blatt: Kampagnenblatt; quest?: Quest | null; onschliessen: () => void } = $props();
  const z = holeZustand();
  const kid = untrack(() => blatt.id);
  const leute = $derived(empfaenger(blatt.kampagne!, (id) => bogenliste.karten?.find((x) => x.id === id)?.name));
  const ids = $derived(leute.map((l) => l.id));
  const wer = (id: string) => leute.find((l) => l.id === id)?.name ?? "";
  // Der Name einer Quest, die niemand kennt, kommt nicht von selbst zu den Spielern.
  const anfang = untrack(() => leer(quest?.sicht === "alle" ? (quest.titel ?? "") : ""));
  const e = $derived(beutefenster.entwuerfe[kid] ?? anfang);
  const setze = (neu: Partial<Entwurf>) => beutefenster.setze(kid, { ...e, ...neu });
  const muenzen = $derived([...muenzenAus(buch.eintraege)].reverse());
  const genutzt = $derived(muenzen.filter((m) => e.geld[m.id]));
  const dinge = $derived(e.bogen.gegenstaende ?? []);
  const problem = $derived(leute.length ? fehlt(e, ids, (m) => nameVon(m, buch.finde)) : "Auf den Plätzen dieser Kampagne sitzt noch kein Charakter.");
  const ganze = (t: unknown) => Math.min(1_000_000_000, Math.max(0, Math.trunc(Number(t ?? 0)) || 0));

  let schritt = $state<"eintragen" | "uebersicht">("eintragen");
  let ding = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const gewaehlt = $derived(dinge.find((g) => g.id === ding) ?? null);

  // Welche Werte ein Gegenstand ändern kann, steht in der Rechnung eines Charakters.
  let rechnung = $state.raw<Rechnung | null>(null);
  $effect(() => {
    const id = ids[0];
    if (id && !untrack(() => rechnung)) liesBogen(id).then((o) => (rechnung = o.rechnung), (x) => (fehler = fehlertext(x)));
  });
  async function waehleBild(id: string | null = null) {
    try {
      const bild = await waehleKampagnendatei(kid, "bild");
      if (bild) setze({ bogen: { ...e.bogen, gegenstaende: dinge.map((g) => (g.id === id ? { ...g, bild } : g)) } });
    } catch (x) {
      fehler = fehlertext(x);
    }
  }
  /** Das Fenster für Gegenstände schreibt hier in den Entwurf statt an einen Bogen. */
  const alsBogen = {
    id: "",
    fehler: null,
    get bogen() { return e.bogen; },
    get rechnung() { return rechnung; },
    waehleBild,
    async aendere(wie: (b: Bogen) => Bogen) {
      const bogen = wie(e.bogen);
      setze({ bogen });
      return true;
    },
  } as unknown as Bogenblatt;

  const bilder = new SvelteMap<string, string>();
  $effect(() => {
    for (const g of dinge) if (g.bild) {
      kampagnen.hole(kid, g.bild);
      const d = kampagnen.datei(kid, g.bild);
      if (d) bilder.set(g.bild, d);
    }
  });

  async function verteile() {
    [laeuft, fehler] = [true, null];
    const v = neueVerteilung($state.snapshot(e) as Entwurf, ids, quest?.id ?? "");
    try {
      await verteileBeute(kid, v);
      z.verlauf?.merke({
        name: "Beute verteilt",
        fragt: async () => beutefenster.frageVorher(await pruefeBeute(kid, v.id)),
        zurueck: () => nimmBeuteZurueck(kid, v.id),
        wieder: () => verteileBeute(kid, v),
      });
      beutefenster.setze(kid, null);
      z.melde("Die Beute ist verteilt. Strg+Z nimmt sie zurück.");
      onschliessen();
    } catch (x) {
      fehler = fehlertext(x);
      // Steht sie schon in der Kampagne, holt die App den Rest nach. Ein zweiter Versuch wäre eine zweite Beute.
      await kampagnen.lade();
      if (kampagnen.stand?.kampagnen.find((k) => k.id === kid)?.beute?.some((b) => b.id === v.id)) {
        beutefenster.setze(kid, null);
        z.melde(`Die Beute ist noch nicht bei allen angekommen: ${fehler} Die App holt den Rest nach.`);
        onschliessen();
      }
    }
    laeuft = false;
  }
</script>

<Fenster titel="Beute verteilen" breit {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if schritt === "eintragen"}
    <section aria-label="Gegenstände">
      <h3>Gegenstände</h3>
      {#if dinge.length}
        <ul>
          {#each dinge as g (g.id)}
            <li>
              {#if g.bild && bilder.get(g.bild)}<img src={bilder.get(g.bild)} alt="" />{/if}
              <button type="button" class="ding" aria-label={`${g.name} ändern`} onclick={() => (ding = g.id)}><strong>{dingsatz(g, buch.finde)}</strong>{#if g.text}<span class="leise">{g.text}</span>{/if}</button>
              {#if Number(g.anzahl ?? 1) > 1}<Knopf art="still" onclick={() => beutefenster.setze(kid, vereinzele(e, g.id))}>Einzeln vergeben</Knopf>{/if}
              <Auswahl nebenbei beschriftung="Bekommt" aria-label={`Wer bekommt ${g.name}`} bind:wert={() => (ids.includes(e.wer[g.id]) ? e.wer[g.id] : ""), (x) => setze({ wer: { ...e.wer, [g.id]: x } })} moeglichkeiten={[{ wert: "", anzeige: "Noch niemand" }, ...leute.map((l) => ({ wert: l.id, anzeige: l.name }))]} />
            </li>
          {/each}
        </ul>
      {/if}
      <div><Knopf onclick={() => (ding = "neu")}>Gegenstand dazulegen</Knopf></div>
    </section>
    <section aria-label="Geld">
      <h3>Geld</h3>
      {#if muenzen.length}
        <div class="felder">
          {#each muenzen as m (m.id)}<Textfeld beschriftung={m.name} type="number" min="0" bind:wert={() => (e.geld[m.id] ? String(e.geld[m.id]) : ""), (w) => setze({ geld: { ...e.geld, [m.id]: ganze(w) } })} />{/each}
        </div>
        {#if genutzt.length && leute.length}
          <div><Knopf onclick={() => setze({ je: teileGleich(e.geld, ids) })}>Gleichmäßig teilen</Knopf></div>
          <table>
            <thead><tr><th scope="col">Charakter</th>{#each genutzt as m (m.id)}<th scope="col">{m.name}</th>{/each}</tr></thead>
            <tbody>
              {#each leute as l (l.id)}
                <tr><th scope="row">{l.name}</th>{#each genutzt as m (m.id)}<td><input type="number" min="0" aria-label={`${m.name} für ${l.name}`} value={e.je[l.id]?.[m.id] ?? 0} oninput={(x) => setze({ je: { ...e.je, [l.id]: { ...e.je[l.id], [m.id]: ganze(x.currentTarget.value) } } })} /></td>{/each}</tr>
              {/each}
            </tbody>
          </table>
        {/if}
      {:else}<p class="leise">In den Regeln stehen keine Münzen.</p>{/if}
    </section>
    <Textfeld beschriftung="Woher (das lesen die Spieler, darf leer bleiben)" bind:wert={() => e.von, (von) => setze({ von })} maxlength={120} />
    <p class="leise" role="status">{problem ?? "Alles ist vergeben."}</p>
  {:else}
    <p>So kommt es an, wenn du verteilst. Gegenstände liegen dann im Inventar und sind nicht angelegt.</p>
    <ul>
      {#each anteile(e, ids) as a (a.bogen)}
        <li class="wer"><strong>{wer(a.bogen)}</strong><ul>{#each a.dinge ?? [] as g (g.id)}<li>{dingsatz(g, buch.finde)}</li>{/each}{#each geldteile(a.geld, buch.finde) as t (t)}<li>{t}</li>{/each}</ul></li>
      {/each}
      {#each leute.filter((l) => !anteile(e, ids).some((a) => a.bogen === l.id)) as l (l.id)}<li class="wer leise">{l.name}: nichts</li>{/each}
    </ul>
    {#if e.von.trim()}<p class="leise">Woher: {e.von.trim()}</p>{/if}
  {/if}
  {#snippet fuss()}
    {#if schritt === "eintragen"}
      <Knopf art="haupt" disabled={!!problem} onclick={() => (schritt = "uebersicht")}>Weiter zur Übersicht</Knopf>
      <Knopf art="still" onclick={onschliessen}>Schließen</Knopf>
      {#if !istLeer(e)}<Knopf art="still" onclick={() => beutefenster.setze(kid, null)}>Alles verwerfen</Knopf>{/if}
    {:else}
      <Knopf art="haupt" disabled={laeuft || !!problem} onclick={verteile}>Verteilen</Knopf>
      <Knopf art="still" disabled={laeuft} onclick={() => (schritt = "eintragen")}>Zurück</Knopf>
    {/if}
  {/snippet}
</Fenster>
{#if ding === "neu"}<Gegenstandsfenster blatt={alsBogen} beute ordner={[]} onschliessen={() => (ding = null)} />{:else if gewaehlt}<Gegenstandsfenster blatt={alsBogen} beute ding={gewaehlt} bild={bilder.get(gewaehlt.bild ?? "")} ordner={[]} onschliessen={() => (ding = null)} />{/if}

<style>
  section {
    display: grid;
    gap: var(--abstand-2);
  }
  h3,
  p {
    margin: 0;
  }
  h3 {
    font-size: 1em;
  }
  ul {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  section li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
    padding: var(--abstand-1) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  .wer {
    padding: var(--abstand-2) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  .wer ul {
    padding-left: var(--abstand-4);
    list-style: disc;
  }
  .ding {
    display: grid;
    flex: 1 1 12rem;
    min-height: var(--ziel);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  img {
    width: 3rem;
    height: 3rem;
    object-fit: contain;
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 8rem), 1fr));
    gap: var(--abstand-2);
  }
  table {
    border-collapse: collapse;
  }
  th {
    padding: var(--abstand-1) var(--abstand-2) var(--abstand-1) 0;
    text-align: left;
    font-weight: normal;
  }
  td input {
    box-sizing: border-box;
    width: 7rem;
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
