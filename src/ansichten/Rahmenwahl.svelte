<script lang="ts">
  // Wahl eines der 18 Rahmen: je Stil eine Reihe mit den sechs Farben.
  import { FARBEN, RAHMEN, STILE } from "../lib/rahmen";

  let {
    wert,
    beschriftung,
    mitStandard = null,
    onwahl,
  }: {
    wert: string | null;
    beschriftung: string;
    /** Bietet zuerst „wie der Baum“ an (Wert null), mit diesem Namen. */
    mitStandard?: string | null;
    onwahl: (id: string | null) => void;
  } = $props();
</script>

<fieldset class="rahmenwahl">
  <legend>{beschriftung}</legend>
  {#if mitStandard}
    <label class="standard"><input type="radio" name="rahmen-{beschriftung}" checked={wert === null} onchange={() => onwahl(null)} /> {mitStandard}</label>
  {/if}
  {#each STILE as stil (stil.id)}
    <div class="reihe" role="group" aria-label={stil.name}>
      <span class="stil">{stil.name}</span>
      {#each FARBEN as farbe (farbe.id)}
        {@const r = RAHMEN.find((x) => x.id === `${stil.id}-${farbe.id}`)!}
        <label class="wahl" class:gewaehlt={wert === r.id} title={r.name}>
          <input type="radio" name="rahmen-{beschriftung}" value={r.id} checked={wert === r.id} onchange={() => onwahl(r.id)} aria-label={r.name} />
          <img src="/rahmen/{r.id}.png" alt="" loading="lazy" />
        </label>
      {/each}
    </div>
  {/each}
</fieldset>

<style>
  .rahmenwahl {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  legend {
    padding: 0 var(--abstand-1);
    font-weight: 600;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1);
    align-items: center;
  }
  .stil {
    width: 9rem;
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .wahl {
    position: relative;
    display: grid;
    place-items: center;
    width: 3rem;
    height: 4rem;
    border: var(--rahmen) solid transparent;
    border-radius: var(--ecke-1);
    cursor: pointer;
  }
  .wahl.gewaehlt {
    border-color: var(--akzent);
    background: var(--flaeche-2);
  }
  .wahl:focus-within {
    outline: 2px solid var(--akzent);
    outline-offset: 2px;
  }
  .wahl input {
    position: absolute;
    opacity: 0;
    pointer-events: none;
  }
  .wahl img {
    width: 100%;
    height: 100%;
    object-fit: contain;
  }
  .standard {
    display: inline-flex;
    gap: var(--abstand-1);
    align-items: center;
  }
</style>
