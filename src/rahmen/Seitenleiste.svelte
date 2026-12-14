<script lang="ts">
  // Die Seitenleiste führt zu den Seiten der App. Ein Klick zeigt die Seite
  // im aktuellen Tab; mit Strg oder der mittleren Maustaste entsteht ein
  // neuer Tab. Die Kategorien des Wikis kommen hier dazu, sobald es sie gibt.
  import { bereichsseite, EINSTELLUNGEN, GESICHERTES, PAPIERKORB, START } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ARTEN = { welt: "Welt", kampagne: "Kampagne", schreibprojekt: "Schreibprojekt" } as const;

  const offene = $derived(z.bereiche.flatMap((b) => {
    const seite = bereichsseite(b);
    return seite ? [{ seite, titel: b.name, zusatz: b.art ? ARTEN[b.art] : "" }] : [];
  }));

  function gehe(seite: string, ereignis: MouseEvent) {
    if (ereignis.ctrlKey || ereignis.button === 1) z.flaeche.oeffne(seite);
    else z.flaeche.zeige(seite);
  }
</script>

{#snippet eintrag(seite: string, titel: string, zusatz: string)}
  <li>
    <button
      type="button"
      aria-current={z.flaeche.aktiveSeite === seite ? "page" : undefined}
      onclick={(e) => gehe(seite, e)}
      onauxclick={(e) => e.button === 1 && gehe(seite, e)}
    >
      <span class="name">{titel}</span>
      {#if zusatz}<span class="zusatz">{zusatz}</span>{/if}
    </button>
  </li>
{/snippet}

<nav aria-label="Seitenleiste">
  <h2>Allgemein</h2>
  <ul>
    <li><button type="button" onclick={() => z.zumMenue()}><span class="name">Hauptmenü</span></button></li>
    {@render eintrag(START, "Übersicht", "")}
    {@render eintrag(EINSTELLUNGEN, "Einstellungen", "")}
    {@render eintrag(GESICHERTES, "Gesichertes", "")}
    {@render eintrag(PAPIERKORB, "Papierkorb", "")}
  </ul>

  <h2>Arbeitsbereiche</h2>
  {#if offene.length === 0}
    <p class="leise klein">Noch keiner vorhanden.</p>
  {:else}
    <ul>
      {#each offene as o (o.seite)}
        {@render eintrag(o.seite, o.titel, o.zusatz)}
      {/each}
    </ul>
  {/if}
</nav>

<style>
  nav {
    flex: none;
    width: min(var(--seitenleiste), 40vw);
    padding: var(--abstand-3) var(--abstand-2);
    overflow-y: auto;
    background: color-mix(in oklab, var(--flaeche-1) 80%, transparent);
    border-right: var(--rahmen) solid var(--rand);
  }
  h2 {
    margin: var(--abstand-3) var(--abstand-2) var(--abstand-1);
    font-family: var(--schrift-text);
    font-size: var(--text-klein);
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-leise);
  }
  h2:first-child {
    margin-top: 0;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  p {
    margin: 0 var(--abstand-2);
  }
  button {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-3);
    border: 0;
    border-radius: var(--ecke-1);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background var(--tempo);
  }
  button:hover {
    background: var(--flaeche-2);
  }
  button[aria-current="page"] {
    background: var(--flaeche-3);
    box-shadow: inset 3px 0 0 var(--akzent);
  }
  .name {
    flex: 1;
    min-width: 0;
  }
  .zusatz {
    font-size: var(--text-klein);
    color: var(--text-leise);
    white-space: nowrap;
  }
</style>
