<script lang="ts">
  // Schalter und Lautstärke für die Klänge der Werkzeuge (0.6.12). Gilt für dieses Gerät.
  import Schalter from "../../design/Schalter.svelte";
  import { klaenge } from "../../lib/klaenge.svelte";

  /** `teppich`: Es gibt auch einen Klangteppich, wie auf der Sternkarte. */
  let { teppich = false }: { teppich?: boolean } = $props();
</script>

<div class="klang">
  <Schalter beschriftung="Klänge" bind:an={() => klaenge.an, (v) => (klaenge.stelle({ an: v }), v && klaenge.spiele("stern"))} />
  {#if teppich}<Schalter beschriftung="Klangteppich" bind:an={() => klaenge.teppich, (v) => klaenge.stelle({ teppich: v })} />{/if}
  {#if klaenge.an || (teppich && klaenge.teppich)}
    <label>
      <span>Lautstärke</span>
      <input type="range" min="0" max="100" step="5" value={klaenge.laut} oninput={(e) => klaenge.stelle({ laut: Number(e.currentTarget.value) })} onchange={() => klaenge.spiele("stern")} />
    </label>
  {/if}
</div>

<style>
  .klang {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  label {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  input {
    width: 8rem;
    accent-color: var(--akzent-text);
  }
</style>
