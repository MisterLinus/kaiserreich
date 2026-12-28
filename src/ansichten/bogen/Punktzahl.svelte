<script lang="ts">
  // Die Zahl zwischen Minus und Plus, die man auch tippen kann (0.6.18). Sie
  // zählt alles mit, was schon da ist: Tiefer als das und höher als der
  // Höchstwert geht es nicht. Übernommen wird erst beim Verlassen des Felds
  // oder mit der Eingabetaste, also als eine einzige Änderung.
  import type { Rechnung } from "../../lib/kern";
  type Props = { name: string; /** Was dasteht. */ zahl: number; /** Was davon hier verteilt ist. */ punkte: number; preis: Rechnung["preise"][string] | undefined; onpunkte: (n: number) => void };
  let { name, zahl, punkte, preis, onpunkte }: Props = $props();
  const unten = $derived(zahl - punkte);
  const oben = $derived(Math.max(zahl, preis?.hoechstens != null ? zahl + preis.hoechstens - preis.gekauft : preis?.naechster == null ? zahl : 999));
  function uebernimm(feld: HTMLInputElement) {
    const n = /^\s*\d+\s*$/.test(feld.value) ? Math.min(oben, Math.max(unten, Number(feld.value))) : zahl;
    feld.value = String(n);
    if (n !== zahl) onpunkte(n - unten);
  }
</script>

<input type="text" inputmode="numeric" autocomplete="off" maxlength="3" aria-label={`${name}: Punkte`} title={`Zahl eintippen, ${unten} bis ${oben}`} value={zahl} onfocus={(e) => e.currentTarget.select()} onchange={(e) => uebernimm(e.currentTarget)} />

<style>
  input {
    box-sizing: border-box;
    width: 100%;
    min-width: 0;
    height: var(--ziel);
    padding: 0;
    border: var(--rahmen) solid transparent;
    border-bottom-color: var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    font-size: 1.15em;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  input:hover,
  input:focus {
    border-color: var(--bogen-linie, var(--rand));
    background: var(--flaeche-0);
  }
</style>
