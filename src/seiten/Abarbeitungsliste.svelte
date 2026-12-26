<script lang="ts">
  // Alles Unsichere aus eingelesenen alten Bögen auf einer Seite (0.6.6).
  import { untrack } from "svelte";
  import Pruefbogen from "../ansichten/Pruefbogen.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { bogenansicht as wie } from "../lib/bogenansicht.svelte";
  import { bogenliste as alle } from "../lib/bogenliste.svelte";
  import { regelbuch as buch } from "../lib/regelbuch.svelte";
  import { CHARAKTERE } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  $effect(() => buch.oeffne());
  $effect(() => alle.oeffne(untrack(() => z.darfRegeln)));
  // Nach dem Namen: Beim Abhaken springt sonst der gerade geänderte Bogen nach oben.
  const boegen = $derived((alle.karten ?? []).filter((k) => k.offen).sort((a, b) => a.name.localeCompare(b.name, "de") || a.id.localeCompare(b.id)));
  const punkte = $derived(boegen.reduce((s, k) => s + (k.offen ?? 0), 0));
</script>

<div class="bogenstil seite {wie.groesse}">
  {#if alle.fehler}<Hinweis art="fehler">{alle.fehler}</Hinweis>{/if}
  {#if boegen.length}
    <p>Das hat die App beim Einlesen alter Bögen nur vermutet oder nicht verstanden: {punkte === 1 ? "ein Punkt" : `${punkte} Punkte`} in {boegen.length === 1 ? "einem Bogen" : `${boegen.length} Bögen`}. Ändere, was nicht stimmt, und hake die Zeile ab. Bis dahin gilt am Bogen das Vermutete.</p>
    {#each boegen as k (k.id)}<Pruefbogen id={k.id} name={k.name} onfertig={() => void alle.lade()} />{/each}
  {:else if alle.karten}
    <p>Hier ist nichts zu tun. Was beim Einlesen eines alten Bogens unsicher ist, steht danach hier.</p>
    <div><Knopf onclick={() => z.flaeche.zeige(CHARAKTERE)}>Zu den Charakteren</Knopf></div>
  {/if}
</div>

<style>
  .seite {
    display: grid;
    gap: var(--abstand-4);
  }
  p {
    margin: 0;
  }
</style>
