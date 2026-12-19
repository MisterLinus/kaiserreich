<script lang="ts">
  // Kanka-Import eines Arbeitsbereichs und die Prüfliste danach. Neue
  // Einträge kommen direkt hinein. Was sich in Kanka geändert hat oder dort
  // entfernt wurde, wartet auf der Prüfliste auf „Übernehmen“ oder „Behalten“.
  import Hinweis from "../design/Hinweis.svelte";
  import Karte from "../design/Karte.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    brecheKankaImportAb,
    fehlertext,
    hoere,
    ladeKankabericht,
    ladeKankastand,
    ladePruefliste,
    starteKankaImport,
    waehleKankaAufbau,
    waehleKankaZuordnung,
    type Kankaergebnis,
    type Kankafortschritt,
    type Kankastand,
    type Prueffall,
  } from "../lib/kern";
  import { kankaabgleich } from "../lib/wiki.svelte";
  import { holeZustand } from "../lib/zustand.svelte";

  let { bereich }: { bereich: string } = $props();
  // Fehlt der Zustand (etwa in einem Test der Karte allein), öffnet der
  // Knopf nichts.
  const z = holeZustand() as ReturnType<typeof holeZustand> | undefined;

  let stand = $state<Kankastand | null>(null);
  let liste = $state<Prueffall[]>([]);
  let lauf = $state<Kankafortschritt | null>(null);
  let ergebnis = $state<Kankaergebnis | null>(null);
  let meldung = $state<{ art: "erfolg" | "fehler" | "info"; text: string } | null>(null);
  let bericht = $state<string | null>(null);
  let beschaeftigt = $state(false);

  async function lade() {
    try {
      stand = await ladeKankastand(bereich);
      liste = await ladePruefliste(bereich);
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    }
  }

  $effect(() => {
    bereich;
    lade();
  });

  $effect(() => {
    let ab: (() => void) | undefined;
    let vorbei = false;
    hoere<Kankafortschritt>("kanka", (n) => nimm(n.inhalt))
      ?.then((loese) => (vorbei ? loese() : (ab = loese)))
      .catch(() => {});
    return () => {
      vorbei = true;
      ab?.();
    };
  });

  function nimm(f: Kankafortschritt) {
    if (f.bereich !== bereich) return;
    if (f.laeuft) {
      lauf = f;
      return;
    }
    lauf = null;
    if (f.fehler) meldung = { art: "fehler", text: f.fehler };
    else if (f.abgebrochen) meldung = { art: "info", text: "Der Import wurde abgebrochen. Was schon angelegt war, bleibt; ein neuer Import macht dort weiter." };
    else if (f.ergebnis) {
      ergebnis = f.ergebnis;
      meldung = null;
    }
    bericht = null;
    lade();
  }

  async function mit(aktion: () => Promise<unknown>) {
    beschaeftigt = true;
    meldung = null;
    try {
      await aktion();
    } catch (e) {
      meldung = { art: "fehler", text: fehlertext(e) };
    } finally {
      beschaeftigt = false;
    }
  }

  const waehleAufbau = () =>
    mit(async () => {
      const neu = await waehleKankaAufbau(bereich);
      if (neu) stand = neu;
    });
  const waehleZuordnung = () =>
    mit(async () => {
      const neu = await waehleKankaZuordnung(bereich);
      if (neu) stand = neu;
    });
  const starte = () =>
    mit(async () => {
      ergebnis = null;
      if (await starteKankaImport(bereich)) lauf = { bereich, phase: "sichern", fertig: 0, gesamt: 0, laeuft: true, fehler: null, abgebrochen: false, ergebnis: null };
    });
  const zeigeBericht = () =>
    mit(async () => {
      bericht = bericht === null ? ((await ladeKankabericht(bereich)) ?? "") : null;
    });

  const zeit = new Intl.DateTimeFormat("de-DE", { dateStyle: "medium", timeStyle: "short" });
  const wann = (text: string | null) => {
    const datum = text ? new Date(text) : null;
    return datum && !Number.isNaN(datum.getTime()) ? zeit.format(datum) : null;
  };
  const prozent = $derived(lauf && lauf.gesamt > 0 ? Math.min(100, Math.floor((lauf.fertig / lauf.gesamt) * 100)) : 0);
  const schritt = $derived.by(() => {
    if (!lauf) return "";
    switch (lauf.phase) {
      case "sichern":
        return "Schritt 1 von 5: Der jetzige Stand wird gesichert.";
      case "lesen":
        return "Schritt 2 von 5: Der Export wird gelesen.";
      case "umwandeln":
        return `Schritt 3 von 5: Einträge werden umgewandelt (${lauf.fertig} von ${lauf.gesamt}).`;
      case "bilder":
        return `Schritt 4 von 5: Bilder werden kopiert (${lauf.fertig} von ${lauf.gesamt}).`;
      default:
        return "Schritt 5 von 5: Prüfliste und Bericht werden geschrieben.";
    }
  });
  const bereit = $derived(!!stand?.aufbau && !!stand?.zuordnung);
