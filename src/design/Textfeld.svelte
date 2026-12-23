<script lang="ts">
  import type { HTMLInputAttributes } from "svelte/elements";

  type Props = Omit<HTMLInputAttributes, "value"> & {
    beschriftung: string;
    wert?: string;
  };
  let { beschriftung, wert = $bindable(""), ...rest }: Props = $props();
</script>

<label class="feld">
  <span>{beschriftung}</span>
  <input bind:value={wert} {...rest} />
</label>

<style>
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  input {
    min-height: var(--ziel);
    width: 100%;
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
  }
  input:disabled {
    opacity: 0.6;
    cursor: not-allowed;
  }
  input::placeholder {
    color: var(--text-leise);
    opacity: 0.7;
  }
</style>
