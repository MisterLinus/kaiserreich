<script lang="ts">
  // Die Einstellungen. Der volle Umfang mit Einrichtungsassistent folgt in
  // Schritt 6; bis dahin stehen hier die Karten, die es schon gibt.
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import BausteineKarte from "../ansichten/BausteineKarte.svelte";
  import FensterKarte from "../ansichten/FensterKarte.svelte";
  import MenueKarte from "../ansichten/MenueKarte.svelte";
  import TastenKarte from "../ansichten/TastenKarte.svelte";
  import Karte from "../design/Karte.svelte";
  import type { Ortsart } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ORTSARTEN: Record<Ortsart, string> = {
    stick: "Stick-Modus: Die Daten liegen neben der App.",
    gewaehlt: "Selbst gewählter Ordner",
    standard: "Standardordner in deinen Dokumenten",
    vorgabe: "Testordner",
  };
</script>

<h2>Einstellungen</h2>
{#if z.aussehen}
  <!-- Hat ein anderes Fenster das Aussehen geändert, beginnt die Karte neu. -->
  {#key z.aussehenFremd}
    <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} />
  {/key}
{/if}
<FensterKarte />
<MenueKarte />
<TastenKarte />
{#if z.ort}
  <Karte titel="Datenordner">
    <p data-testid="datenort"><code>{z.ort.pfad}</code></p>
    <p class="leise">{ORTSARTEN[z.ort.art]}</p>
  </Karte>
{/if}
<BausteineKarte />
