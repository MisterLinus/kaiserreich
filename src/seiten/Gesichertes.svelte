<script lang="ts">
  // „Gesichertes“: alles an einer Stelle, was sich speichern und wieder
  // laden lässt. Die Sicherungen des ganzen Datenordners, die Speicherplätze
  // der Einstellungen und die Speicherplätze jedes Arbeitsbereichs.
  import AlteOrdnerKarte from "../ansichten/AlteOrdnerKarte.svelte";
  import EinspielKarte from "../ansichten/EinspielKarte.svelte";
  import ExportKarte from "../ansichten/ExportKarte.svelte";
  import GeraeteKarte from "../ansichten/GeraeteKarte.svelte";
  import SicherungKarte from "../ansichten/SicherungKarte.svelte";
  import SpeicherKarte from "../ansichten/SpeicherKarte.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { PAPIERKORB } from "../lib/seiten";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const bereiche = $derived(z.bereiche.filter((b) => b.id));
</script>

<h2>Gesichertes</h2>

<SicherungKarte teil="liste" />
{#if z.rolle !== "spieler"}
  <GeraeteKarte teil="aeltere" />
  <AlteOrdnerKarte />
{/if}
<ExportKarte />
<EinspielKarte />
<SpeicherKarte />
{#each bereiche as bereich (bereich.id)}
  <SpeicherKarte bereich={{ id: bereich.id!, name: bereich.name }} />
{/each}
<Karte titel="Papierkorb">
  <p class="leise">Gelöschte Arbeitsbereiche und Bilder liegen im Papierkorb und lassen sich von dort zurückholen.</p>
  <div><Knopf art="still" data-seite={PAPIERKORB} onclick={() => z.flaeche.zeige(PAPIERKORB)}>Zum Papierkorb</Knopf></div>
</Karte>
