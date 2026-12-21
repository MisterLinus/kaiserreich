<script lang="ts">
  // „Hinweise auf neue Inhalte“ (Schritt 12d): wie lange ein Hinweis unten
  // rechts stehen bleibt. Gilt nur für dieses Gerät.
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import { fehlertext, HINWEISDAUERN, setzeHinweisdauer } from "../lib/kern";
  import { dauertext } from "../lib/livehinweise";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let fehler = $state<string | null>(null);
  const moeglichkeiten = HINWEISDAUERN.map((s) => ({ wert: s as number, anzeige: dauertext(s) }));

  async function waehle(sekunden: number) {
    fehler = null;
    const vorher = z.hinweisdauer;
    z.hinweisdauer = sekunden;
    try {
      const neu = await setzeHinweisdauer(sekunden);
      z.hinweisdauer = neu.hinweisdauer ?? sekunden;
    } catch (e) {
      z.hinweisdauer = vorher;
      fehler = fehlertext(e);
    }
  }
</script>

<Karte titel="Hinweise auf neue Inhalte">
  <p class="leise">
    Gibt deine Spielleitung etwas frei oder ändert etwas, das du sehen darfst, erscheint unten rechts „Neue Inhalte verfügbar“. Nach einem
    Klick darauf kommt jede weitere Neuigkeit als kurzer Hinweis, höchstens einer je Artikel in zehn Minuten.
  </p>
  <Auswahl
    beschriftung="Ein Hinweis bleibt stehen"
    wert={z.hinweisdauer}
    {moeglichkeiten}
    onchange={(e) => waehle(Number((e.currentTarget as HTMLSelectElement).value))}
    data-testid="hinweisdauer"
  />
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
</Karte>
