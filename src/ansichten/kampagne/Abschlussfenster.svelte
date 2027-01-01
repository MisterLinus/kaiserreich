<script lang="ts">
  // Eine Kampagne abschließen (0.6.26), in drei Schritten: was noch offen ist,
  // welche Bögen eingefroren werden, und ob sie einen Friedhof bekommt.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { bogenliste } from "../../lib/bogenliste.svelte";
  import { zeilen } from "../../lib/kampagne";
  import { kampagnen, type Kampagnenblatt } from "../../lib/kampagnen.svelte";
  import { fehlertext, ladeAbschlussvorschau, schliesseKampagneAb, type Abschlussvorschau } from "../../lib/kern";
  import { nameAus } from "../../lib/kampagne";
  import { QUESTSTAENDE } from "../../lib/sitzungen";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { blatt, ongehe, onschliessen }: { blatt: Kampagnenblatt; ongehe: (teil: string) => void; onschliessen: () => void } = $props();
  const z = holeZustand();
  const k = $derived(blatt.kampagne!);
  let v = $state.raw<Abschlussvorschau | null>(null);
  let schritt = $state(1);
  let friedhof = $state<"" | "ja" | "nein">("");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  const lade = () => ladeAbschlussvorschau(blatt.id).then((x) => (v = x), (e) => (fehler = fehlertext(e)));
  void lade();
  const quests = $derived(zeilen(k, "quests").filter((q) => v?.quests.includes(q.id)));
  const ereignisse = $derived(zeilen(k, "ereignisse").filter((e) => v?.ereignisse.includes(e.id)));
  const unlesbar = $derived(v?.boegen.some((b) => b.unlesbar) ?? false);
  const wann = (ms: number) => new Date(ms).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const TITEL = ["Ist noch etwas offen?", "Diese Bögen werden eingefroren", "Ein Friedhof für diese Kampagne?"];
  function dorthin(teil: string) {
    onschliessen();
    ongehe(teil);
  }
  async function schliesse() {
    laeuft = true;
    fehler = null;
    try {
      await schliesseKampagneAb(k.id, friedhof === "ja");
      await kampagnen.lade();
      z.melde(`„${k.name || "Die Kampagne"}“ ist abgeschlossen.`);
      onschliessen();
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel={`„${k.name || "Kampagne"}“ abschließen`} {onschliessen}>
  <p class="leise">Schritt {schritt} von 3</p>
  <h3>{TITEL[schritt - 1]}</h3>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  {#if !v}{#if !fehler}<p class="leise">Die App sieht nach …</p>{/if}
  {:else if schritt === 1}
    {#if quests.length || ereignisse.length}
      <p>Das hält den Abschluss nicht auf. Es bleibt in der Kampagne stehen, du kannst es auch später noch ordnen.</p>
      {#if quests.length}
        <h4>Offene Quests ({quests.length})</h4>
        <ul>{#each quests as q (q.id)}<li>{q.titel || "Ohne Titel"} <span class="leise">{nameAus(QUESTSTAENDE, q.stand)}</span></li>{/each}</ul>
        <div><Knopf art="still" onclick={() => dorthin("quests")}>Zu den Quests</Knopf></div>
      {/if}
      {#if ereignisse.length}
        <h4>Ereignisse ohne Artikel ({ereignisse.length})</h4>
        <ul>{#each ereignisse as e (e.id)}<li>{e.text || "Ohne Text"}</li>{/each}</ul>
        <div><Knopf art="still" onclick={() => dorthin("ereignisse")}>Zu den Ereignissen</Knopf></div>
      {/if}
    {:else}<p>Nein. Alle Quests sind entschieden, und jedes Ereignis hat seinen Artikel.</p>{/if}
  {:else if schritt === 2}
    {#if v.boegen.length}
      <p>Jeder Charakter mit Platz bekommt eine feste Fassung mit dem Namen der Kampagne. Der lebende Bogen bleibt, wie er ist, und seine Zahlen ändern sich nicht. Hat ein Spieler zuletzt noch etwas geändert, sollte es vorher hier angekommen sein.</p>
      <ul>
        {#each v.boegen as b (b.bogen)}
          <li><strong>{b.name || "Ohne Namen"}</strong> <span class="leise">{bogenliste.besitzername(b.konto)}{b.gefallen ? ", gefallen" : ""}</span><br />
            {#if b.unlesbar}<span class="warnung">Dieser Bogen lässt sich gerade nicht lesen.</span>{:else}<span class="leise">{b.zuletzt ? `Letzte Änderung angekommen am ${wann(b.zuletzt)}` : "Noch keine Änderung seines Spielers angekommen"}</span>{/if}</li>
        {/each}
      </ul>
      {#if unlesbar}<Hinweis art="warnung">Solange sich ein Bogen nicht lesen lässt, bleibt die Kampagne offen.</Hinweis>{/if}
      <div><Knopf art="still" onclick={() => void lade()}>Noch einmal nachsehen</Knopf></div>
    {:else}<p>Auf keinem Platz sitzt ein Charakter. Es wird nichts eingefroren.</p>{/if}
  {:else}
    <p>Darauf stehen alle, die fielen, während sie in dieser Kampagne spielten. Gerade {v.graeber === 1 ? "wäre das einer" : v.graeber ? `wären das ${v.graeber}` : "wäre das niemand"}. Mitspieler und frühere Mitspieler sehen ihn. Ein eigenes Bild kannst du später einsetzen.</p>
    <div class="wahl" role="radiogroup" aria-label="Friedhof">
      <label><input type="radio" name="friedhof" value="ja" bind:group={friedhof} /> Ja, mit Friedhof</label>
      <label><input type="radio" name="friedhof" value="nein" bind:group={friedhof} /> Nein. Die Spieler erfahren nichts davon.</label>
    </div>
    <p class="leise">Mit „Wieder öffnen“ machst du den Abschluss rückgängig. Die eingefrorenen Bögen bleiben dann trotzdem.</p>
  {/if}
  {#snippet fuss()}
    {#if schritt > 1}<Knopf disabled={laeuft} onclick={() => schritt--}>Zurück</Knopf>{/if}
    {#if schritt < 3}<Knopf art="haupt" disabled={!v || (schritt === 2 && unlesbar)} onclick={() => schritt++}>Weiter</Knopf>
    {:else}<Knopf art="haupt" disabled={laeuft || !friedhof} onclick={schliesse}>{laeuft ? "Wird abgeschlossen …" : "Kampagne abschließen"}</Knopf>{/if}
    <Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  h3,
  h4,
  p {
    margin: 0;
  }
  ul {
    display: grid;
    gap: var(--abstand-1);
    max-height: 18rem;
    margin: 0;
    padding-left: var(--abstand-4);
    overflow-y: auto;
  }
  .wahl {
    display: grid;
    gap: var(--abstand-2);
  }
  .wahl label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .warnung {
    font-weight: 600;
  }
</style>
