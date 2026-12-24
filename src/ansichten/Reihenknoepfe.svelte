<script lang="ts">
  // Zwei kleine Knöpfe, die einen Eintrag um einen Platz verschieben: der Weg
  // über die Tastatur zur eigenen Reihenfolge.
  import { schritt } from "../lib/leseordner";

  type Props = { liste: string[]; eintrag: string; name: string; quer?: boolean; onvor: (vor: string | null) => void };
  let { liste, eintrag, name, quer = false, onvor }: Props = $props();
  const zurueck = $derived(schritt(liste, eintrag, -1));
  const weiter = $derived(schritt(liste, eintrag, 1));
</script>

<span class="reihe">
  <button type="button" disabled={zurueck === undefined} aria-label={`${name} nach vorn`} title="Nach vorn" onclick={() => onvor(zurueck!)}>{quer ? "◂" : "▴"}</button>
  <button type="button" disabled={weiter === undefined} aria-label={`${name} nach hinten`} title="Nach hinten" onclick={() => onvor(weiter!)}>{quer ? "▸" : "▾"}</button>
</span>

<style>
  .reihe {
    display: inline-flex;
  }
  button {
    min-width: 1.6rem;
    min-height: 1.6rem;
    padding: 0;
    border: 0;
    border-radius: var(--ecke-1);
    background: none;
    color: var(--text-leise);
    font: inherit;
    cursor: pointer;
  }
  button:hover:not(:disabled) {
    background: var(--flaeche-2);
    color: var(--text);
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
