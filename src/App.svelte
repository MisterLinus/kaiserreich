<script lang="ts">
  // Der Rahmen der App: Fensterleiste oben, Seitenleiste links, daneben die
  // Arbeitsfläche mit Tabs und, wenn geteilt, zwei Hälften.
  import Hinweis from "./design/Hinweis.svelte";
  import Knopf from "./design/Knopf.svelte";
  import Anmeldung from "./rahmen/Anmeldung.svelte";
  import Einrichtung from "./rahmen/Einrichtung.svelte";
  import Bildschirmschoner from "./rahmen/Bildschirmschoner.svelte";
  import Fensterleiste from "./rahmen/Fensterleiste.svelte";
  import Hauptmenue from "./rahmen/Hauptmenue.svelte";
  import Seitenleiste from "./rahmen/Seitenleiste.svelte";
  import Tableiste from "./rahmen/Tableiste.svelte";
  import Teiler from "./rahmen/Teiler.svelte";
  import Seite from "./seiten/Seite.svelte";
  import { alleSeiten, seitentitel } from "./lib/seiten";
  import { BEFEHLE, belegung, GESPERRT, seitenbefehl, tasteAus } from "./lib/tasten";
  import { setzeZustand, Zustand } from "./lib/zustand.svelte";

  const z = setzeZustand(new Zustand());
  const f = $derived(z.flaeche);

  $effect(() => {
    z.lade();
    return () => z.beende();
  });

  const titel = $derived(
    !z.bereit
      ? "Kaiserreich"
      : z.gesperrt
        ? "Kaiserreich – Anmeldung"
        : `Kaiserreich – ${z.ansicht === "menue" ? "Hauptmenü" : seitentitel(f.aktiveSeite, z.bereiche)}`,
  );

  // Merkt sich kurz nach jeder Änderung, welche Tabs offen sind.
  $effect(() => {
    if (!z.begonnen) return;
    JSON.stringify(f.abbild());
    const warten = setTimeout(() => z.sichereSitzung(), 300);
    return () => clearTimeout(warten);
  });
  $effect(() => {
    document.title = titel;
  });

  const tasten = $derived(
    belegung([...BEFEHLE, ...alleSeiten(z.bereiche).map((s) => seitenbefehl(s.seite, s.titel))], z.kuerzel),
  );

  function taste(ereignis: KeyboardEvent) {
    // Solange der Einrichtungsassistent offen ist, ruhen die Tastenkürzel.
    // Gesperrt gibt es nur die Anmeldung.
    if (z.nimmtTasteAuf || !z.bereit || z.einrichtung || z.gesperrt) return;
    // Die erste Taste beendet nur den Bildschirmschoner und tut sonst nichts.
    if (z.schonerAktiv) {
      z.schonerAktiv = false;
      ereignis.preventDefault();
      ereignis.stopPropagation();
      return;
    }
    const gedrueckt = tasteAus(ereignis);
    if (!gedrueckt) return;
    let befehl = tasten.get(gedrueckt);
    if (!befehl && gedrueckt === "Strg+Umschalt+Z") befehl = "bearbeiten.wieder";
    // In Textfeldern gehören Rückgängig und Wiederholen dem Schreiben.
    const schreibt = !!(ereignis.target as HTMLElement | null)?.closest?.("input, textarea, [contenteditable]");
    if (schreibt && (befehl === "bearbeiten.zurueck" || befehl === "bearbeiten.wieder")) return;
    if (befehl) {
      ereignis.preventDefault();
      if (!ereignis.repeat) z.fuehreAus(befehl);
    } else if (GESPERRT.has(gedrueckt)) {
      ereignis.preventDefault();
    }
  }

  /** Das Rechtsklick-Menü des eingebauten Browsers bleibt Textfeldern vorbehalten. */
  function kontextmenue(ereignis: MouseEvent) {
    const ziel = ereignis.target as HTMLElement | null;
    if (!ziel?.closest?.("input, textarea, [contenteditable]")) ereignis.preventDefault();
  }

  /** Zeigt ein Tab eine andere Seite oder wird neu geladen, beginnt es wieder oben. */
  function oben(feld: HTMLElement, _seite: string) {
    return { update: () => void (feld.scrollTop = 0) };
  }
