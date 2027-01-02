<script lang="ts">
  // Wunsch-Grundwerte (0.6.26), nur für die Spielleitung: Sie nennt Werte und
  // ein Level, die App sucht Wege dorthin. Übernommen wird erst auf Knopfdruck.
  import { onDestroy } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { erstes, gewaehlt } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import { brichWunschAb, fehlertext, sucheWunsch, wendeWunschAn, type Regeleintrag, type Wunschergebnis, type Wunschweg } from "../../lib/kern";

  let { blatt, regeln }: { blatt: Bogenblatt; regeln: Regeleintrag[] } = $props();
  const b = $derived(blatt.bogen!);
  const grundwerte = $derived(regeln.filter((e) => e.liste === "grundwert"));
  const name = (id: string) => regeln.find((e) => e.id === id)?.name ?? id;
  const bereit = $derived(gewaehlt(b, "volk").length > 0 && gewaehlt(b, "klasse").length + gewaehlt(b, "unterklasse").length > 0);
  /** Nur als Text im Bogen, etwa nach dem Einlesen: Damit kann die App nicht rechnen. */
  const nurText = $derived((["volk", "klasse", "unterklasse"] as const).map((a) => erstes(b, a)).filter((w) => w.startsWith("=") && w.length > 1).map((w) => `„${w.slice(1)}“`));
  const heute = $derived(Math.max(0, ...(b.aufstiege ?? []).map((a) => a.level ?? 0)));

  let wunsch = $state<Record<string, number | null>>({});
  let ziel = $state<number | null>(null);
  let laeuft = $state(false);
  let ergebnis = $state.raw<Wunschergebnis | null>(null);
  let meldung = $state("");
  let fehler = $state<string | null>(null);
  let lauf = 0;
  const gesetzt = $derived(Object.entries(wunsch).filter((x): x is [string, number] => typeof x[1] === "number" && Number.isFinite(x[1])));

  // Ein Ergebnis gilt nur für den Bogen, für den gesucht wurde.
  const stand = $derived(JSON.stringify([b.wahl, b.aufstiege, b.grundwerte, b.uebernommen]));
  let gesucht = "";
  $effect(() => {
    if (stand !== gesucht) [ergebnis, gesucht] = [null, stand];
  });

  async function suche() {
    const ich = ++lauf;
    [laeuft, ergebnis, meldung, fehler] = [true, null, "", null];
    gesucht = stand;
    try {
      const e = await sucheWunsch(b, Math.max(heute, Math.round(ziel ?? heute)), Object.fromEntries(gesetzt.map(([id, n]) => [id, Math.round(n)])));
      if (ich === lauf && gesucht === stand) ergebnis = e;
    } catch (e) {
      if (ich === lauf) fehler = fehlertext(e);
    }
    if (ich === lauf) laeuft = false;
  }
  function halt() {
    lauf++;
    laeuft = false;
    meldung = "Abgebrochen.";
    void brichWunschAb();
  }
  onDestroy(() => laeuft && void brichWunschAb());

  async function uebernimm(w: Wunschweg) {
    try {
      const vorher = b;
      const neu = await wendeWunschAn(vorher, w);
      const nimm = (x: typeof vorher) => {
        if (x !== vorher) throw new Error("Der Bogen hat sich inzwischen geändert. Such noch einmal.");
        return neu;
      };
      if (await blatt.aendere(nimm, "Wunsch-Grundwerte übernommen")) meldung = w.ziel > heute ? "Übernommen, soweit es jetzt schon gilt. Die Wahlen späterer Level triffst du beim Aufstieg. Strg+Z nimmt alles zurück." : "Übernommen. Strg+Z nimmt alles zurück.";
    } catch (e) {
      fehler = fehlertext(e);
    }
  }
</script>

