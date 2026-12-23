<script lang="ts">
  // Ein Schieberegler mit Beschriftung und angezeigtem Wert. Beim Ziehen
  // zeigt er den Wert sofort, gemeldet wird erst beim Loslassen.
  type Props = {
    beschriftung: string;
    wert: number;
    min?: number;
    max?: number;
    schritt?: number;
    einheit?: string;
    onchange: (wert: number) => void;
  };
  let { beschriftung, wert, min = 0, max = 100, schritt = 1, einheit = "", onchange }: Props = $props();
  let ziehend = $state<number | null>(null);
  const zeige = $derived(ziehend ?? wert);
  const anteil = $derived(((zeige - min) / Math.max(1, max - min)) * 100);
</script>

<label class="regler zeile">
  <span class="kopf"><span>{beschriftung}</span><output>{zeige}{einheit ? ` ${einheit}` : ""}</output></span>
  <input
    type="range"
    aria-label={beschriftung}
    aria-valuetext={`${zeige}${einheit ? ` ${einheit}` : ""}`}
    {min}
    {max}
    step={schritt}
    value={wert}
    style:--anteil={`${anteil}%`}
    oninput={(ereignis) => (ziehend = Number(ereignis.currentTarget.value))}
    onchange={(ereignis) => {
      const neu = Number(ereignis.currentTarget.value);
      ziehend = null;
      onchange(neu);
    }}
  />
</label>

<style>
  .regler {
    --anteil: 0%;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .kopf {
    display: flex;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  output {
    color: var(--text);
    font-variant-numeric: tabular-nums;
  }
  input {
    width: 100%;
    min-height: var(--ziel);
    margin: 0;
    background: transparent;
    cursor: pointer;
    appearance: none;
  }
  input::-webkit-slider-runnable-track {
    height: 0.375rem;
    border-radius: var(--ecke-rund);
    background: linear-gradient(to right, var(--akzent) var(--anteil), var(--flaeche-3) var(--anteil));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 1.25rem;
    height: 1.25rem;
    margin-top: -0.4375rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    /* Im dunklen Design hell, sonst verschwindet er auf dem dunklen Grund. */
    background: light-dark(var(--flaeche-1), var(--text));
    box-shadow: var(--schatten-1);
  }
  input::-moz-range-track {
    height: 0.375rem;
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
  }
  input::-moz-range-progress {
    height: 0.375rem;
    border-radius: var(--ecke-rund);
    background: var(--akzent);
  }
  input::-moz-range-thumb {
    width: 1.25rem;
    height: 1.25rem;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: light-dark(var(--flaeche-1), var(--text));
  }
</style>
