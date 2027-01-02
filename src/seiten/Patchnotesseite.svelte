<script lang="ts">
  // „Patch-Notes“ (0.6.29): die laufende Version ganz, darunter alle älteren
  // eingeklappt. Die Texte stecken in der App, es geht also auch ohne Internet.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Patchnotes from "../design/Patchnotes.svelte";
  import { ladePatchnotes } from "../lib/kern";

  let versionen = $state<{ version: string; notizen: string }[] | null>(null);
  let fehler = $state("");
  // Erst beim Aufklappen entsteht der Text, sonst stünden über sechzig auf einmal da.
  let gesehen = $state<Record<string, boolean>>({});
  ladePatchnotes().then(
    (v) => (versionen = v),
    (e) => (fehler = String(e)),
  );
</script>

<h2>Patch-Notes</h2>
{#if fehler}
  <Hinweis art="fehler">Die Patch-Notes ließen sich nicht laden: {fehler}</Hinweis>
{:else if versionen?.length}
  {@const [laufend, ...aeltere] = versionen}
  <Karte titel={`Version ${laufend.version}`}>
    <Patchnotes text={laufend.notizen} ganz />
  </Karte>
  <Karte titel="Ältere Versionen">
    {#each aeltere as v (v.version)}
      <details ontoggle={(e) => e.currentTarget.open && (gesehen[v.version] = true)}>
        <summary>Version {v.version}</summary>
        {#if gesehen[v.version]}<Patchnotes text={v.notizen} ganz />{/if}
      </details>
    {/each}
  </Karte>
{/if}

<style>
  summary {
    min-height: var(--ziel);
    align-content: center;
    cursor: pointer;
    font-weight: 600;
  }
</style>
