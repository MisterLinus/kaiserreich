<script lang="ts">
  // Was sich an einem Charakter ändert (0.6.26): Name, vorher, nachher.
  import type { Wertwechsel } from "../lib/kern";
  let { werte, vorher = "Vorher", nachher = "Nachher" }: { werte: Wertwechsel[]; vorher?: string; nachher?: string } = $props();
</script>

<div class="rollt">
  <table>
    <thead><tr><th scope="col">Wert</th><th scope="col">{vorher}</th><th scope="col">{nachher}</th></tr></thead>
    <tbody>{#each werte as [name, alt, neu], i (i)}<tr><th scope="row">{name}</th><td>{alt || "nicht da"}</td><td>{neu || "fällt weg"}</td></tr>{/each}</tbody>
  </table>
</div>

<style>
  .rollt {
    max-height: 20rem;
    overflow: auto;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    padding: var(--abstand-1) var(--abstand-2);
    border-bottom: var(--rahmen) solid var(--bogen-linie, var(--rand));
    text-align: left;
    vertical-align: top;
  }
  tbody th {
    font-weight: 400;
  }
</style>
