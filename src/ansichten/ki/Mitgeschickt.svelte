<script lang="ts">
  // Welche Artikel mitgehen und warum (0.5.0, Schritt 3), vor dem Start und
  // im Bericht.
  import type { Kiausgelassen, Kimitgeschickt } from "../../lib/kern";
  import { artikelseite } from "../../lib/wiki.svelte";
  import { holeZustand } from "../../lib/zustand.svelte";
  import { geheZu, GRUENDE } from "./texte";

  let { titel, artikel, ausgelassen, entscheidungen = 0, bereich = null }: {
    titel: string;
    artikel: Kimitgeschickt[];
    ausgelassen: Kiausgelassen[];
    entscheidungen?: number;
    /** Damit werden die Namen zu Verweisen. */
    bereich?: string | null;
  } = $props();

  const z = holeZustand();
  const teuer = $derived(ausgelassen.filter((a) => a.warum === "zu_teuer"));
  const unlesbar = $derived(ausgelassen.filter((a) => a.warum === "unlesbar"));
  const namen = (liste: Kiausgelassen[]) => liste.map((a) => a.titel || a.kennung).join(", ");
</script>

<details>
  <summary>{titel}</summary>
  <ul data-welt={bereich}>
    {#each artikel as a (a.kennung)}
      <li>
        {#if bereich}<a href="#{artikelseite(bereich, a.kennung)}" data-artikel={a.kennung} onclick={(e) => geheZu(z, bereich, a.kennung, e)}>{a.titel}</a>{:else}<span>{a.titel}</span>{/if}
        <span class="leise">{GRUENDE[a.grund]}</span>
        {#if a.geheim}<span class="marke">mit Geheimem</span>{/if}
      </li>
    {/each}
  </ul>
  {#if entscheidungen}<p>{entscheidungen === 1 ? "Dazu eine Entscheidung aus deinem Archiv." : `Dazu ${entscheidungen} Entscheidungen aus deinem Archiv.`}</p>{/if}
</details>
{#if teuer.length}<p class="leise">Zu teuer geworden, deshalb nicht dabei: {namen(teuer)}</p>{/if}
{#if unlesbar.length}<p class="leise">Nicht lesbar, deshalb nicht dabei: {namen(unlesbar)}</p>{/if}

<style>
  summary {
    cursor: pointer;
  }
  ul {
    margin: var(--abstand-2) 0 0;
    padding-left: var(--abstand-5);
    max-height: 16rem;
    overflow: auto;
  }
  p {
    margin: 0;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .marke {
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-3);
    font-size: var(--text-klein);
  }
</style>
