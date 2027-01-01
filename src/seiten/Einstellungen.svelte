<script lang="ts">
  // Die allgemeinen Einstellungen der App, nach Kategorien geordnet. Was nur
  // einen Arbeitsbereich betrifft, steht auf dessen eigener Seite.
  import AllgemeinKarte from "../ansichten/AllgemeinKarte.svelte";
  import EinrichtungAnpassenKarte from "../ansichten/EinrichtungAnpassenKarte.svelte";
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import Designkarte from "../ansichten/Designkarte.svelte";
  import DatenKarte from "../ansichten/DatenKarte.svelte";
  import WikitexteKarte from "../ansichten/WikitexteKarte.svelte";
  import DebugMenue from "../ansichten/DebugMenue.svelte";
  import GestaltungKarte from "../ansichten/GestaltungKarte.svelte";
  import FensterKarte from "../ansichten/FensterKarte.svelte";
  import HintergrundKarte from "../ansichten/HintergrundKarte.svelte";
  import MenueKarte from "../ansichten/MenueKarte.svelte";
  import NutzungKarte from "../ansichten/NutzungKarte.svelte";
  import RueckblickKarte from "../ansichten/RueckblickKarte.svelte";
  import StoerungKarte from "../ansichten/StoerungKarte.svelte";
  import ZaehlerKarte from "../ansichten/ZaehlerKarte.svelte";
  import SchonerKarte from "../ansichten/SchonerKarte.svelte";
  import SchutzKarte from "../ansichten/SchutzKarte.svelte";
  import MeinKontoKarte from "../ansichten/MeinKontoKarte.svelte";
  import SpielerkontenKarte from "../ansichten/SpielerkontenKarte.svelte";
  import RueckfrageKarte from "../ansichten/RueckfrageKarte.svelte";
  import SicherungKarte from "../ansichten/SicherungKarte.svelte";
  import ServerKarte from "../ansichten/ServerKarte.svelte";
  import KiKarte from "../ansichten/KiKarte.svelte";
  import CloudKarte from "../ansichten/CloudKarte.svelte";
  import GeraeteKarte from "../ansichten/GeraeteKarte.svelte";
  import SpeicherKarte from "../ansichten/SpeicherKarte.svelte";
  import TastenKarte from "../ansichten/TastenKarte.svelte";
  import UpdateKarte from "../ansichten/UpdateKarte.svelte";
  import Einstellungsrahmen from "../ansichten/Einstellungsrahmen.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { onMount, tick } from "svelte";
  import { TESTANSICHT } from "../lib/seiten";
  import { ABSCHNITTE, KATEGORIEN, NUR_SPIELER, type Kategorie } from "../lib/einstellungskategorien";
  import { wikieinstellungen } from "../lib/wiki.svelte";
  import { seitengedaechtnis } from "../lib/ort";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  const sichtbar = $derived(
    z.rolle === "spieler"
      ? // In der Spieleransicht gibt es kein eigenes Spielerkonto zu pflegen.
        KATEGORIEN.filter((k) => NUR_SPIELER.includes(k.id) && !(k.id === "konto" && z.schutz?.ansicht))
      : KATEGORIEN.filter((k) => k.id !== "konto" && (k.id !== "ki" || z.mitKischalter)),
  );

  const welten = $derived(z.bereiche.filter((b) => b.id));
  let inhalt = $state<HTMLElement>();

  /** Jeder Sprung ist ein neuer, auch zum selben Abschnitt. */
  let abschnitt = $state.raw<{ ziel: string } | null>(null);
  const gedaechtnis = seitengedaechtnis<Kategorie>(z.flaeche, "kategorie");
  let gewaehlt = $state<Kategorie>(gedaechtnis.alt ?? (z.rolle === "spieler" ? (z.schutz?.ansicht ? "aussehen" : "konto") : "aussehen"));
  $effect(() => gedaechtnis.merke(gewaehlt));

  // Seit dem letzten Mal kann ein Server dazugekommen oder der Schutz weg sein.
  onMount(() => void z.ladeKischalter());
  // Verschwindet die offene Kategorie, etwa ohne Server die der KI, geht es vorn weiter.
  $effect(() => {
    if (!sichtbar.some((k) => k.id === gewaehlt)) gewaehlt = sichtbar[0].id;
  });

  // Ein Hinweis kann die Einstellungen gleich in einer Kategorie öffnen.
  $effect(() => {
    const ziel = z.einstellungenZiel;
    if (!ziel) return;
    z.einstellungenZiel = null;
    if (sichtbar.some((k) => k.id === ziel)) zeigeKategorie(ziel as Kategorie);
    else if (ABSCHNITTE[ziel] && sichtbar.some((k) => k.id === ABSCHNITTE[ziel])) {
      gewaehlt = ABSCHNITTE[ziel];
      abschnitt = { ziel };
      // Erst wenn die Kategorie gezeichnet ist, lässt sich zum Abschnitt rollen.
      tick().then(() => inhalt?.querySelector<HTMLElement>(`[data-abschnitt="${ziel}"] .karte`)?.scrollIntoView?.({ block: "start" }));
    }
  });

  /** Als Fenster zeigt sich nur eine Kategorie; in der Liste rollt es zu ihr. */
  function zeigeKategorie(id: Kategorie) {
    gewaehlt = id;
    if (z.einstellungsliste) tick().then(() => inhalt?.querySelector<HTMLElement>(`[data-kategorieziel="${id}"] > h2`)?.scrollIntoView?.({ block: "start" }));
  }

  /** Pfeiltasten wandern durch die Kategorien. */
  function taste(ereignis: KeyboardEvent) {
    const vor = ereignis.key === "ArrowRight" || ereignis.key === "ArrowDown";
    const zurueck = ereignis.key === "ArrowLeft" || ereignis.key === "ArrowUp";
    if (!vor && !zurueck) return;
    ereignis.preventDefault();
    const stelle = sichtbar.findIndex((k) => k.id === gewaehlt);
    gewaehlt = sichtbar[(stelle + (vor ? 1 : -1) + sichtbar.length) % sichtbar.length].id;
    (ereignis.currentTarget as HTMLElement).querySelector<HTMLElement>(`[data-kategorie="${gewaehlt}"]`)?.focus();
  }
