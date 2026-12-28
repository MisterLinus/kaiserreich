<script lang="ts">
  // Ein Zähler am Bogen (0.6.3): Leben, Mana, Schild. Tippen, plus, minus.
  // „+5“ und „-5“ rechnen vom Stand aus, eine Zahl ohne Zeichen setzt ihn.
  import type { Snippet } from "svelte";
  type Props = { name: string; aktuell: number; hoechstens?: number | null; onsetze: (n: number) => void; onherkunft?: () => void; children?: Snippet };
  let { name, aktuell, hoechstens = null, onsetze, onherkunft, children }: Props = $props();
  // Wer gerade tippt, dem nimmt eine Änderung von der anderen Seite die Zahl
  // nicht weg. Danach steht der neue Stand da (0.6.10).
  let feld = $state<HTMLInputElement>();
  let tippt = $state(false);
  $effect(() => {
    if (feld && !tippt) feld.value = String(aktuell);
  });
  // Kam die Änderung nicht von hier, leuchtet der Zähler kurz auf.
  let frisch = $state(false);
  let selbst = 0;
  let zuvor: number | undefined;
  $effect(() => {
    const jetzt = aktuell;
    const fremd = zuvor !== undefined && zuvor !== jetzt && Date.now() - selbst > 3000;
    zuvor = jetzt;
    if (!fremd) return;
    frisch = true;
    const uhr = setTimeout(() => (frisch = false), 2500);
    return () => clearTimeout(uhr);
  });
  function setze(n: number) {
    selbst = Date.now();
    onsetze(n);
  }
  function lies(feld: HTMLInputElement) {
    const t = feld.value.trim().replace("−", "-");
    const n = Number(t);
    if (t && Number.isInteger(n) && Math.abs(n) < 100000) {
      const neu = /^[+-]/.test(t) ? aktuell + n : n;
      if (neu !== aktuell) setze(neu);
    }
    feld.value = String(aktuell);
  }
</script>

<div class="vorrat" class:frisch role="group" aria-label={name}>
  {#if onherkunft}<button type="button" class="titel" onclick={onherkunft} aria-label={`${name}, höchstens ${hoechstens}. Herkunft zeigen`}>{name}</button>{:else}<span class="titel">{name}</span>{/if}
  <span class="zaehler">
    <button type="button" aria-label={`${name}: eins weniger`} onclick={() => setze(aktuell - 1)}>−</button>
    <input type="text" inputmode="numeric" bind:this={feld} aria-label={`${name}, Stand`} title="Zahl eintippen, oder +5 und -5 zum Rechnen" onfocus={(e) => ((tippt = true), e.currentTarget.select())} onblur={() => (tippt = false)} onchange={(e) => lies(e.currentTarget)} onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()} />
    {#if hoechstens !== null}<span class="von">/ {hoechstens}</span>{/if}
    <button type="button" aria-label={`${name}: eins mehr`} onclick={() => setze(aktuell + 1)}>+</button>
  </span>
  {@render children?.()}
</div>

<style>
  .vorrat {
    border-radius: var(--ecke-1);
    transition: box-shadow 0.4s;
  }
  .frisch {
    box-shadow: 0 0 0 2px var(--akzent);
  }
  .vorrat {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-2);
  }
  .titel {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    font-weight: 600;
  }
  button.titel {
    cursor: pointer;
    text-decoration: underline dotted;
    text-underline-offset: 3px;
  }
  .zaehler {
    display: inline-flex;
    align-items: center;
    border: var(--rahmen) solid var(--bogen-linie);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
  }
  .zaehler button {
    width: var(--ziel);
    height: var(--ziel);
    border: 0;
    border-radius: 50%;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .zaehler button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 30%, transparent);
  }
  input {
    width: 3.2ch;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 1.25em;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    text-align: center;
  }
  .von {
    color: var(--text-leise);
  }
</style>
