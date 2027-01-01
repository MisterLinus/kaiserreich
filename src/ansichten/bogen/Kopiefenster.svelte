<script lang="ts">
  // Aus einem eingefrorenen Bogen einen bearbeitbaren machen (0.6.26). Was
  // nach den heutigen Regeln anders wäre, steht da, bevor etwas entsteht.
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, kopiereFest, ladeKopievorschau, type Wertwechsel } from "../../lib/kern";
  import { bogenseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Werteliste from "../Werteliste.svelte";
  import Fenster from "./Fenster.svelte";

  let { bogen, fassung, name: alt, onschliessen }: { bogen: string; fassung: string; name: string; onschliessen: () => void } = $props();
  const z = holeZustand();
  let name = $state(untrack(() => `${alt || "Ohne Namen"} (Kopie)`));
  let v = $state.raw<{ werte: Wertwechsel[]; fehlt: string[] } | null>(null);
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  void ladeKopievorschau(untrack(() => bogen), untrack(() => fassung)).then((x) => (v = x), (e) => (fehler = fehlertext(e)));
  async function kopiere() {
    if (laeuft || !name.trim()) return;
    laeuft = true;
    fehler = null;
    try {
      const id = await kopiereFest(bogen, fassung, name.trim());
      z.melde(`„${name.trim()}“ steht im Baukasten.`);
      onschliessen();
      z.flaeche.zeige(bogenseite(id));
    } catch (e) {
      fehler = fehlertext(e);
    }
    laeuft = false;
  }
</script>

<Fenster titel="Kopie erstellen" {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>Die Kopie ist ein ganz normaler Bogen, den du ändern kannst. Sie liegt zuerst im Baukasten und gehört zu keiner Kampagne. Mit „Zu den Charakteren“ machst du sie spielbar. Der eingefrorene Bogen bleibt, wie er ist.</p>
  <form id="kopiename" onsubmit={(e) => { e.preventDefault(); void kopiere(); }}><Textfeld beschriftung="Name" bind:wert={name} maxlength={80} /></form>
  {#if v}
    {#if v.werte.length}<p><strong>Nach den heutigen Regeln ändern sich diese Werte:</strong></p><Werteliste werte={v.werte} vorher="Eingefroren" nachher="Kopie" />{:else}<p>Nach den heutigen Regeln ändert sich kein Wert.</p>{/if}
    {#if v.fehlt.length}<p><strong>Das gibt es in den heutigen Regeln nicht mehr:</strong> {v.fehlt.join(", ")}</p>{/if}
  {:else if !fehler}<p class="leise">Die App rechnet nach …</p>{/if}
  {#snippet fuss()}<Knopf art="haupt" type="submit" form="kopiename" disabled={!v || laeuft || !name.trim()}>Kopie erstellen</Knopf><Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>{/snippet}
</Fenster>

<style>
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
  }
</style>
