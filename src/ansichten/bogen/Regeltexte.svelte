<script lang="ts">
  // Die Spielregeln zum Nachschlagen (0.6.3), am Bogen und für Spieler (0.6.4).
  import Textfeld from "../../design/Textfeld.svelte";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import Regeltext from "../regeln/Regeltext.svelte";
  import { gruppenname, passt } from "../../lib/regelwerk";
  let suche = $state("");
  const regeln = $derived(buch.eintraege.filter((e) => (e.liste === "regel" || e.liste === "ablauf") && (!suche.trim() || passt(e, suche.trim()))));
  const gruppen = $derived([...new Set(regeln.map((e) => e.gruppe ?? ""))].map((g) => ({ g, regeln: regeln.filter((e) => (e.gruppe ?? "") === g) })));
</script>

<div data-zuerst><Textfeld beschriftung="Suchen" type="search" bind:wert={suche} placeholder="Wort im Text" /></div>
{#each gruppen as { g, regeln } (g)}
  <section>
    <h3>{gruppenname(g, buch.finde) || "Abläufe"}</h3>
    {#each regeln as e (e.id)}<details open={!!suche.trim()}><summary>{e.name}</summary><Regeltext text={[e.text, e.erklaerung].filter(Boolean).join("\n")} bunt={e.felder?.Farben} /></details>{/each}
  </section>
{:else}<p class="leise">Dazu steht nichts in den Regeln.</p>{/each}

<style>
  h3 {
    margin: 0;
    color: var(--akzent-text);
    font-size: 1em;
  }
  p {
    margin: 0 0 var(--abstand-2);
    white-space: pre-line;
  }
  details {
    border-top: var(--rahmen) solid var(--rand);
  }
  summary {
    padding: var(--abstand-1) 0;
    font-weight: 600;
    cursor: pointer;
  }
</style>
