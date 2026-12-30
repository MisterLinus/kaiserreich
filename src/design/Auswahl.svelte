<script lang="ts" generics="W extends string | number">
  import type { HTMLSelectAttributes } from "svelte/elements";

  type Props = Omit<HTMLSelectAttributes, "value"> & {
    beschriftung: string;
    wert: W;
    moeglichkeiten: { wert: W; anzeige: string; /** Zu sehen, aber gerade nicht wählbar. */ zu?: boolean }[];
    /** Keine Einstellung, sondern Teil eines Ablaufs: bekommt keine eigene Zeile in der Liste der Einstellungen. */
    nebenbei?: boolean;
  };
  let { beschriftung, wert = $bindable(), moeglichkeiten, nebenbei = false, ...rest }: Props = $props();
</script>

<label class="feld" class:zeile={!nebenbei}>
  <span>{beschriftung}</span>
  <select bind:value={wert} {...rest}>
    {#each moeglichkeiten as m (m.wert)}
      <option value={m.wert} disabled={m.zu}>{m.anzeige}</option>
    {/each}
  </select>
</label>

<style>
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  select {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    cursor: pointer;
  }
</style>
