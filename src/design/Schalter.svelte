<script lang="ts">
  type Props = {
    beschriftung: string;
    an?: boolean;
    disabled?: boolean;
    onchange?: (an: boolean) => void;
    /** Wenn dieselbe Beschriftung mehrmals dasteht, etwa mit dem Namen der Datei. */
    "aria-label"?: string;
  };
  let { beschriftung, an = $bindable(false), disabled = false, onchange, "aria-label": ansage }: Props = $props();
</script>

<label class="schalter zeile">
  <input type="checkbox" role="switch" aria-label={ansage} bind:checked={an} {disabled} onchange={() => onchange?.(an)} />
  <span class="bahn" aria-hidden="true"></span>
  <span>{beschriftung}</span>
  <!-- Zustand in Worten, nicht nur in Farbe. -->
  <span class="leise klein zustand">{an ? "an" : "aus"}</span>
</label>

<style>
  .schalter {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-3);
    min-height: var(--ziel);
    cursor: pointer;
  }
  /* In der Liste der Einstellungen steht der Name links, der Schalter rechts. */
  :global(.alsliste:not(.offen):not(.gross) .innen) .schalter.schalter.schalter {
    grid-template-columns: minmax(0, 1fr) auto 14.75rem;
  }
  :global(.alsliste:not(.offen):not(.gross)) .bahn {
    order: 1;
  }
  :global(.alsliste:not(.offen):not(.gross)) .zustand {
    order: 2;
  }
  .zustand {
    flex: none;
    white-space: nowrap;
  }
  input {
    position: absolute;
    opacity: 0;
    width: 0;
    height: 0;
  }
  .bahn {
    position: relative;
    flex: none;
    width: 2.75rem;
    height: 1.5rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    transition: background var(--tempo);
  }
  .bahn::after {
    content: "";
    position: absolute;
    top: 50%;
    left: 0.15rem;
    width: 1.1rem;
    height: 1.1rem;
    border-radius: var(--ecke-rund);
    background: var(--text);
    transform: translateY(-50%);
    transition: left var(--tempo);
  }
  input:checked + .bahn {
    background: var(--akzent);
    border-color: transparent;
  }
  input:checked + .bahn::after {
    left: calc(100% - 1.25rem);
    background: var(--auf-akzent);
  }
  input:focus-visible + .bahn {
    outline: var(--fokusbreite) solid var(--fokus);
    outline-offset: 2px;
  }
</style>
