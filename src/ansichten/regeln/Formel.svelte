<script lang="ts">
  // Die Glieder einer Formel ändern: Faktor mal Wert, oder nur eine Zahl.
  import Knopf from "../../design/Knopf.svelte";
  import type { Regelglied } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { nameVon } from "../../lib/regelwerk";
  import Zahlfeld from "./Zahlfeld.svelte";

  let { glieder = $bindable(), quellen }: { glieder: Regelglied[]; quellen: { wert: string; anzeige: string }[] } = $props();
  const alle = (von: string | undefined) => (!von || quellen.some((q) => q.wert === von) ? quellen : [...quellen, { wert: von, anzeige: nameVon(von, buch.finde) }]);
</script>

<ul>
  {#each glieder as g, i (i)}
    <li>
      <Zahlfeld name={`Faktor ${i + 1}`} bind:wert={() => g.faktor, (w) => (glieder[i] = { ...g, faktor: w })} />
      <span aria-hidden="true">×</span>
      <select aria-label={`Wert ${i + 1}`} value={g.von ?? ""} onchange={(e) => (glieder[i] = { ...g, von: e.currentTarget.value })}>
        <option value="">(feste Zahl)</option>
        {#each alle(g.von) as q (q.wert)}<option value={q.wert}>{q.anzeige}</option>{/each}
      </select>
      <Knopf art="still" aria-label={`Glied ${i + 1} entfernen`} onclick={() => (glieder = glieder.filter((_, j) => j !== i))}>Entfernen</Knopf>
    </li>
  {/each}
</ul>
<Knopf onclick={() => (glieder = [...glieder, { faktor: 1 }])}>Glied hinzufügen</Knopf>

<style>
  ul {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2);
  }
</style>