</script>

{#snippet karten(id: Kategorie)}
  {#if id === "konto"}
    <MeinKontoKarte />
  {:else if id === "aussehen"}
    <Designkarte />
    {#if z.aussehen}
      <!-- Hat ein anderes Fenster das Aussehen geändert, beginnt die Karte neu. -->
      {#key z.aussehenFremd}
        <!-- Die Spielleitung findet die Seitenleiste unter „Grafik“. -->
        <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} mitDesignwahl={false} mitSeitenleiste={z.rolle === "spieler"} mitBogen={z.darfPenPaper} />
      {/key}
    {/if}
    <GestaltungKarte teil="lesen" />
    {#if z.rolle === "admin"}<GestaltungKarte teil="grafik" />{/if}
    <GestaltungKarte teil="bewegung" />
    <div class="abschnitt" data-abschnitt="fenster"><FensterKarte /></div>
  {:else if id === "start"}
    <AllgemeinKarte />
    <MenueKarte />
    {#if z.rolle === "admin"}
      <HintergrundKarte />
      <div class="abschnitt" data-abschnitt="schoner"><SchonerKarte /></div>
    {/if}
  {:else if id === "tasten"}
    <TastenKarte />
  {:else if id === "daten"}
    <div class="abschnitt" data-abschnitt="sicherung"><SicherungKarte teil="einstellungen" /></div>
    <div class="abschnitt" data-abschnitt="speicher">
      <RueckfrageKarte />
      <SpeicherKarte />
      <Karte titel="Speicherplätze je Arbeitsbereich">
        <p class="leise">Jeder Arbeitsbereich hat fünf eigene Speicherplätze. Du findest sie zusammen mit den Sicherungen unter „Gesichertes“.</p>
        <div><Knopf art="still" data-seite="gesichertes" onclick={() => z.flaeche.zeige("gesichertes")}>Zu „Gesichertes“</Knopf></div>
      </Karte>
    </div>
    <div class="abschnitt" data-abschnitt="datenordner"><DatenKarte /></div>
    <WikitexteKarte />
  {:else if id === "server"}
    <ServerKarte onzugang={() => void z.ladeKischalter()} />
    <GeraeteKarte />
    <CloudKarte />
  {:else if id === "spieler"}
    <StoerungKarte />
    <SpielerkontenKarte />
    <EinrichtungAnpassenKarte />
    {#if !z.schutz?.ansicht}
      <div class="abschnitt" data-abschnitt="jahresrueckblick"><RueckblickKarte /></div>
    {/if}
  {:else if id === "sicherheit"}
    <SchutzKarte />
  {:else if id === "ki"}
    {#if z.mitKischalter}<KiKarte schalter={z.kischalter} onschalter={(s) => (z.kischalter = s)} />{/if}
  {:else}
    <div class="abschnitt" data-abschnitt="updates"><UpdateKarte /></div>
    <Karte titel="Über Kaiserreich">
      {#if z.info}
        <p>{z.info.name}, Version {z.info.version}</p>
        <p class="leise klein">Datenformat {z.info.formatversion}</p>
      {/if}
    </Karte>
    {#if z.rolle === "admin"}
      <NutzungKarte />
      <Karte titel="Testansicht">
        <p class="leise">Hier probierst du neue Ideen an Beispieldaten aus, bevor sie in die App kommen. Dein Wiki bleibt unberührt.</p>
        <div><Knopf art="neben" data-seite={TESTANSICHT} onclick={() => z.flaeche.zeige(TESTANSICHT)}>Testansicht öffnen</Knopf></div>
      </Karte>
    {/if}
    {#if z.darfDebug}
      <div class="abschnitt" data-abschnitt="debug"><div class="abschnitt" data-abschnitt="fehlerbericht"><DebugMenue /></div></div>
      <ZaehlerKarte />
    {/if}
  {/if}
{/snippet}

<Einstellungsrahmen titel="Einstellungen" {abschnitt}>
  {#snippet spalte(breit)}
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav class="kategorien" class:senkrecht={breit} aria-label="Kategorien der Einstellungen" onkeydown={taste}>
  {#each sichtbar as kategorie (kategorie.id)}
    <button
      type="button"
      data-kategorie={kategorie.id}
      aria-current={gewaehlt === kategorie.id ? "page" : undefined}
      onclick={() => zeigeKategorie(kategorie.id)}
    >
      {kategorie.name}
    </button>
  {/each}
</nav>
{#if z.rolle === "admin" && welten.length > 0}
  <div class="kategorien welten" class:senkrecht={breit} role="group" aria-labelledby="wikieinstellungen-titel">
    <h3 id="wikieinstellungen-titel">Wiki-Einstellungen</h3>
    {#each welten as bereich (bereich.ordner)}
      {@const seite = wikieinstellungen(bereich.id!)}
      <button type="button" data-seite={seite} onclick={() => z.flaeche.zeige(seite)}>{bereich.name}</button>
    {/each}
  </div>
{/if}
  {/snippet}
  {#snippet children(ansicht)}
    <div class="huelle" bind:this={inhalt}>
      {#if ansicht.liste || ansicht.wort}
        {#each sichtbar as k (k.id)}
          <div class="gruppe" data-gruppe={k.name} data-kategorieziel={k.id}>
            <h2>{k.name}</h2>
            {@render karten(k.id)}
          </div>
        {/each}
      {:else}
        {#key gewaehlt}{@render karten(gewaehlt)}{/key}
      {/if}
    </div>
  {/snippet}
</Einstellungsrahmen>

<style>
  .kategorien {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .kategorien button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
    transition:
      background var(--tempo),
      border-color var(--tempo);
  }
  .kategorien button:hover {
    border-color: var(--akzent);
  }
  .kategorien button[aria-current="page"] {
    background: var(--verlauf-akzent);
    border-color: transparent;
    color: var(--auf-akzent);
    font-weight: 600;
  }
  /* Neben den Karten stehen die Kategorien untereinander. */
  .senkrecht {
    flex-direction: column;
    flex-wrap: nowrap;
    gap: var(--abstand-1);
  }
  .senkrecht button {
    width: 100%;
    padding: var(--abstand-1) var(--abstand-3);
    border-radius: var(--ecke-1);
    text-align: left;
    overflow-wrap: anywhere;
  }
  .welten {
    align-items: center;
    margin-top: var(--abstand-3);
  }
  .welten.senkrecht {
    align-items: stretch;
    padding-top: var(--abstand-3);
    border-top: var(--rahmen) solid var(--rand);
  }
  .welten h3 {
    margin: 0;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .huelle {
    display: contents;
  }
</style>
