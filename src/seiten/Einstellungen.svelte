<script lang="ts">
  // Die allgemeinen Einstellungen der App, nach Kategorien geordnet. Was nur
  // einen Arbeitsbereich betrifft, steht auf dessen eigener Seite.
  import AllgemeinKarte from "../ansichten/AllgemeinKarte.svelte";
  import EinrichtungAnpassenKarte from "../ansichten/EinrichtungAnpassenKarte.svelte";
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import BausteineKarte from "../ansichten/BausteineKarte.svelte";
  import DatenKarte from "../ansichten/DatenKarte.svelte";
  import DebugMenue from "../ansichten/DebugMenue.svelte";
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
  import CloudKarte from "../ansichten/CloudKarte.svelte";
  import GeraeteKarte from "../ansichten/GeraeteKarte.svelte";
  import SpeicherKarte from "../ansichten/SpeicherKarte.svelte";
  import TastenKarte from "../ansichten/TastenKarte.svelte";
  import UpdateKarte from "../ansichten/UpdateKarte.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { tick } from "svelte";
  import { TESTANSICHT } from "../lib/seiten";
  import { statistikseite, wikieinstellungen } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  // Neue Kategorien kommen hier dazu.
  const KATEGORIEN = [
    { id: "konto", name: "Mein Konto" },
    { id: "allgemeines", name: "Allgemeines" },
    { id: "darstellung", name: "Darstellung" },
    { id: "leistung", name: "Performance" },
    { id: "hauptmenue", name: "Hauptmenü" },
    { id: "tasten", name: "Hotkeys" },
    { id: "sicherheit", name: "Sicherheit" },
    { id: "spielerkonten", name: "Spielerkonten" },
    { id: "sicherung", name: "Sicherung" },
    { id: "server", name: "Server" },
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
  const NUR_SPIELER = ["konto", "allgemeines", "darstellung", "leistung", "hauptmenue", "updates", "statistiken", "sonstiges"];
  const sichtbar = $derived(
    z.rolle === "spieler"
      ? // In der Spieleransicht gibt es kein eigenes Spielerkonto zu pflegen.
        KATEGORIEN.filter((k) => NUR_SPIELER.includes(k.id) && !(k.id === "konto" && z.schutz?.ansicht))
      : KATEGORIEN.filter((k) => k.id !== "konto" && (k.id !== "debug" || z.darfDebug)),
  );

  // Was früher eine eigene Kategorie war, steht jetzt als Abschnitt in einer anderen.
  const ABSCHNITTE: Record<string, Kategorie> = {
    daten: "allgemeines",
    fenster: "darstellung",
    schoner: "darstellung",
    speicher: "sicherung",
    fehlerbericht: "debug",
  };
  let inhalt = $state<HTMLElement>();

  let gewaehlt = $state<Kategorie>(z.rolle === "spieler" ? (z.schutz?.ansicht ? "sonstiges" : "konto") : "allgemeines");

  // Ein Hinweis kann die Einstellungen gleich in einer Kategorie öffnen.
  $effect(() => {
    const ziel = z.einstellungenZiel;
    if (!ziel) return;
    z.einstellungenZiel = null;
    if (sichtbar.some((k) => k.id === ziel)) gewaehlt = ziel as Kategorie;
    else if (ABSCHNITTE[ziel] && sichtbar.some((k) => k.id === ABSCHNITTE[ziel])) {
      gewaehlt = ABSCHNITTE[ziel];
      // Erst wenn die Kategorie gezeichnet ist, lässt sich zum Abschnitt rollen.
      tick().then(() => inhalt?.querySelector<HTMLElement>(`[data-abschnitt="${ziel}"]`)?.scrollIntoView?.({ block: "start" }));
    }
  });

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

<h2>Einstellungen</h2>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<nav class="kategorien" aria-label="Kategorien der Einstellungen" onkeydown={taste}>
  {#each sichtbar as kategorie (kategorie.id)}
    <button
      type="button"
      data-kategorie={kategorie.id}
      aria-current={gewaehlt === kategorie.id ? "page" : undefined}
      onclick={() => (gewaehlt = kategorie.id)}
    >
      {kategorie.name}
    </button>
  {/each}
</nav>

<div class="inhalt" bind:this={inhalt}>
  {#if gewaehlt === "allgemeines"}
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
  {:else if gewaehlt === "darstellung" || gewaehlt === "leistung"}
    {#if z.aussehen}
      <!-- Hat ein anderes Fenster das Aussehen geändert, beginnt die Karte neu. -->
      {#key `${z.aussehenFremd} ${gewaehlt}`}
        <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} teil={gewaehlt} />
      {/key}
    {/if}
    {#if gewaehlt === "darstellung"}
      <div class="abschnitt" data-abschnitt="fenster"><FensterKarte /></div>
      {#if z.rolle === "admin"}<div class="abschnitt" data-abschnitt="schoner"><SchonerKarte /></div>{/if}
    {/if}
  {:else if gewaehlt === "hauptmenue"}
    <MenueKarte />
    {#if z.rolle === "admin"}<HintergrundKarte />{/if}
  {:else if gewaehlt === "tasten"}
    <TastenKarte />
  {:else if gewaehlt === "sicherheit"}
    <SchutzKarte />
  {:else if gewaehlt === "spielerkonten"}
    <SpielerkontenKarte />
  {:else if gewaehlt === "konto"}
    <MeinKontoKarte />
  {:else if gewaehlt === "updates"}
    <UpdateKarte />
  {:else if gewaehlt === "nutzung"}
    <NutzungKarte />
  {:else if gewaehlt === "statistiken"}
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
  {:else if gewaehlt === "debug"}
    {#if z.darfDebug}
      <div class="abschnitt" data-abschnitt="fehlerbericht"><DebugMenue /></div>
      <ZaehlerKarte />
    {/if}
  {:else if gewaehlt === "testansicht"}
    <Karte titel="Testansicht">
      <p class="leise">Hier probierst du neue Ideen an Beispieldaten aus, bevor sie in die App kommen. Dein Wiki bleibt unberührt.</p>
      <div><Knopf art="neben" data-seite={TESTANSICHT} onclick={() => z.flaeche.zeige(TESTANSICHT)}>Testansicht öffnen</Knopf></div>
    </Karte>
  {:else if gewaehlt === "server"}
    <ServerKarte />
    <GeraeteKarte />
    <CloudKarte />
  {:else if gewaehlt === "sicherung"}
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
</div>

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
  /* Die Einstellungen sind kompakter als der Rest der App, damit mehr auf
     einen Bildschirm passt. Mit dem Finger bleiben die Flächen groß genug. */
  .inhalt {
    --abstand-5: 1rem;
    --abstand-4: 0.75rem;
    --abstand-3: 0.5rem;
    --ziel: 2.25rem;
    --text-titel: 1.2rem;
  }
  @media (pointer: coarse) {
    .inhalt {
      --ziel: 3rem;
    }
  }
  /* Auswahlfelder und Regler müssen nicht über die ganze Breite reichen. */
  .inhalt :global(.feld),
  .inhalt :global(.regler) {
    max-width: 32rem;
  }
  .abschnitt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
  }
  /* Ist genug Platz, stehen die Karten in zwei Spalten nebeneinander. Dann
     werden die Einstellungen weniger hoch. */
  .inhalt {
    columns: 2 30rem;
    column-gap: var(--abstand-4);
  }
  .inhalt > :global(*) {
    break-inside: avoid;
    margin-bottom: var(--abstand-4);
  }
  .abschnitt > :global(*) {
    break-inside: avoid;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
</style>
