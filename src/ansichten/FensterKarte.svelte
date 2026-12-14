<script lang="ts">
  import Auswahl from "../design/Auswahl.svelte";
  import Karte from "../design/Karte.svelte";
  import Schalter from "../design/Schalter.svelte";
  import type { Fenstermodus } from "../lib/kern";
  import { BEFEHLE, tasteFuer } from "../lib/tasten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const MODI: { wert: Fenstermodus; anzeige: string }[] = [
    { wert: "fenster", anzeige: "Fenster" },
    { wert: "randlos", anzeige: "Randlos" },
    { wert: "vollbild", anzeige: "Vollbild" },
  ];
  const ERKLAERUNG: Record<Fenstermodus, string> = {
    fenster: "Ein gewöhnliches Fenster. Größe und Platz bestimmst du selbst.",
    randlos:
      "Füllt den Bildschirm, die Taskleiste von Windows bleibt sichtbar. Die Fensterleiste bleibt oben stehen. Verkleinerst du das Fenster oder ziehst es herunter, gilt wieder „Fenster“.",
    vollbild: "Füllt den ganzen Bildschirm. Die Fensterleiste erscheint, wenn du den oberen Rand berührst.",
  };
  const vollbildTaste = $derived(tasteFuer(BEFEHLE.find((b) => b.id === "ansicht.vollbild")!, z.kuerzel));
</script>

<Karte titel="Fenster">
  <Auswahl
    beschriftung="Darstellung"
    wert={z.modus}
    moeglichkeiten={MODI}
    onchange={(e) => z.setzeModus(e.currentTarget.value as Fenstermodus)}
  />
  <p class="leise">{ERKLAERUNG[z.modus]}</p>
  {#if vollbildTaste}
    <p class="leise klein">Mit {vollbildTaste} wechselst du jederzeit ins Vollbild und zurück.</p>
  {/if}
  {#if !z.hauptfenster}
    <p class="leise klein">In diesem gelösten Fenster gilt die Wahl nur, bis du es schließt.</p>
  {/if}
  <Schalter beschriftung="Seitenleiste anzeigen" an={z.seitenleiste} onchange={() => z.schalteSeitenleiste()} />
  <Schalter
    beschriftung="Gelöste Fenster beim nächsten Start wieder öffnen"
    an={z.geloesteMerken}
    onchange={(an) => z.setzeGeloesteMerken(an)}
  />
  <p class="leise">
    Die App merkt sich, auf welchem Bildschirm und an welcher Stelle ihre Fenster standen. Ist ein Bildschirm beim nächsten Start
    nicht angeschlossen, erscheinen die Fenster auf dem Hauptbildschirm.
  </p>
</Karte>