</script>

<Karte titel="Aus Kanka einlesen">
  <p class="leise">
    Liest einen entpackten Kanka-Export in diesen Arbeitsbereich ein. Vorher entsteht eine Sicherung. Neue Einträge kommen direkt hinein. Was
    sich in Kanka seit dem letzten Import geändert hat oder dort entfernt wurde, landet auf der Prüfliste, und du entscheidest für jeden Punkt
    selbst. Der Export selbst wird nur gelesen.
  </p>
  {#if stand}
    <ul class="vorbereitung">
      <li>
        <span>Aufbau (Kategorien und Felder): <strong>{stand.aufbau ? "hinterlegt" : "fehlt noch"}</strong></span>
        <Knopf art="still" disabled={beschaeftigt || !!lauf} onclick={waehleAufbau}>{stand.aufbau ? "Ersetzen …" : "Aufbau wählen …"}</Knopf>
      </li>
      <li>
        <span>Zuordnung (was aus Kanka wohin kommt): <strong>{stand.zuordnung ? "hinterlegt" : "fehlt noch"}</strong></span>
        <Knopf art="still" disabled={beschaeftigt || !!lauf} onclick={waehleZuordnung}>{stand.zuordnung ? "Ersetzen …" : "Zuordnung wählen …"}</Knopf>
      </li>
    </ul>
    {#if stand.letzter_import}
      <p class="klein">
        Letzter Import: {wann(stand.letzter_import)}, {stand.artikel} Artikel aus Kanka.
        {#if stand.export}<span class="leise">Export: <code>{stand.export}</code></span>{/if}
      </p>
    {/if}
  {/if}

  {#if lauf}
    <div class="lauf" data-testid="kanka-lauf">
      <progress max="100" value={lauf.gesamt > 0 ? prozent : undefined} aria-label="Fortschritt des Imports"></progress>
      <span class="klein">{schritt}</span>
    </div>
    <div><Knopf art="still" onclick={() => brecheKankaImportAb().catch(() => {})}>Import abbrechen</Knopf></div>
  {:else}
    <div class="reihe">
      <Knopf art="haupt" disabled={!bereit || beschaeftigt} onclick={starte}>Kanka-Export einlesen …</Knopf>
      {#if stand?.bericht}
        <Knopf art="still" disabled={beschaeftigt} onclick={zeigeBericht}>{bericht === null ? "Importbericht zeigen" : "Importbericht ausblenden"}</Knopf>
      {/if}
    </div>
    {#if !bereit && stand}
      <p class="leise klein">Bevor es losgeht, braucht der Arbeitsbereich einen Aufbau und eine Zuordnung.</p>
    {/if}
  {/if}

  {#if ergebnis}
    <Hinweis art="erfolg">
      Import fertig: {ergebnis.neu} neu, {ergebnis.unveraendert} unverändert, {ergebnis.geaendert + ergebnis.entfernt} auf der Prüfliste.
      {ergebnis.bilder_kopiert} Bilder kopiert.
      {ergebnis.handarbeit > 0 ? `Der Importbericht nennt ${ergebnis.handarbeit} Stellen für Handarbeit.` : ""}
    </Hinweis>
  {/if}
  {#if meldung}
    <Hinweis art={meldung.art}>{meldung.text}</Hinweis>
  {/if}
  {#if bericht !== null}
    <pre class="bericht" data-testid="kanka-bericht">{bericht}</pre>
  {/if}
</Karte>

{#if liste.length > 0}
  <Karte titel={`Kanka-Abgleich (${liste.length})`}>
    <p class="leise">
      {liste.length === 1 ? "Ein Artikel hat" : `${liste.length} Artikel haben`} sich in Kanka geändert oder {liste.length === 1 ? "ist" : "sind"} dort entfernt. Bis du
      entscheidest, bleibt alles in der App-Fassung. Im Abgleich siehst du beide Fassungen nebeneinander und wählst je Artikel eine.
    </p>
    <div><Knopf art="haupt" disabled={!!lauf} data-seite={kankaabgleich(bereich)} onclick={() => z?.flaeche.zeige(kankaabgleich(bereich))}>Kanka-Abgleich öffnen</Knopf></div>
  </Karte>
{/if}

<style>
  .vorbereitung {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .vorbereitung li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-2);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .lauf {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  progress {
    width: 100%;
    accent-color: var(--akzent);
  }
  code {
    overflow-wrap: anywhere;
  }
  pre {
    margin: 0;
    max-height: 28rem;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-size: 0.85em;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
</style>
