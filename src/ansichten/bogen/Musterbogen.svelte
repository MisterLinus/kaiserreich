<script lang="ts">
  // Ein erfundener Bogen in einem Stil (0.6.27), aus denselben Bausteinen und
  // Bildern wie ein echter. Zum Anklicken ist hier nichts.
  import Bildnis from "./Bildnis.svelte";
  import Bogenblock from "./Bogenblock.svelte";
  import Werteblock from "./Werteblock.svelte";
  import { stilklasse } from "../../lib/bogenstil";
  import type { Bogen, Rechnung } from "../../lib/kern";
  let { stil }: { stil: string | undefined } = $props();
  const bogen: Bogen = { formatversion: 1, id: "muster", name: "Mira Muster" };
  const wert = (id: string, name: string, zahl: number): Rechnung["werte"][number] => ({ id, name, gruppe: "", zahl, genau: String(zahl), teile: [], gedeckelt: null, uebernommen: false, vorteil: 0 });
  const GRUND = [wert("m1", "Mut", 14), wert("m2", "Kraft", 12), wert("m3", "Gespür", 15), wert("m4", "Wissen", 11)];
  const KAMPF = [wert("m5", "Angriff", 9), wert("m6", "Abwehr", 7), wert("m7", "Tempo", 5)];
  const FARBE: Record<string, string> = { m1: "rot", m2: "dunkelrot", m3: "dunkelgruen", m4: "blau", m5: "rot", m6: "dunkelblau", m7: "gelb" };
  const farbe = (id: string) => FARBE[id];
</script>

<div class="bogenstil klein muster {stilklasse(stil)}" role="img" aria-label="Musterbogen">
  <div class="kopf" aria-hidden="true">
    <span class="portraet"><Bildnis bild={null} name={bogen.name} klein /></span>
    <div><div class="name">{bogen.name}</div><p>Level 7, ein erfundener Charakter</p></div>
  </div>
  <div aria-hidden="true"><Bogenblock titel="Grundwerte"><Werteblock form="plakette" werte={GRUND} {bogen} {farbe} /></Bogenblock></div>
  <div aria-hidden="true"><Bogenblock titel="Kampfwerte"><Werteblock form="schild" werte={KAMPF} {bogen} {farbe} /></Bogenblock></div>
</div>

<style>
  .muster {
    display: grid;
    align-content: start;
    gap: var(--abstand-2);
    padding: var(--abstand-2) var(--abstand-3) var(--abstand-3);
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-1);
    background: var(--bogen-grundbild) center top / 900px auto var(--bogen-grund);
  }
  .kopf {
    display: grid;
    grid-template-columns: 4.5rem 1fr;
    align-items: center;
    gap: var(--abstand-3);
  }
  .portraet {
    display: block;
  }
  .name {
    font-family: var(--bogen-schrift-titel);
    font-size: 2em;
    line-height: 1.1;
  }
  p {
    margin: 0;
    color: var(--akzent-text);
  }
</style>
