<script lang="ts">
  // Was ein Spieler über seine Anmeldung und seinen Ordner wissen sollte
  // (0.4.9): Er ist nur auf diesem PC angemeldet, oder alte Notizen liegen
  // nach einem neuen Kontoschlüssel noch verschlossen da. Sonst zeigt die
  // Karte nichts.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import Textfeld from "../design/Textfeld.svelte";
  import { fehlertext, hoere, ladeSpielerlage, oeffneAlteDaten, type Spielerlage } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  let lage = $state<Spielerlage | null>(null);
  let altes = $state("");
  let meldung = $state<{ art: "erfolg" | "fehler"; text: string } | null>(null);
  let beschaeftigt = $state(false);

  function lade() {
    Promise.resolve(ladeSpielerlage())
      .then((l) => (lage = l ?? null))
      .catch(() => {});
  }

  $effect(() => {
    lade();
    let vorbei = false;
    let loese: (() => void) | undefined;
    Promise.resolve(hoere<null>("serverwieder", lade))
      .then((f) => (vorbei ? f?.() : (loese = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      loese?.();
    };
  });

  async function oeffne(ereignis: SubmitEvent) {
    ereignis.preventDefault();
    if (altes === "" || beschaeftigt) return;
    beschaeftigt = true;
    meldung = null;
    try {
      lage = await oeffneAlteDaten(altes);
      altes = "";
      meldung = lage.alte_daten
        ? { art: "fehler", text: "Dieses Passwort hat nur einen Teil geöffnet. Der Rest liegt weiter verschlossen auf diesem PC." }
        : { art: "erfolg", text: "Deine alten Notizen und Favoriten sind wieder da, zusammen mit den neuen." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }
</script>

{#if lage?.nur_hier}
  <Karte titel="Nur auf diesem PC angemeldet">
    <p data-testid="nur-hier">
      Der Server war beim Anmelden nicht erreichbar. Bis du dich neu anmeldest, kommen keine neuen Inhalte, die Cloud ruht, und an deinem Konto
      lässt sich nichts ändern.
    </p>
    {#if lage.server_da}
      <p>Der Server ist jetzt wieder erreichbar.</p>
      <div><Knopf art="haupt" onclick={() => z.sperre()}>Neu anmelden</Knopf></div>
    {/if}
  </Karte>
{/if}

{#if lage?.alte_daten || meldung}
  <Karte titel="Alte Notizen und Favoriten">
    {#if lage?.alte_daten}
      <p data-testid="alte-daten">
        Dein Konto wurde zurückgesetzt. Notizen und Favoriten von vorher liegen noch auf diesem PC, verschlossen mit deinem alten Passwort. Sie
        sind nicht gelöscht.
      </p>
      {#if lage.alte_daten.oeffenbar}
        <form class="reihe" onsubmit={oeffne}>
          <div class="feld"><Textfeld beschriftung="Dein altes Passwort" type="password" bind:wert={altes} autocomplete="off" /></div>
          <Knopf type="submit" art="haupt" disabled={beschaeftigt || altes === ""}>{beschaeftigt ? "Wird geöffnet …" : "Öffnen"}</Knopf>
        </form>
      {:else}
        <p class="leise klein">Der Schlüssel dazu ist auf diesem PC nicht mehr vorhanden. Die Dateien liegen im Datenordner unter „alte-daten“.</p>
      {/if}
    {/if}
    {#if meldung}<Hinweis art={meldung.art}>{meldung.text}</Hinweis>{/if}
  </Karte>
{/if}

<style>
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--abstand-2);
  }
  .feld {
    flex: 1;
    min-width: 12rem;
  }
</style>
