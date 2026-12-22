<script lang="ts">
  // Zwei Unter-Kategorien zu einer machen (0.4.2), etwa die spielbaren und
  // die nicht spielbaren Völker. Ein Feld mit zwei Werten hält fest, woher
  // jeder Artikel kam. Erst die Vorschau, dann der Schritt; Strg+Z nimmt ihn
  // ganz zurück.
  import { untrack } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { fehlertext, legeZusammen, nimmZusammenlegungZurueck, zusammenlegenVorschau, type Aufbaukategorie, type Zusammenlegung, type Zusammenvorschau } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  type Props = {
    bereich: string;
    kat: Aufbaukategorie;
    /** Speichert offene Änderungen am Aufbau; falsch, wenn das nicht ging. */
    sichere: () => Promise<boolean>;
    /** Lädt den Aufbau neu, nach dem Schritt und nach Strg+Z. */
    nach: () => Promise<void>;
    onschliessen: () => void;
  };
  let { bereich, kat, sichere, nach, onschliessen }: Props = $props();
  const z = holeZustand();

  // Vorschlag: „Nicht-Spielbare …“ geht in der gleichnamigen ohne „nicht“ auf.
  const nicht = untrack(() => kat.unter.find((u) => /^nicht[\s-]?spielbar/i.test(u.trim())));
  const rest = nicht?.trim().replace(/^nicht[\s-]?spielbar\w*\s*/i, "").toLowerCase();
  let weg = $state(untrack(() => nicht ?? kat.unter[1] ?? ""));
  let bleibt = $state(untrack(() => kat.unter.find((u) => u !== weg && !!rest && u.toLowerCase().endsWith(rest)) ?? kat.unter.find((u) => u !== weg) ?? ""));
  let feld = $state(nicht ? "Spielbar" : "");
  let wertBleibt = $state("Ja");
  let wertWeg = $state("Nein");
  let schau = $state<Zusammenvorschau | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);

  const auftrag = $derived<Zusammenlegung>({ kategorie: kat.kennung, bleibt, weg, feld: feld.trim(), wert_bleibt: wertBleibt.trim(), wert_weg: wertWeg.trim() });
  // Jede Änderung macht die Vorschau ungültig.
  $effect(() => {
    void auftrag;
    schau = null;
  });

  async function tue(arbeit: () => Promise<void>) {
    laeuft = true;
    fehler = null;
    try {
      await arbeit();
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      laeuft = false;
    }
  }

  const zeige = () =>
    tue(async () => {
      if (await sichere()) schau = await zusammenlegenVorschau(bereich, $state.snapshot(auftrag));
    });

  const lege = () =>
    tue(async () => {
      const a = $state.snapshot(auftrag);
      const neuLaden = nach;
      let rueck = await legeZusammen(bereich, a);
      z.verlauf.merke({
        name: `„${a.weg}“ mit „${a.bleibt}“ zusammengelegt`,
        zurueck: async () => {
          await nimmZusammenlegungZurueck(bereich, rueck);
          await neuLaden();
        },
        wieder: async () => {
          rueck = await legeZusammen(bereich, a);
          await neuLaden();
        },
      });
      z.melde(`„${a.weg}“ ist jetzt Teil von „${a.bleibt}“, die Einteilung steht im Feld „${a.feld}“. Strg+Z nimmt es zurück.`);
      onschliessen();
      await neuLaden();
    });
</script>

{#snippet titelliste(name: string, wert: string, titel: string[])}
  <details>
    <summary><strong>{name}</strong>: {titel.length === 1 ? "1 Artikel bekommt" : `${titel.length} Artikel bekommen`} {feld.trim()} = {wert}</summary>
    <p class="klein">{titel.join(", ") || "Keine."}</p>
  </details>
{/snippet}

<div class="zusammen" role="group" aria-label="Unter-Kategorien zusammenlegen">
  <p class="leise klein">Aus zwei Unter-Kategorien wird eine. Ein Feld im Steckbrief merkt sich die bisherige Einteilung, danach lässt sich filtern.</p>
  <div class="reihe">
    <label><span>Diese löst sich auf</span>
      <select bind:value={weg}>{#each kat.unter as u (u)}<option value={u}>{u}</option>{/each}</select>
    </label>
    <label><span>und geht auf in</span>
      <select bind:value={bleibt}>{#each kat.unter as u (u)}<option value={u}>{u}</option>{/each}</select>
    </label>
    <label><span>Feld für die Einteilung</span><input bind:value={feld} placeholder="etwa Spielbar" /></label>
    <label><span>Wert für „{bleibt}“</span><input bind:value={wertBleibt} /></label>
    <label><span>Wert für „{weg}“</span><input bind:value={wertWeg} /></label>
  </div>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if schau}
    <div class="schau" role="region" aria-label="Vorschau">
      {@render titelliste(bleibt, wertBleibt.trim(), schau.bleibt)}
      {@render titelliste(weg, wertWeg.trim(), schau.weg)}
      <p class="klein">{schau.feld_neu ? `Das Feld „${feld.trim()}“ wird neu angelegt.` : `Das Feld „${feld.trim()}“ gibt es schon, es wird benutzt.`} Danach stehen {schau.bleibt.length + schau.weg.length} Artikel in „{bleibt}“.</p>
      {#if schau.schon_gesetzt.length}<p class="klein">Dort steht schon etwas, und das bleibt so: {schau.schon_gesetzt.join(", ")}.</p>{/if}
    </div>
  {/if}
  <div class="reihe">
    {#if schau}
      <Knopf art="haupt" disabled={laeuft} onclick={lege}>Zusammenlegen</Knopf>
    {:else}
      <Knopf art="neben" disabled={laeuft || !feld.trim() || !weg || weg === bleibt} onclick={zeige}>Vorschau zeigen</Knopf>
    {/if}
    <Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>
  </div>
</div>

<style>
  .zusammen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    margin-top: var(--abstand-3);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  p {
    margin: 0;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
    align-items: end;
  }
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  select,
  input {
    min-height: var(--ziel);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .schau {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  summary {
    cursor: pointer;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: var(--text-klein);
  }
</style>