{#snippet weg(w: Wunschweg, titel: string, e: Wunschergebnis)}
  <article class="weg" aria-label={titel}>
    <h4>{titel}</h4>
    <table>
      <thead><tr><th scope="col">Grundwert</th><th scope="col">Punkte</th><th scope="col">Auf Level {e.ziel}</th></tr></thead>
      <tbody>
        {#each w.werte as x (x.id)}
          {@const soll = wunsch[x.id]}
          <tr>
            <th scope="row">{name(x.id)}</th>
            <td>{x.punkte || "keine"}</td>
            <td>{x.wert}{#if typeof soll === "number" && x.wert < soll}<span class="fehlt"> statt {soll}</span>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="klein">Kostet {w.kosten} von {e.punkte} Punkten.</p>
    {#if w.herkunft}<p><strong>Herkunft:</strong> {name(w.herkunft)}</p>{/if}
    {#if w.eigenschaften.length}<p><strong>Eigenschaften dazu:</strong> {w.eigenschaften.map(name).join(", ")}</p>{/if}
    {#if w.wahlen.length}<p><strong>Zu wählen:</strong> {w.wahlen.map((x) => `${x.level ? `Level ${x.level}` : "bei der Erstellung"} ${name(x.id)} ${x.minus ? "−1" : "+1"}`).join(", ")}</p>{/if}
    <Knopf onclick={() => uebernimm(w)}>Übernehmen</Knopf>
  </article>
{/snippet}

<details class="wunsch">
  <summary><h3>Wunsch-Grundwerte</h3></summary>
  <p>Trag ein, welche Werte der Charakter mindestens haben soll. Die App sucht, ob und wie das geht. Volk, Klasse und alles, was schon gewählt ist, bleiben dabei. Die Punkte verteilt sie neu.</p>
  <form onsubmit={(e) => (e.preventDefault(), void suche())}>
    <div class="felder">
      {#each grundwerte as g (g.id)}
        <label>{g.name}<input type="number" min="0" max="99" placeholder="egal" bind:value={wunsch[g.id]} /></label>
      {/each}
      <label>Ziel-Level<input type="number" min={heute} max="99" placeholder={String(heute)} bind:value={ziel} /></label>
    </div>
    {#if laeuft}
      <Knopf onclick={halt}>Abbrechen</Knopf> <span class="leise" role="status">Sucht, höchstens fünf Sekunden …</span>
    {:else}
      <Knopf type="submit" disabled={!bereit || !gesetzt.length}>Wege suchen</Knopf>
      {#if !bereit}<span class="leise">{nurText.length ? `${nurText.join(" und ")} ${nurText.length === 1 ? "steht" : "stehen"} nur als Text im Bogen. Wähle zuerst Volk und Klasse aus den Regeln, dann kann die App rechnen.` : "Wähle zuerst Volk und Klasse."}</span>{/if}
    {/if}
  </form>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div aria-live="polite">
    {#if meldung}<p>{meldung}</p>{/if}
    {#if ergebnis}
      {#if ergebnis.wege.length}
        <p><strong>Das geht.</strong> {ergebnis.wege.length === 1 ? "Ein Weg dorthin:" : `${ergebnis.wege.length} Wege dorthin, der einfachste zuerst:`}</p>
      {:else if ergebnis.offen.length}
        <p><strong>Nichts gefunden.</strong> Ob es einen Weg gibt, ist damit nicht gesagt:</p>
        <ul>{#each ergebnis.offen as t (t)}<li>{t}</li>{/each}</ul>
      {:else}
        <p><strong>Nicht möglich.</strong> Alle Wege sind geprüft.</p>
      {/if}
      {#if ergebnis.gruende.length}
        <p>Woran es scheitert:</p>
        <ul>{#each ergebnis.gruende as t (t)}<li>{t}</li>{/each}</ul>
      {/if}
      <div class="wege">
        {#each ergebnis.wege as w, i (i)}{@render weg(w, `Weg ${i + 1}`, ergebnis)}{/each}
        {#if ergebnis.naechster}{@render weg(ergebnis.naechster, "Am nächsten kommt", ergebnis)}{/if}
      </div>
    {/if}
  </div>
</details>

<style>
  .wunsch {
    margin-top: 1.5rem;
  }
  summary h3 {
    display: inline;
  }
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr));
    gap: 0.75rem;
    align-items: end;
    margin-bottom: 0.75rem;
  }
  label {
    display: grid;
    gap: 0.25rem;
  }
  input {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  input::placeholder {
    color: var(--text-leise);
  }
  .wege {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr));
    gap: 1rem;
    align-items: start;
  }
  .weg {
    border: 1px solid var(--rand);
    border-radius: 0.5rem;
    padding: 0.75rem 1rem;
  }
  h4 {
    margin: 0 0 0.5rem;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    text-align: left;
    padding: 0.15rem 0.5rem 0.15rem 0;
    font-weight: normal;
  }
  thead th,
  .fehlt {
    font-weight: 600;
  }
</style>
