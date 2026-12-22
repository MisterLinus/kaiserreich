<script lang="ts">
  // Die Seite „Testwelt“ (0.5.0, Schritt 1): anlegen, zurücksetzen,
  // auffrischen und das Testprotokoll. Kopiert wird nur, solange keine Welt
  // offen ist. Ist sie offen, merkt die App den Auftrag vor und startet neu.
  import { onMount } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Knopf from "../design/Knopf.svelte";
  import {
    brichTestauftragAb,
    fehlertext,
    fuehreTestauftragAus,
    hoere,
    ladeTestlaeufe,
    ladeTestprotokoll,
    speichereTestprotokoll,
    starteTestweltNeu,
    type Testauftrag,
    type Testeintrag,
    type Testlauf,
    type Testpunkt,
    type Testprotokoll,
    type Teststand,
  } from "../lib/kern";
  import { laufZu, PRUEFPUNKTE } from "./punkte";
  import { groesse, zeitpunkt } from "./texte";

  let { stand, onschliessen }: { stand: Teststand; onschliessen?: () => void } = $props();

  let frage = $state<Testauftrag | null>(null);
  let lauf = $state<Testlauf | null>(null);
  let laeuft = $state(false);
  let bricht = $state(false);
  let fehler = $state<string | null>(null);
  let protokoll = $state<Testprotokoll | null>(null);
  let laeufe = $state<Testeintrag[]>([]);
  let gespeichert = $state<"ja" | "offen" | "nein">("ja");
  let uhr: ReturnType<typeof setTimeout> | null = null;

  const AUSGANG: Record<Testeintrag["ausgang"], string> = { laeuft: "läuft noch", fertig: "fertig", abgebrochen: "abgebrochen", gescheitert: "nicht ausgeführt", unterbrochen: "unterbrochen, die App endete vorher" };

  const anteil = $derived(lauf && lauf.gesamt > 0 ? Math.floor((100 * lauf.fertig) / lauf.gesamt) : 0);

  async function erledige(auftrag: Testauftrag) {
    frage = null;
    fehler = null;
    try {
      if (stand.offen) {
        await sichereProtokoll();
        await starteTestweltNeu(auftrag);
        return;
      }
      laeuft = true;
      await fuehreTestauftragAus(auftrag);
      await starteTestweltNeu(null);
    } catch (e) {
      fehler = fehlertext(e);
    } finally {
      laeuft = false;
      bricht = false;
      lauf = null;
    }
  }

  async function brichAb() {
    bricht = true;
    await brichTestauftragAb().catch(() => {});
  }

  const punkt = (kennung: string): Testpunkt => protokoll?.punkte[kennung] ?? { geht: null, notiz: "" };

  function setze(kennung: string, neu: Partial<Testpunkt>) {
    if (!protokoll) return;
    protokoll.punkte[kennung] = { ...punkt(kennung), ...neu };
    merkeVor();
  }

  function merkeVor() {
    gespeichert = "offen";
    if (uhr) clearTimeout(uhr);
    uhr = setTimeout(() => void sichereProtokoll(), 400);
  }

  async function sichereProtokoll() {
    if (uhr) clearTimeout(uhr);
    uhr = null;
    if (!protokoll || gespeichert === "ja") return;
    try {
      await speichereTestprotokoll($state.snapshot(protokoll));
      if (!uhr) gespeichert = "ja";
    } catch (e) {
      gespeichert = "nein";
      fehler = fehlertext(e);
    }
  }

  onMount(() => {
    ladeTestprotokoll()
      .then((p) => (protokoll = p))
      .catch((e) => (fehler = fehlertext(e)));
    ladeTestlaeufe()
      .then((l) => (laeufe = l))
      .catch((e) => (fehler = fehlertext(e)));
    const ab = hoere<Testlauf>("testweltlauf", (n) => (lauf = n.inhalt));
    // Nach dem Neustart wartet der Auftrag schon.
    if (!stand.offen && stand.auftrag) void erledige(stand.auftrag);
    return () => {
      void sichereProtokoll();
      void ab.then((weg) => weg());
    };
  });
