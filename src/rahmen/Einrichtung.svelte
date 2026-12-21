<script lang="ts">
  // Der Einrichtungsassistent. Er erscheint beim allerersten Start und führt
  // in wenigen Schritten durch das Nötigste. Jeder Schritt lässt sich
  // überspringen; alles steht später auch in den Einstellungen.
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import DatenKarte from "../ansichten/DatenKarte.svelte";
  import EinspielKarte from "../ansichten/EinspielKarte.svelte";
  import Geraeteeinrichtung from "../ansichten/Geraeteeinrichtung.svelte";
  import SchutzKarte from "../ansichten/SchutzKarte.svelte";
  import Spielereinrichtung from "../ansichten/Spielereinrichtung.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  // Arbeitsbereiche gehören nicht hierher: Sie sind Sache des Admins und
  // werden auf der Übersicht angelegt. Der Kanka-Import kommt mit Phase 2 dazu.
  const SCHRITTE = [
    { id: "willkommen", titel: "Willkommen" },
    { id: "daten", titel: "Datenordner" },
    { id: "aussehen", titel: "Aussehen" },
    { id: "schutz", titel: "Admin-Passwort" },
    { id: "fertig", titel: "Fertig" },
  ] as const;

  let stelle = $state(0);
  /** Schritt 12f: „Von meinem anderen PC holen“ statt neu einrichten. */
  let geraeteweg = $state(false);
  const schritt = $derived(SCHRITTE[stelle]);
  const letzter = $derived(stelle === SCHRITTE.length - 1);

  let fenster = $state<HTMLElement | null>(null);
  // Mit jedem Schritt wandert der Fokus an den Anfang, auch für Vorleseprogramme.
  $effect(() => {
    void stelle;
    fenster?.focus();
  });

  function taste(ereignis: KeyboardEvent) {
    if (ereignis.key === "Escape") {
      ereignis.preventDefault();
      if (z.spielerweg) z.beendeSpielerweg();
      else z.beendeEinrichtung();
    }
  }
</script>

<div class="decke">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="assistent" role="dialog" aria-modal="true" aria-labelledby="einrichtung-titel" tabindex="-1" bind:this={fenster} onkeydown={taste}>
    <header>
      <img src="/logo.png" alt="" width="48" height="48" />
      <div>
        <h1 id="einrichtung-titel">Kaiserreich einrichten</h1>
        {#if z.spielerweg}
          <p class="leise klein" data-testid="einrichtung-schritt">Als Spieler: Ort, Einladung oder Spielerpaket, Passwort</p>
        {:else}
          <p class="leise klein" data-testid="einrichtung-schritt">Schritt {stelle + 1} von {SCHRITTE.length}: {schritt.titel}</p>
        {/if}
      </div>
    </header>

    <div class="inhalt">
      {#if z.spielerweg}
        <Spielereinrichtung fertig={() => z.beendeSpielerweg()} />
      {:else if geraeteweg}
        <Geraeteeinrichtung fertig={() => z.beendeEinrichtung()} zurueck={() => (geraeteweg = false)} />
      {:else if schritt.id === "willkommen"}
        <Karte titel="Willkommen">
          <p>Schön, dass du da bist. In vier kurzen Schritten ist Kaiserreich bereit.</p>
          <p class="leise">
            Du kannst jeden Schritt überspringen. Alles, was du hier einstellst, findest du später in den Einstellungen wieder, und
            den Assistenten startest du dort jederzeit erneut.
          </p>
        </Karte>
        {#if z.ersteinrichtung}
          <Karte titel="Du bist Spieler?">
            <p>Hast du von deiner Spielleitung eine Einladung oder ein Spielerpaket bekommen, geht es hier entlang.</p>
            <Knopf onclick={() => (z.spielerweg = true)}>Ich bin Spieler und habe eine Einladung</Knopf>
          </Karte>
          <Karte titel="Schon auf einem anderen PC eingerichtet?">
            <p>Läuft Kaiserreich bei dir schon auf einem anderen PC mit dem Abgleich deiner Geräte, holt sich dieser PC dort alles.</p>
            <Knopf onclick={() => (geraeteweg = true)}>Von meinem anderen PC holen</Knopf>
          </Karte>
        {/if}
      {:else if schritt.id === "daten"}
        <p>Hier liegen deine Welten, Kampagnen und Einstellungen. Es ist ein gewöhnlicher Ordner, den du selbst sichern und mitnehmen kannst.</p>
        <DatenKarte />
        <EinspielKarte neu />
      {:else if schritt.id === "aussehen"}
        {#if z.aussehen}
          {#key z.aussehenFremd}
            <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} />
          {/key}
        {/if}
      {:else if schritt.id === "schutz"}
        <SchutzKarte kurz />
      {:else}
        <Karte titel="Alles bereit">
          <p>Kaiserreich ist eingerichtet. Im Hauptmenü geht es mit „Weiter“ los.</p>
          <p class="leise">
            Welten, Kampagnen und Schreibprojekte legst du auf der Übersicht an. Später kommt hier noch ein Schritt dazu: der Import
            aus Kanka zusammen mit dem Wiki.
          </p>
        </Karte>
      {/if}
    </div>

    <footer>
      {#if z.spielerweg}
        {#if !z.schutz?.spielerordner}
          <Knopf art="still" onclick={() => (z.spielerweg = false)}>Zurück zur Einrichtung für die Spielleitung</Knopf>
        {/if}
      {:else if geraeteweg}
        <span class="platz"></span>
      {:else}
      {#if !letzter}
        <Knopf art="still" onclick={() => z.beendeEinrichtung()}>{z.ersteinrichtung ? "Einrichtung überspringen" : "Schließen"}</Knopf>
      {/if}
      <span class="platz"></span>
      {#if stelle > 0}
        <Knopf onclick={() => stelle--}>Zurück</Knopf>
      {/if}
      {#if letzter}
        <Knopf art="haupt" onclick={() => z.beendeEinrichtung()}>Fertig</Knopf>
      {:else}
        <Knopf art="haupt" onclick={() => stelle++}>Weiter</Knopf>
      {/if}
      {/if}
    </footer>
  </div>
</div>

<style>
  .decke {
    position: absolute;
    inset: var(--leistenhoehe) 0 0 0;
    z-index: 20;
    display: grid;
    /* Die Zeile darf nicht höher werden als das Fenster, sonst rutschen die Knöpfe unten hinaus. */
    grid-template: minmax(0, 1fr) / minmax(0, 1fr);
    place-items: center;
    padding: var(--abstand-4);
    background: var(--schleier);
    backdrop-filter: blur(6px);
  }
  .assistent {
    display: flex;
    flex-direction: column;
    width: min(46rem, 100%);
    max-height: 100%;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-0);
    box-shadow: var(--schatten-2);
    outline: none;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-5);
    border-bottom: var(--rahmen) solid var(--rand);
  }
  header h1 {
    font-size: var(--text-titel);
  }
  .inhalt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    padding: var(--abstand-5);
    min-height: 0;
    overflow-y: auto;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    padding: var(--abstand-4) var(--abstand-5);
    border-top: var(--rahmen) solid var(--rand);
  }
  .platz {
    flex: 1;
  }
</style>
