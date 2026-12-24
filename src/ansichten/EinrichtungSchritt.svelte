<script lang="ts">
  // Die Karte eines Schritts im Einrichtungsassistenten (Schritt 15). Jeder
  // Schritt zeigt dieselbe Karte wie die Einstellungen; es gibt keine zweite
  // Fassung, die veralten kann. Welche Karte, sagt der Katalog unter „karte“.
  import AllgemeinKarte from "./AllgemeinKarte.svelte";
  import AussehenKarte from "./AussehenKarte.svelte";
  import CloudKarte from "./CloudKarte.svelte";
  import DatenKarte from "./DatenKarte.svelte";
  import ExportKarte from "./ExportKarte.svelte";
  import FehlerhinweisKarte from "./FehlerhinweisKarte.svelte";
  import FensterKarte from "./FensterKarte.svelte";
  import GeraeteKarte from "./GeraeteKarte.svelte";
  import GestaltungKarte from "./GestaltungKarte.svelte";
  import HintergrundKarte from "./HintergrundKarte.svelte";
  import HinweiseKarte from "./HinweiseKarte.svelte";
  import KalenderKarte from "./KalenderKarte.svelte";
  import MeinKontoKarte from "./MeinKontoKarte.svelte";
  import MenueKarte from "./MenueKarte.svelte";
  import RueckblickKarte from "./RueckblickKarte.svelte";
  import RueckfrageKarte from "./RueckfrageKarte.svelte";
  import SchonerKarte from "./SchonerKarte.svelte";
  import SchutzKarte from "./SchutzKarte.svelte";
  import ServerKarte from "./ServerKarte.svelte";
  import SicherungKarte from "./SicherungKarte.svelte";
  import StatistikKachelnKarte from "./StatistikKachelnKarte.svelte";
  import TastenKarte from "./TastenKarte.svelte";
  import UpdateKarte from "./UpdateKarte.svelte";
  import WikiHochladenKarte from "./WikiHochladenKarte.svelte";
  import WikiLadenKarte from "./WikiLadenKarte.svelte";
  import WikiLesenKarte from "./WikiLesenKarte.svelte";
  import WikiStandKarte from "./WikiStandKarte.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { karte }: { karte: string } = $props();
  const z = holeZustand();
  const bereiche = $derived(z.bereiche.filter((b) => b.id));
</script>

{#if karte === "daten"}
  <DatenKarte />
{:else if karte === "wikiladen"}
  <WikiLadenKarte />
{:else if karte === "server"}
  {#if !z.schutz?.eingerichtet}
    <!-- Server, Spielerkonten und Geräteabgleich brauchen ein Admin-Passwort (E-134). -->
    <SchutzKarte kurz />
  {:else}
    <ServerKarte />
    <GeraeteKarte />
  {/if}
{:else if karte === "sicherung"}
  <SicherungKarte teil="einstellungen" />
{:else if karte === "bewegung"}
  <GestaltungKarte teil="bewegung" />
{:else if karte === "aussehen"}
  {#if z.aussehen}
    {#key z.aussehenFremd}
      <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} />
    {/key}
  {/if}
{:else if karte === "updates"}
  <UpdateKarte />
{:else if karte === "konto"}
  <MeinKontoKarte teil="konto" />
{:else if karte === "wikistand"}
  <WikiStandKarte />
{:else if karte === "hinweise"}
  <HinweiseKarte />
{:else if karte === "cloud"}
  <CloudKarte />
{:else if karte === "kalender" || karte === "wikilesen"}
  {#each bereiche as b (b.id)}
    {#if bereiche.length > 1}<p class="welt"><strong>{b.name}</strong></p>{/if}
    {#if karte === "kalender"}
      <KalenderKarte bereich={b.id!} anlegen={false} />
    {:else}
      <WikiLesenKarte bereich={b.id!} />
    {/if}
  {/each}
{:else if karte === "fenster"}
  <FensterKarte />
{:else if karte === "menue"}
  <MenueKarte />
{:else if karte === "startseite"}
  <AllgemeinKarte assistent />
{:else if karte === "kacheln"}
  <StatistikKachelnKarte />
{:else if karte === "rueckfrage"}
  <RueckfrageKarte />
{:else if karte === "export"}
  <ExportKarte />
{:else if karte === "live"}
  <WikiHochladenKarte />
{:else if karte === "hintergruende"}
  <HintergrundKarte />
{:else if karte === "schoner"}
  <SchonerKarte />
{:else if karte === "tasten"}
  <TastenKarte />
{:else if karte === "rueckblick"}
  <RueckblickKarte />
{:else if karte === "fehlerhinweis"}
  <FehlerhinweisKarte />
{/if}

<style>
  .welt {
    margin: 0;
  }
</style>
