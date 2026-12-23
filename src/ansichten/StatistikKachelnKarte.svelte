<script lang="ts">
  // Welche Kacheln die Seite „Statistiken“ zeigt (Schritt 13), als Schalter
  // für den Einrichtungsassistenten (Schritt 15). Reihenfolge und Weiteres
  // stellt man auf der Seite selbst ein; beides schreibt dieselbe Einstellung.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import { fehlertext, setzeStatistikkacheln } from "../lib/kern";
  import { KACHELN, mitVerborgenen, sichtbareKacheln } from "../lib/statistik";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const sl = $derived(z.rolle === "admin");
  const sichtbar = $derived(sichtbareKacheln(z.statistikkacheln, sl));
  // Was es vorerst nicht gibt, bekommt keinen Schalter: Er bliebe ohne Wirkung.
  const moeglich = $derived(KACHELN.filter((k) => !k.vorerstAus && (sl || !k.nurSpielleitung)));
  let fehler = $state<string | null>(null);

  async function schalte(id: string, an: boolean) {
    const neu = an ? [...sichtbar, id] : sichtbar.filter((k) => k !== id);
    const vorher = z.statistikkacheln;
    const wert = mitVerborgenen(z.statistikkacheln, neu, sl);
    z.statistikkacheln = wert;
    fehler = null;
    try {
      z.statistikkacheln = (await setzeStatistikkacheln(wert)).statistikkacheln ?? null;
    } catch (e) {
      z.statistikkacheln = vorher;
      fehler = fehlertext(e);
    }
  }
</script>

<Karte titel="Kacheln der Statistik-Seite">
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="spalten">
    {#each moeglich as k (k.id)}
      <Schalter beschriftung={k.name} an={sichtbar.includes(k.id)} onchange={(an) => schalte(k.id, an)} />
    {/each}
  </div>
  <p class="leise klein">Die Reihenfolge stellst du auf der Seite „Statistiken“ unter „Kacheln anpassen“ ein.</p>
</Karte>

<style>
  .spalten {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr));
    gap: 0 var(--abstand-4);
  }
</style>
