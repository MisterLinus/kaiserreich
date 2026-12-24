<script lang="ts">
  // Wer die Sätze der Figuren schreibt (0.5.6): Claude oder die festen Sprüche
  // aus dem Profil. Gilt sofort und auf allen Geräten der Spielleitung.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Karte from "../../design/Karte.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, ladeKireaktionen, setzeKireaktionen, type Kireaktionsstand } from "../../lib/kern";
  import { ausDollar, inDollar } from "../../lib/ki";

  type Von = Kireaktionsstand["von"];
  let stand = $state.raw<Kireaktionsstand | null>(null);
  let von = $state<Von>("claude");
  let limit = $state("");
  let meldung = $state.raw<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let laeuft = $state(false);

  function nimm(neu: Kireaktionsstand) {
    [stand, von, limit] = [neu, neu.von, inDollar(neu.limit).replace(/\s\$/, "")];
  }
  untrack(() => {
    ladeKireaktionen()
      .then(nimm)
      .catch((f) => (meldung = { art: "fehler", text: fehlertext(f) }));
  });

  async function setze(neu: Von, betrag: number, text: string) {
    laeuft = true;
    meldung = null;
    try {
      nimm(await setzeKireaktionen(neu, betrag));
      meldung = { art: "erfolg", text };
    } catch (f) {
      if (stand) von = stand.von;
      meldung = { art: "fehler", text: fehlertext(f) };
    } finally {
      laeuft = false;
    }
  }
  function waehle() {
    if (stand && von !== stand.von) void setze(von, stand.limit, von === "claude" ? "Ab dem nächsten Bericht schreibt Claude die Reaktionen." : "Ab sofort gelten feste Sprüche. Dafür geht nichts mehr an Claude.");
  }
  function speichere(e: SubmitEvent) {
    e.preventDefault();
    const betrag = ausDollar(limit);
    if (!stand || betrag === null || betrag > stand.hoechstes_limit) {
      meldung = { art: "fehler", text: `Schreibe einen Betrag wie 3 oder 0,50${stand ? `, höchstens ${inDollar(stand.hoechstes_limit)}` : ""}.` };
      return;
    }
    void setze(stand.von, betrag, "Das Limit gilt ab sofort.");
  }
</script>

<Karte titel="Reaktionen der Figuren" {meldung}>
  {#if stand}
    <Auswahl beschriftung="Woher die Reaktionen kommen" bind:wert={von} onchange={waehle} disabled={laeuft} moeglichkeiten={[{ wert: "claude", anzeige: "Von Claude geschrieben" }, { wert: "fest", anzeige: "Feste Sprüche" }]} />
    <p class="leise">Claude schreibt nach jedem fertigen Bericht neue Sätze in der Art der Figur. Das ist eine eigene kleine Anfrage und ändert nichts am Bericht. Claude bekommt dafür die Beschreibung und Beispiele der Figur, den Namen des Artikels und die Titel der Punkte, aber keinen Artikeltext und kein Bild. Klappt es nicht, spricht die Figur mit ihren festen Sprüchen.</p>
    <form onsubmit={speichere}>
      <Textfeld beschriftung={`Eigenes Limit im Monat in $, höchstens ${inDollar(stand.hoechstes_limit)}`} inputmode="decimal" bind:wert={limit} />
      <Knopf type="submit" disabled={laeuft}>Limit speichern</Knopf>
    </form>
    <p class="leise">In diesem Monat: <span data-testid="ki-reaktionen">{inDollar(stand.verbraucht)}</span>. Das zählt auch im Monatslimit für alle Aufträge mit. Ist eines davon erreicht, gelten bis zum Monatsende feste Sprüche.</p>
  {/if}
  {#if meldung}<Hinweis art={meldung.art}>{meldung.text}</Hinweis>{/if}
</Karte>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--abstand-3);
  }
  form :global(.feld) {
    flex: 1 1 14rem;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