</script>

<svelte:window onkeydowncapture={taste} oncontextmenu={kontextmenue} />

<div class="rahmen">
  <Fensterleiste {titel} />

  {#if z.fehler}
    <main class="meldung"><Hinweis art="fehler">Der Kern antwortet nicht: {z.fehler}</Hinweis></main>
  {:else if !z.bereit}
    <main class="meldung"><p class="leise">Lade …</p></main>
  {:else if z.gesperrt}
    <Anmeldung />
  {:else}
    {#if z.ansicht === "menue"}
      <Hauptmenue />
    {/if}
    {#if z.meldung}
      <!-- Was gerade nicht geklappt hat, steht für alle Seiten an einer Stelle. -->
      <div class="meldungsleiste">
        <Hinweis art="fehler">{z.meldung}</Hinweis>
        <Knopf art="still" onclick={() => (z.meldung = null)}>Schließen</Knopf>
      </div>
    {/if}
    {#if z.notiz}
      <!-- Schwebt unten, damit beim Erscheinen nichts verrutscht. -->
      <div class="meldungsleiste notiz" data-testid="notiz">
        <Hinweis art="erfolg">{z.notiz}</Hinweis>
        {#if z.verlauf.naechsterZurueck && !z.notiz.startsWith("Rückgängig")}
          <Knopf art="still" onclick={() => z.zurueck()}>Rückgängig</Knopf>
        {/if}
        <Knopf art="still" aria-label="Nachricht schließen" onclick={() => (z.notiz = null)}>Schließen</Knopf>
      </div>
    {/if}
    <!-- Die Arbeitsfläche bleibt hinter dem Hauptmenü bestehen, damit nichts verloren geht. -->
    <div class="mitte" hidden={z.ansicht === "menue"}>
      {#if z.seitenleiste}
        <Seitenleiste />
      {/if}
      <main class="flaeche">
        {#each f.bereiche as bereich, index (index)}
          {#if index === 1}
            <Teiler anteil={f.anteil} onanteil={(p) => f.setzeAnteil(p)} />
          {/if}
          <!-- svelte-ignore a11y_no_static_element_interactions -->
          <div
            class="bereich"
            style:flex-grow={f.geteilt ? (index === 0 ? f.anteil : 100 - f.anteil) : 1}
            data-testid={`bereich-${index}`}
            data-bereich={index}
            onpointerdowncapture={() => (f.fokus = index)}
            onfocusin={() => (f.fokus = index)}
          >
            <Tableiste {index} />
            {#each bereich.tabs as tab (tab.nr)}
              <div class="inhalt" role="tabpanel" aria-label={seitentitel(tab.seite, z.bereiche)} hidden={tab.nr !== bereich.aktiv} use:oben={`${tab.seite} ${tab.stand}`}>
                {#key `${tab.seite} ${tab.stand}`}
                  <Seite seite={tab.seite} />
                {/key}
              </div>
            {/each}
          </div>
        {/each}
      </main>
    </div>
    {#if z.einrichtung}
      <Einrichtung />
    {/if}
    <Bildschirmschoner />
  {/if}
</div>

<style>
  .rahmen {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }
  .meldung {
    padding: var(--abstand-6) var(--abstand-5);
  }
  .meldungsleiste {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-2) var(--abstand-4);
    border-bottom: var(--rahmen) solid var(--rand);
    background: var(--flaeche-1);
  }
  .notiz {
    position: fixed;
    left: 50%;
    bottom: var(--abstand-5);
    transform: translateX(-50%);
    z-index: 30;
    width: min(46rem, calc(100vw - 2 * var(--abstand-5)));
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    box-shadow: var(--schatten-2);
  }
  .meldungsleiste :global(.hinweis) {
    flex: 1;
    margin: 0;
  }
  .mitte {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  .mitte[hidden] {
    display: none;
  }
  .flaeche {
    display: flex;
    flex: 1;
    min-width: 0;
  }
  .bereich {
    display: flex;
    flex-direction: column;
    flex-basis: 0;
    min-width: 0;
  }
  .inhalt {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overflow-x: clip;
  }
  .inhalt[hidden] {
    display: none;
  }
</style>
