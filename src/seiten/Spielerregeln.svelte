<script lang="ts">
  // Die Regeln aus Sicht des eigenen Charakters (0.6.4): was er kann, und was
  // gerade zur Wahl steht. Alles andere steht im Regelbuch (0.6.5).
  import { untrack } from "svelte";
  import Regelkurz from "../ansichten/bogen/Regelkurz.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { gewaehlt, zurzeitWaehlbar } from "../lib/bogen";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { bogenliste as alle } from "../lib/bogenliste.svelte";
  import { fehlertext, liesBogen, type OffenerBogen } from "../lib/kern";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { gruppenname } from "../lib/regelwerk";
  import { assistentseite, CHARAKTERE } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => buch.oeffne());
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  const TEILE = [["meins", "Was mein Charakter kann"], ["wahl", "Was gerade zur Wahl steht"]] as const;
  let teil = $state<(typeof TEILE)[number][0]>("meins");
  const karten = $derived((alle.karten ?? []).filter((k) => !k.problem));
  let gewaehlter = $state("");
  const id = $derived(karten.some((k) => k.id === gewaehlter) ? gewaehlter : (karten[0]?.id ?? ""));
  let offen = $state.raw<OffenerBogen | null>(null);
  let fehler = $state<string | null>(null);
  $effect(() => {
    const [welcher] = [id, alle.karten];
    if (!welcher) return void (offen = null);
    liesBogen(welcher).then(
      (o) => welcher === id && ((offen = o), (fehler = null)),
      (e) => welcher === id && ((offen = null), (fehler = fehlertext(e))),
    );
  });
  const b = $derived(offen?.bogen);
  const ARTEN = [["volk", "Volk"], ["unterklasse", "Klasse"], ["herkunft", "Herkunft"], ["eigenschaft", "Eigenschaften"], ["skill", "Skills"], ["kampfkunst", "Kampfkünste"], ["element", "Element"], ["geuebt", "Geübte Waffen"]] as const;
  const meins = $derived(b ? ARTEN.map(([art, titel]) => ({ titel, eintraege: gewaehlt(b, art).flatMap((v) => buch.finde(v) ?? []) })).filter((g) => g.eintraege.length) : []);
  const wahl = $derived(b && offen ? zurzeitWaehlbar(b, offen.rechnung, buch.eintraege) : []);
</script>

<div class="bogenstil seite {wie.groesse}">
  <h2>Meine Regeln</h2>
  <div class="reiter" role="group" aria-label="Was du nachlesen willst">
    {#each TEILE as [t, titel] (t)}<button type="button" aria-pressed={teil === t} onclick={() => (teil = t)}>{titel}</button>{/each}
  </div>
  {#if !karten.length}
    <p class="leise">Du hast noch keinen Charakter.</p>
    <div><Knopf onclick={() => z.flaeche.zeige(CHARAKTERE)}>Zu den Charakteren</Knopf></div>
  {:else}
    {#if karten.length > 1}<Auswahl nebenbei beschriftung="Charakter" bind:wert={() => id, (x) => (gewaehlter = x)} moeglichkeiten={karten.map((k) => ({ wert: k.id, anzeige: k.name || "Ohne Namen" }))} />{/if}
    {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
    {#if teil === "meins"}
      {#each meins as g (g.titel)}
        <section aria-label={g.titel}>
          <h3>{g.titel}</h3>
          {#each g.eintraege as e (e.id)}<article><h4>{e.name}</h4><Regelkurz eintrag={e} /></article>{/each}
        </section>
      {:else}<p class="leise">Noch nichts gewählt.</p>{/each}
    {:else}
      {#each wahl as g (g.titel)}
        <section aria-label={g.titel}>
          <h3>{g.titel} {#if g.rest}<span class="leise">noch {g.rest}</span>{/if}</h3>
          {#each g.eintraege as e (e.id)}<details><summary>{e.name} <span class="leise">{gruppenname(e.gruppe, buch.finde)}</span></summary><Regelkurz eintrag={e} /></details>{/each}
          <div><Knopf onclick={() => z.flaeche.zeige(assistentseite(id, g.schritt))}>Im Assistenten wählen</Knopf></div>
        </section>
      {:else}<p class="leise">Gerade steht nichts zur Wahl. Beim nächsten Aufstieg kommt meist etwas dazu.</p>{/each}
    {/if}
  {/if}
</div>

<style>
  .seite {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    border-radius: var(--ecke-2);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  h2,
  h3,
  h4,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--bogen-schrift-titel);
    font-size: 2rem;
    font-weight: 400;
  }
  h3 {
    color: var(--akzent-text);
    font-size: var(--text-gross);
  }
  h3 span {
    font-size: var(--text-klein);
    font-weight: 400;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  article,
  details {
    padding: var(--abstand-2) var(--abstand-3);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
  }
  summary {
    font-weight: 600;
    cursor: pointer;
  }
  summary span {
    font-weight: 400;
  }
  .reiter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
  }
  .reiter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--bogen-feld);
    color: inherit;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .reiter button[aria-pressed="true"] {
    border-color: var(--bogen-siegel);
    background: var(--flaeche-1);
  }
</style>
