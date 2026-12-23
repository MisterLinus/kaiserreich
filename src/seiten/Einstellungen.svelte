<script lang="ts">
  // Die allgemeinen Einstellungen der App, nach Kategorien geordnet. Was nur
  // einen Arbeitsbereich betrifft, steht auf dessen eigener Seite.
  import AllgemeinKarte from "../ansichten/AllgemeinKarte.svelte";
  import EinrichtungAnpassenKarte from "../ansichten/EinrichtungAnpassenKarte.svelte";
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import BausteineKarte from "../ansichten/BausteineKarte.svelte";
  import DatenKarte from "../ansichten/DatenKarte.svelte";
  import DebugMenue from "../ansichten/DebugMenue.svelte";
  import GestaltungKarte from "../ansichten/GestaltungKarte.svelte";
  import FensterKarte from "../ansichten/FensterKarte.svelte";
  import HintergrundKarte from "../ansichten/HintergrundKarte.svelte";
  import MenueKarte from "../ansichten/MenueKarte.svelte";
  import NutzungKarte from "../ansichten/NutzungKarte.svelte";
  import RueckblickKarte from "../ansichten/RueckblickKarte.svelte";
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
  import { statistikseite, wikieinstellungen } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  // Neue Kategorien kommen hier dazu.
  const KATEGORIEN = [
    { id: "konto", name: "Mein Konto" },
    { id: "allgemeines", name: "Allgemeines" },
    { id: "darstellung", name: "Darstellung" },
    { id: "gestaltung", name: "Gestaltung" },
    { id: "leistung", name: "Performance" },
    { id: "hauptmenue", name: "Hauptmenü" },
    { id: "tasten", name: "Hotkeys" },
    { id: "sicherheit", name: "Sicherheit" },
    { id: "spielerkonten", name: "Spielerkonten" },
    { id: "sicherung", name: "Sicherung" },
    { id: "server", name: "Server" },
    { id: "ki", name: "KI: Zugang und Kosten" },
    { id: "updates", name: "Updates" },
    { id: "nutzung", name: "Nutzungszeit" },
    { id: "statistiken", name: "Statistiken" },
    { id: "testansicht", name: "Testansicht" },
    { id: "sonstiges", name: "Sonstiges" },
    { id: "debug", name: "Debug" },
  ] as const;
  type Kategorie = (typeof KATEGORIEN)[number]["id"];
  /** Ein Spieler sieht sein Konto und was nur sein Gerät betrifft (Schritt 15:
      auch Allgemeines, Darstellung, Performance und Hauptmenü); das
      Debug-Menü gibt es nur für den Admin. Updates (Schritt 14) brauchen
      Spieler, weil der Server mindestens die Version der Spielleitung verlangt. */
  const NUR_SPIELER = ["konto", "allgemeines", "darstellung", "gestaltung", "leistung", "hauptmenue", "updates", "statistiken", "sonstiges"];
  const sichtbar = $derived(
    z.rolle === "spieler"
      ? // In der Spieleransicht gibt es kein eigenes Spielerkonto zu pflegen.
        KATEGORIEN.filter((k) => NUR_SPIELER.includes(k.id) && !(k.id === "konto" && z.schutz?.ansicht))
      : KATEGORIEN.filter((k) => k.id !== "konto" && (k.id !== "debug" || z.darfDebug) && (k.id !== "ki" || z.mitKischalter)),
  );

  // Was früher eine eigene Kategorie war, steht jetzt als Abschnitt in einer anderen.
  const ABSCHNITTE: Record<string, Kategorie> = {
    daten: "allgemeines",
    fenster: "darstellung",
    schoner: "darstellung",
    speicher: "sicherung",
    fehlerbericht: "debug",
    messung: "ki",
  };
  let inhalt = $state<HTMLElement>();

  /** Jeder Sprung ist ein neuer, auch zum selben Abschnitt. */
  let abschnitt = $state.raw<{ ziel: string } | null>(null);
  let gewaehlt = $state<Kategorie>(z.rolle === "spieler" ? (z.schutz?.ansicht ? "sonstiges" : "konto") : "allgemeines");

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
  {#if id === "allgemeines"}
    <AllgemeinKarte />
    {#if z.rolle === "admin"}
    <EinrichtungAnpassenKarte />
    <div class="abschnitt" data-abschnitt="daten"><DatenKarte /></div>
    <Karte titel="Einstellungen je Arbeitsbereich">
      {#if z.bereiche.some((b) => b.id)}
        <p class="leise">Name, Art und eigene Einstellungen eines Arbeitsbereichs stehen in seinen Wiki-Einstellungen.</p>
        <div class="reihe">
          {#each z.bereiche as bereich (bereich.ordner)}
            {@const seite = bereich.id ? wikieinstellungen(bereich.id) : null}
            {#if seite}
              <Knopf art="still" data-seite={seite} onclick={() => z.flaeche.zeige(seite)}>{bereich.name}</Knopf>
            {/if}
          {/each}
        </div>
      {:else}
        <p class="leise">Sobald du einen Arbeitsbereich angelegt hast, findest du seine eigenen Einstellungen in seinen Wiki-Einstellungen.</p>
      {/if}
    </Karte>
    {/if}
  {:else if id === "leistung" || id === "gestaltung"}
    {#if id === "gestaltung"}<GestaltungKarte teil="vorschau" />{/if}
    {#if z.aussehen}
      <!-- Hat ein anderes Fenster das Aussehen geändert, beginnt die Karte neu. -->
      {#key z.aussehenFremd}
        <!-- Die Spielleitung findet die Seitenleiste unter „Grafik“. -->
        <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} teil={id === "leistung" ? "leistung" : "darstellung"} mitSeitenleiste={z.rolle === "spieler"} />
      {/key}
    {/if}
    {#if id === "gestaltung"}
      <GestaltungKarte teil="lesen" />
      {#if z.rolle === "admin"}<GestaltungKarte teil="grafik" />{/if}
      <GestaltungKarte teil="bewegung" />
    {/if}
  {:else if id === "darstellung"}
    <div class="abschnitt" data-abschnitt="fenster"><FensterKarte /></div>
    {#if z.rolle === "admin"}<div class="abschnitt" data-abschnitt="schoner"><SchonerKarte /></div>{/if}
  {:else if id === "hauptmenue"}
    <MenueKarte />
    {#if z.rolle === "admin"}<HintergrundKarte />{/if}
  {:else if id === "tasten"}
    <TastenKarte />
  {:else if id === "sicherheit"}
    <SchutzKarte />
  {:else if id === "spielerkonten"}
    <SpielerkontenKarte />
  {:else if id === "konto"}
    <MeinKontoKarte />
  {:else if id === "updates"}
    <UpdateKarte />
  {:else if id === "nutzung"}
    <NutzungKarte />
  {:else if id === "statistiken"}
    <Karte titel="Wiki-Statistiken">
      {#if z.bereiche.some((b) => b.id)}
        <p class="leise">Zahlen über einen Arbeitsbereich: Artikel, Wörter, Verweise, Zeitdaten und mehr. Du findest sie auch in der Seitenleiste.</p>
        <div class="reihe">
          {#each z.bereiche as bereich (bereich.ordner)}
            {@const seite = bereich.id ? statistikseite(bereich.id) : null}
            {#if seite}
              <Knopf art="still" data-seite={seite} onclick={() => z.flaeche.zeige(seite)}>{bereich.name}</Knopf>
            {/if}
          {/each}
        </div>
      {:else}
        <p class="leise">Sobald es einen Arbeitsbereich gibt, stehen hier seine Statistiken.</p>
      {/if}
    </Karte>
    {#if z.rolle === "admin" && !z.schutz?.ansicht}
      <div class="abschnitt" data-abschnitt="jahresrueckblick"><RueckblickKarte /></div>
    {/if}
  {:else if id === "debug"}
    {#if z.darfDebug}
      <div class="abschnitt" data-abschnitt="fehlerbericht"><DebugMenue /></div>
      <ZaehlerKarte />
    {/if}
  {:else if id === "ki"}
    {#if z.mitKischalter}<KiKarte schalter={z.kischalter} onschalter={(s) => (z.kischalter = s)} />{/if}
  {:else if id === "testansicht"}
    <Karte titel="Testansicht">
      <p class="leise">Hier probierst du neue Ideen an Beispieldaten aus, bevor sie in die App kommen. Dein Wiki bleibt unberührt.</p>
      <div><Knopf art="neben" data-seite={TESTANSICHT} onclick={() => z.flaeche.zeige(TESTANSICHT)}>Testansicht öffnen</Knopf></div>
    </Karte>
  {:else if id === "server"}
    <ServerKarte onzugang={() => void z.ladeKischalter()} />
    <GeraeteKarte />
    <CloudKarte />
  {:else if id === "sicherung"}
    <SicherungKarte teil="einstellungen" />
    <div class="abschnitt" data-abschnitt="speicher">
    <RueckfrageKarte />
    <SpeicherKarte />
    <Karte titel="Speicherplätze je Arbeitsbereich">
      <p class="leise">Jeder Arbeitsbereich hat fünf eigene Speicherplätze. Du findest sie zusammen mit den Sicherungen unter „Gesichertes“.</p>
      <div><Knopf art="still" data-seite="gesichertes" onclick={() => z.flaeche.zeige("gesichertes")}>Zu „Gesichertes“</Knopf></div>
    </Karte>
    </div>
  {:else}
    <Karte titel="Über Kaiserreich">
      {#if z.info}
        <p>{z.info.name}, Version {z.info.version}</p>
        <p class="leise klein">Datenformat {z.info.formatversion}</p>
      {/if}
    </Karte>
    <BausteineKarte />
  {/if}
{/snippet}

<Einstellungsrahmen titel="Einstellungen" {abschnitt}>
  {#snippet kopf()}
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav class="kategorien" aria-label="Kategorien der Einstellungen" onkeydown={taste}>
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
  .huelle {
    display: contents;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
