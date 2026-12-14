<script lang="ts">
  // Der Fehlerbericht: was schiefging, auf diesem Gerät festgehalten. Nichts
  // davon geht ins Internet. Zum Weitergeben lässt er sich speichern oder kopieren.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    fehlertext,
    hoere,
    ladeFehlerbericht,
    ladeFehlerberichtText,
    leereFehlerbericht,
    merkeFehlerberichtGesehen,
    speichereFehlerbericht,
    type Fehlerberichtstand,
    type Fehlerquelle,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();

  let stand = $state<Fehlerberichtstand | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let fragtLeeren = $state(false);
  let alle = $state(false);

  const lade = () =>
    Promise.resolve(ladeFehlerbericht())
      .then((s) => (stand = s ?? null))
      .catch((e) => (meldung = { art: "fehler", text: fehlertext(e) }));

  $effect(() => {
    // Wer den Bericht öffnet, hat die Abstürze darin gesehen.
    Promise.resolve(merkeFehlerberichtGesehen())
      .then((s) => {
        stand = s ?? null;
        z.absturzHinweis = false;
      })
      .catch(() => lade());
  });

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<null>("fehlerbericht", () => void lade())
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  async function speichere() {
    meldung = null;
    try {
      const pfad = await speichereFehlerbericht();
      if (pfad) meldung = { art: "erfolg", text: `Der Bericht liegt jetzt hier: ${pfad}` };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  async function kopiere() {
    meldung = null;
    try {
      await navigator.clipboard.writeText(await ladeFehlerberichtText());
      meldung = { art: "erfolg", text: "Der Bericht liegt in der Zwischenablage." };
    } catch (e) {
      meldung = { art: "fehler", text: `Das Kopieren hat nicht geklappt: ${fehlertext(e)}` };
    }
  }

  async function leere() {
    fragtLeeren = false;
    try {
      stand = await leereFehlerbericht();
      meldung = { art: "erfolg", text: "Der Fehlerbericht ist leer." };
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  const QUELLE: Record<Fehlerquelle, string> = { oberflaeche: "Oberfläche", kern: "Kern", absturz: "Absturz" };
  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "medium" });
  const wann = (text: string) => {
    const datum = new Date(text);
    return Number.isNaN(datum.getTime()) ? text : zeit.format(datum);
  };
  const GRENZE = 20;
  const gezeigt = $derived(alle ? (stand?.eintraege ?? []) : (stand?.eintraege ?? []).slice(0, GRENZE));
</script>

<Karte titel="Fehlerbericht">
  <p class="leise">
    Geht in der App etwas schief, hält sie es hier fest. Der Bericht bleibt auf diesem Gerät und geht nie von selbst ins Internet. Er enthält
    Meldungen und Dateipfade, aber keine Texte aus deinen Welten. Zum Weitergeben speicherst oder kopierst du ihn selbst.
  </p>
  {#if stand}
    {#if stand.eintraege.length === 0}
      <p data-testid="bericht-leer">Bisher ist nichts schiefgegangen. Der Bericht ist leer.</p>
    {:else}
      <p class="klein" data-testid="bericht-anzahl">
        {stand.eintraege.length === 1 ? "1 Eintrag" : `${stand.eintraege.length} Einträge`}, der neueste zuerst.
      </p>
      <ul class="liste" aria-label="Einträge des Fehlerberichts">
        {#each gezeigt as eintrag, nr (nr)}
          <li class:absturz={eintrag.quelle === "absturz"}>
            <div class="kopf klein">
              <strong>{QUELLE[eintrag.quelle] ?? eintrag.quelle}</strong>
              <span class="leise">{wann(eintrag.zeit)}, Version {eintrag.version}{eintrag.anzahl > 1 ? `, ${eintrag.anzahl} Mal` : ""}</span>
            </div>
            <p class="text">{eintrag.meldung}</p>
            {#if eintrag.details}
              <details>
                <summary class="klein">Einzelheiten</summary>
                <pre>{eintrag.details}</pre>
              </details>
            {/if}
          </li>
        {/each}
      </ul>
      {#if !alle && stand.eintraege.length > GRENZE}
        <div><Knopf art="still" onclick={() => (alle = true)}>Alle {stand.eintraege.length} Einträge zeigen</Knopf></div>
      {/if}
    {/if}
    <div class="reihe">
      <Knopf onclick={speichere} disabled={stand.eintraege.length === 0}>Als Textdatei speichern …</Knopf>
      <Knopf onclick={kopiere} disabled={stand.eintraege.length === 0}>In die Zwischenablage kopieren</Knopf>
      {#if fragtLeeren}
        <Knopf art="gefahr" onclick={leere}>Wirklich leeren</Knopf>
        <Knopf art="still" onclick={() => (fragtLeeren = false)}>Abbrechen</Knopf>
      {:else}
        <Knopf art="still" onclick={() => (fragtLeeren = true)} disabled={stand.eintraege.length === 0}>Bericht leeren</Knopf>
      {/if}
    </div>
    <p class="leise klein">Datei des Berichts: <code>{stand.datei}</code></p>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
</Karte>

<style>
  .liste {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  li.absturz {
    border-color: var(--gefahr);
  }
  .kopf {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-1) var(--abstand-3);
  }
  .text {
    overflow-wrap: anywhere;
  }
  pre {
    margin: var(--abstand-1) 0 0;
    font-size: var(--text-klein);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
  summary {
    cursor: pointer;
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2) var(--abstand-3);
  }
  code {
    overflow-wrap: anywhere;
  }
</style>