</script>

<div class="seite">
  <header>
    <h1>Testwelt</h1>
    {#if onschliessen}<Knopf art="still" onclick={onschliessen}>Schließen</Knopf>{/if}
  </header>
  <p>
    Das ist die Testversion {stand.version}. Sie arbeitet nur an einer Kopie deiner Welt. Nichts davon kommt in die echte Welt, zum Server oder zu den Spielern.
  </p>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  <section aria-labelledby="t-kopie">
    <h2 id="t-kopie">Deine Kopie</h2>
    <dl>
      <dt>Echte Welt, nur lesen</dt>
      <dd>{stand.quelle ?? "nicht gefunden"}</dd>
      <dt>Hierhin wird geschrieben</dt>
      <dd>{stand.ordner}</dd>
      {#if stand.testwelt}
        <dt>Testwelt</dt>
        <dd>Kopie vom {zeitpunkt(stand.testwelt.vom)}, {stand.testwelt.dateien.toLocaleString("de-DE")} Dateien, {groesse(stand.testwelt.bytes)}</dd>
      {/if}
    </dl>

    {#if laeuft}
      <div class="lauf">
        <p role="status">{lauf?.was ?? "Alte Reste werden aufgeräumt"} … {anteil} %</p>
        <progress max="100" value={anteil} aria-label="Fortschritt"></progress>
        <p class="leise">
          {#if lauf}{groesse(lauf.fertig)} von {groesse(lauf.gesamt)}. {/if}Jede Datei wird danach mit dem Original verglichen. Die App öffnet die Testwelt dann von selbst.
        </p>
        <Knopf onclick={brichAb} disabled={bricht}>{bricht ? "Wird abgebrochen …" : "Abbrechen"}</Knopf>
      </div>
    {:else if frage}
      <div class="frage" role="alertdialog" aria-label="Wirklich?">
        <p>
          {#if frage === "auffrischen" && stand.testwelt}
            Deine Testwelt wird durch den heutigen Stand der echten Welt ersetzt. Alles, was du in der Testwelt geändert hast, ist danach weg.
          {:else if frage === "auffrischen"}
            Die echte Welt wird kopiert und dabei nur gelesen. Schließe vorher die normale App, damit sich währenddessen nichts ändert.
          {:else}
            Die Testwelt wird wieder wie am Anfang ({stand.anfang ? zeitpunkt(stand.anfang.vom) : ""}). Alles, was du in ihr geändert hast, ist danach weg.
          {/if}
        </p>
        {#if frage === "auffrischen" && stand.testwelt}<p>Schließe vorher die normale App, damit sich währenddessen nichts ändert.</p>{/if}
        <p class="leise">Deine echte Welt und das Testprotokoll bleiben, wie sie sind.</p>
        <div class="reihe">
          <Knopf art="haupt" onclick={() => frage && erledige(frage)}>{frage === "zuruecksetzen" ? "Ja, zurücksetzen" : stand.testwelt ? "Ja, auffrischen" : "Ja, anlegen"}</Knopf>
          <Knopf art="still" onclick={() => (frage = null)}>Doch nicht</Knopf>
        </div>
      </div>
    {:else if !stand.testwelt}
      <div class="reihe"><Knopf art="haupt" disabled={!stand.quelle} onclick={() => (frage = "auffrischen")}>Testwelt anlegen</Knopf></div>
      {#if !stand.quelle}<p class="leise">Öffne einmal die normale App. Sie merkt sich, wo deine Welt liegt.</p>{/if}
    {:else}
      <div class="reihe">
        {#if !stand.offen}<Knopf art="haupt" onclick={() => starteTestweltNeu(null)}>Vorhandene Testwelt öffnen</Knopf>{/if}
        <Knopf disabled={!stand.anfang} onclick={() => (frage = "zuruecksetzen")}>Zurücksetzen</Knopf>
        <Knopf disabled={!stand.quelle} onclick={() => (frage = "auffrischen")}>Auffrischen</Knopf>
      </div>
      <p class="leise">Zurücksetzen macht die Testwelt wieder wie am Anfang. Auffrischen holt den heutigen Stand der echten Welt.</p>
    {/if}
  </section>

  {#if protokoll && stand.testwelt && !laeuft}
    <section aria-labelledby="t-protokoll">
      <h2 id="t-protokoll">Testprotokoll, Schritt {stand.schritt}</h2>
      <ul>
        {#each PRUEFPUNKTE as p (p.kennung)}
          {@const jetzt = punkt(p.kennung)}
          {@const gelaufen = laufZu(p, laeufe)}
          <li>
            <div class="text">
              <strong>{p.titel}</strong>
              <span class="leise">{p.so}</span>
              {#if p.lauf}
                <span class="lauf-stand" class:offen={!gelaufen.belegt} data-testid={`lauf-${p.kennung}`}>
                  {#if gelaufen.lauf}
                    {gelaufen.belegt ? "Gelaufen" : "Noch nicht so gelaufen. Zuletzt"} am {zeitpunkt(gelaufen.lauf.wann)}: {AUSGANG[gelaufen.lauf.ausgang]}. {gelaufen.lauf.angaben}
                  {:else}
                    Noch nicht gelaufen
                  {/if}
                </span>
              {/if}
            </div>
            <div class="wahl" role="group" aria-label={p.titel}>
              <button type="button" class="geht" aria-pressed={jetzt.geht === true} onclick={() => setze(p.kennung, { geht: jetzt.geht === true ? null : true })}>Geht</button>
              <button type="button" class="nicht" aria-pressed={jetzt.geht === false} onclick={() => setze(p.kennung, { geht: jetzt.geht === false ? null : false })}>Geht nicht</button>
            </div>
            <input type="text" aria-label={`Notiz zu ${p.titel}`} placeholder="Notiz" value={jetzt.notiz} oninput={(e) => setze(p.kennung, { notiz: e.currentTarget.value })} />
          </li>
        {/each}
      </ul>
      <label class="sonst">
        <span>Was dir sonst auffällt</span>
        <textarea rows="3" value={protokoll.sonstiges} oninput={(e) => protokoll && ((protokoll.sonstiges = e.currentTarget.value), merkeVor())}></textarea>
      </label>
      <p class="leise" role="status">{gespeichert === "ja" ? "Gespeichert." : gespeichert === "offen" ? "Wird gespeichert …" : "Nicht gespeichert."}</p>
    </section>
  {/if}
</div>

<style>
  .seite {
    max-width: 52rem;
    margin: 0 auto;
    padding: var(--abstand-5);
    color: var(--text);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
    font-size: var(--text-titel);
  }
  h2 {
    margin: 0 0 var(--abstand-3);
    font-size: var(--text-gross);
  }
  section {
    margin-top: var(--abstand-5);
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--abstand-2) var(--abstand-4);
    margin: 0 0 var(--abstand-4);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-3);
  }
  progress {
    width: 100%;
    accent-color: var(--testfarbe);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) max-content;
    gap: var(--abstand-2) var(--abstand-4);
    align-items: center;
    padding: var(--abstand-3) 0;
    border-top: var(--rahmen) solid var(--rand);
  }
  li input {
    grid-column: 1 / -1;
  }
  .text {
    display: flex;
    flex-direction: column;
  }
  .lauf-stand {
    font-size: var(--text-klein);
  }
  .lauf-stand.offen {
    color: var(--warnung, var(--text-leise));
  }
  .wahl {
    display: flex;
    gap: var(--abstand-2);
  }
  .wahl button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .wahl .geht[aria-pressed="true"] {
    background: var(--erfolg);
    color: var(--flaeche-0);
  }
  .wahl .nicht[aria-pressed="true"] {
    background: var(--gefahr);
    color: var(--flaeche-0);
  }
  input,
  textarea {
    box-sizing: border-box;
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  .sonst {
    display: block;
    margin-top: var(--abstand-3);
  }
</style>
