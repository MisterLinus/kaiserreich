<script lang="ts">
  // Der Einrichtungsassistent. Er erscheint beim allerersten Start und führt
  // in wenigen Schritten durch das Nötigste. Jeder Schritt lässt sich
  // überspringen; alles steht später auch in den Einstellungen.
  import AussehenKarte from "../ansichten/AussehenKarte.svelte";
  import DatenKarte from "../ansichten/DatenKarte.svelte";
  import Auswahl from "../design/Auswahl.svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, legeArbeitsbereichAn, type Art } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  // Weitere Schritte kommen hier dazu: das Admin-Passwort mit Schritt 8,
  // der Kanka-Import mit Phase 2.
  const SCHRITTE = [
    { id: "willkommen", titel: "Willkommen" },
    { id: "daten", titel: "Datenordner" },
    { id: "aussehen", titel: "Aussehen" },
    { id: "bereich", titel: "Erster Arbeitsbereich" },
    { id: "fertig", titel: "Fertig" },
  ] as const;

  let stelle = $state(0);
  const schritt = $derived(SCHRITTE[stelle]);
  const letzter = $derived(stelle === SCHRITTE.length - 1);

  const ARTEN: { wert: Art; anzeige: string }[] = [
    { wert: "welt", anzeige: "Welt" },
    { wert: "kampagne", anzeige: "Kampagne" },
    { wert: "schreibprojekt", anzeige: "Schreibprojekt" },
  ];
  let name = $state("");
  let art = $state<Art>("welt");
  let beschaeftigt = $state(false);
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);

  async function anlegen(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    beschaeftigt = true;
    try {
      const neu = await legeArbeitsbereichAn(name, art);
      await z.ladeBereiche();
      meldung = { art: "erfolg", text: `„${neu.name}“ ist angelegt.` };
      name = "";
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  let fenster = $state<HTMLElement | null>(null);
  // Mit jedem Schritt wandert der Fokus an den Anfang, auch für Vorleseprogramme.
  $effect(() => {
    void stelle;
    fenster?.focus();
  });

  function taste(ereignis: KeyboardEvent) {
    if (ereignis.key === "Escape") {
      ereignis.preventDefault();
      z.beendeEinrichtung();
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
        <p class="leise klein" data-testid="einrichtung-schritt">Schritt {stelle + 1} von {SCHRITTE.length}: {schritt.titel}</p>
      </div>
    </header>

    <div class="inhalt">
      {#if schritt.id === "willkommen"}
        <Karte titel="Willkommen">
          <p>Schön, dass du da bist. In vier kurzen Schritten ist Kaiserreich bereit.</p>
          <p class="leise">
            Du kannst jeden Schritt überspringen. Alles, was du hier einstellst, findest du später in den Einstellungen wieder, und
            den Assistenten startest du dort jederzeit erneut.
          </p>
        </Karte>
      {:else if schritt.id === "daten"}
        <p>Hier liegen deine Welten, Kampagnen und Einstellungen. Es ist ein gewöhnlicher Ordner, den du selbst sichern und mitnehmen kannst.</p>
        <DatenKarte />
      {:else if schritt.id === "aussehen"}
        {#if z.aussehen}
          {#key z.aussehenFremd}
            <AussehenKarte start={z.aussehen} bind:stand={z.aussehen} />
          {/key}
        {/if}
      {:else if schritt.id === "bereich"}
        <Karte titel="Erster Arbeitsbereich">
          <p class="leise">
            Ein Arbeitsbereich ist eine Welt, eine Kampagne oder ein Schreibprojekt mit eigenem Ordner. Du kannst jederzeit weitere
            anlegen.
          </p>
          {#if z.bereiche.length > 0}
            <p data-testid="einrichtung-bereiche">Schon vorhanden: {z.bereiche.map((b) => b.name).join(", ")}</p>
          {/if}
          <form onsubmit={anlegen}>
            <div class="breit">
              <Textfeld beschriftung="Name" bind:wert={name} placeholder="z. B. World of Empire" maxlength={100} />
            </div>
            <Auswahl beschriftung="Art" bind:wert={art} moeglichkeiten={ARTEN} />
            <Knopf type="submit" disabled={beschaeftigt || name.trim() === ""}>Anlegen</Knopf>
          </form>
          {#if meldung}
            <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
          {/if}
        </Karte>
      {:else}
        <Karte titel="Alles bereit">
          <p>Kaiserreich ist eingerichtet. Im Hauptmenü geht es mit „Weiter“ los.</p>
          <p class="leise">
            Später kommen hier zwei Schritte dazu: das Admin-Passwort, sobald der Admin-Schutz eingebaut ist, und der Import aus
            Kanka zusammen mit dem Wiki.
          </p>
        </Karte>
      {/if}
    </div>

    <footer>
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
    </footer>
  </div>
</div>

<style>
  .decke {
    position: absolute;
    inset: var(--leistenhoehe) 0 0 0;
    z-index: 20;
    display: grid;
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
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  .breit {
    flex: 1 1 14rem;
  }
</style>
