<script lang="ts">
  // Die Seite „Testwelt“ (0.5.0, Schritt 1): anlegen, zurücksetzen,
  // auffrischen und das Testprotokoll. Kopiert wird nur, solange keine Welt
  // offen ist. Ist sie offen, merkt die App den Auftrag vor und startet neu.
  import { onMount } from "svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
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
  import { laufZu, punkteIn, schritteBis } from "./punkte";
  import { angabentext, groesse, zeitpunkt } from "./texte";

  let { stand, onschliessen, onziel }: {
    stand: Teststand;
    onschliessen?: () => void;
    /** Öffnet eine Karte der Einstellungen. */
    onziel?: (ziel: string) => void;
  } = $props();

  let frage = $state<Testauftrag | null>(null);
  let lauf = $state<Testlauf | null>(null);
  let laeuft = $state(false);
  let bricht = $state(false);
  let fehler = $state<string | null>(null);
  /** Je Schritt ein Protokoll, der neueste Schritt zuerst. */
  let protokolle = $state<{ schritt: number; offen: boolean; inhalt: Testprotokoll }[]>([]);
  /** Welche Schritte noch zu speichern sind. */
  const ungespeichert = new Set<number>();
  let laeufe = $state<Testeintrag[]>([]);
  let gespeichert = $state<"ja" | "offen" | "nein">("ja");
  /** Wo zuletzt geschrieben wurde. Dort steht es, wenn das Speichern scheitert. */
  let zuletzt = $state("");
  let speicherfehler = $state("");
  /** Was erst geschieht, wenn jemand auf seine Notizen verzichtet. */
  let trotzdem = $state.raw<(() => unknown) | null>(null);
  let uhr: ReturnType<typeof setTimeout> | null = null;

  /** Was der Knopf tut, ohne Testwelt und mit einer, die dabei verschwindet (0.6.16). */
  const JA: Record<Testauftrag, [string, string]> = {
    probewelt: ["Probewelt anlegen", "Testwelt durch die Probewelt ersetzen"],
    spielerprobe: ["Ordner für den Spieler anlegen", "Testwelt durch den Spielerordner ersetzen"],
    auffrischen: ["Echte Welt kopieren", "Testwelt durch neue Kopie ersetzen"],
    zuruecksetzen: ["Auf den Anfang zurücksetzen", "Änderungen verwerfen und zurücksetzen"],
  };

  const AUSGANG: Record<Testeintrag["ausgang"], string> = { laeuft: "läuft noch", fertig: "fertig", abgebrochen: "abgebrochen", gescheitert: "gescheitert", unterbrochen: "unterbrochen, die App endete vorher" };

  const anteil = $derived(lauf && lauf.gesamt > 0 ? Math.floor((100 * lauf.fertig) / lauf.gesamt) : 0);

  async function erledige(auftrag: Testauftrag) {
    frage = null;
    fehler = null;
    try {
      if (stand.offen) return await neustart(auftrag);
      laeuft = true;
      await fuehreTestauftragAus(auftrag);
      await neustart(null);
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

  const punkt = (p: Testprotokoll, kennung: string): Testpunkt => p.punkte[kennung] ?? { geht: null, notiz: "" };
  /** Was noch nicht als „Geht“ abgehakt ist. */
  const offene = (schritt: number, p: Testprotokoll) => punkteIn(schritt).filter((x) => punkt(p, x.kennung).geht !== true);

  function setze(schritt: number, p: Testprotokoll, kennung: string, neu: Partial<Testpunkt>) {
    p.punkte[kennung] = { ...punkt(p, kennung), ...neu };
    merkeVor(schritt, kennung);
  }

  function merkeVor(schritt: number, wo: string) {
    ungespeichert.add(schritt);
    zuletzt = wo;
    gespeichert = "offen";
    if (uhr) clearTimeout(uhr);
    uhr = setTimeout(() => void sichereProtokoll(), 400);
  }

  /** Eins nach dem anderen, damit das Ergebnis auch für das gilt, was schon läuft. */
  let kette: Promise<void> = Promise.resolve();
  const sichereProtokoll = () => (kette = kette.then(sichere));

  async function sichere() {
    if (uhr) clearTimeout(uhr);
    uhr = null;
    for (const { schritt, inhalt } of protokolle) {
      if (!ungespeichert.delete(schritt)) continue;
      try {
        await speichereTestprotokoll(schritt, $state.snapshot(inhalt));
      } catch (e) {
        ungespeichert.add(schritt);
        gespeichert = "nein";
        speicherfehler = fehlertext(e);
      }
    }
    if (!uhr && ungespeichert.size === 0) gespeichert = "ja";
  }

  /** Geht erst weg, wenn die Notizen sicher sind oder jemand auf sie verzichtet. */
  async function verlasse(tu: () => unknown) {
    await sichereProtokoll();
    if (ungespeichert.size) trotzdem = tu;
    else await tu();
  }
  /** Der Verzicht gilt nur für dieses Weggehen. Klappt es nicht, sind die
      Notizen noch da und weiter ungespeichert. */
  function verzichte() {
    const tu = trotzdem;
    trotzdem = null;
    tu?.();
  }
  export const schliesse = () => verlasse(() => onschliessen?.());
  const neustart = (auftrag: Testauftrag | null) => verlasse(() => starteTestweltNeu(auftrag).catch((e) => (fehler = fehlertext(e))));

  onMount(() => {
    const schritte = schritteBis(stand.schritt);
    // Ist eines unlesbar, bleiben die anderen da.
    void Promise.allSettled(schritte.map((s) => ladeTestprotokoll(s))).then((alle) => {
      protokolle = alle.flatMap((a, i) => {
        if (a.status === "rejected") {
          fehler = fehlertext(a.reason);
          return [];
        }
        // Auch ein früherer Schritt steht offen da, solange etwas darin fehlt.
        return [{ schritt: schritte[i], offen: i === 0 || offene(schritte[i], a.value).length > 0, inhalt: a.value }];
      });
    });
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

{#snippet ungesichert(wo: string)}
  {#if gespeichert === "nein" && zuletzt === wo}
    <div class="ungesichert">
      <Hinweis art="fehler">Nicht gespeichert: {speicherfehler}</Hinweis>
      <Knopf onclick={() => void sichereProtokoll()}>Noch einmal speichern</Knopf>
    </div>
  {/if}
{/snippet}

<div class="seite">
  <header>
    <h1>Testwelt</h1>
    {#if onschliessen}<Knopf art="still" onclick={schliesse}>Schließen</Knopf>{/if}
  </header>
  <p>
    Das ist die Testversion {stand.version}. Sie arbeitet an einer Kopie deiner Welt oder an der erfundenen Probewelt. Nichts davon kommt in die echte Welt, zum echten Server oder zu den Spielern. Zum Testserver kommt nur die Probewelt, nie die Kopie.
  </p>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  <section aria-labelledby="t-kopie">
    <h2 id="t-kopie">{stand.testwelt?.probe ? "Die Probewelt" : "Deine Kopie"}</h2>
    <dl>
      <dt>Echte Welt, nur lesen</dt>
      <dd>{stand.quelle ?? "nicht gefunden"}</dd>
      <dt>Hierhin wird geschrieben</dt>
      <dd>{stand.ordner}</dd>
      {#if stand.testwelt}
        <dt>Testwelt</dt>
        <dd>{stand.testwelt.probe ? "Erfunden, angelegt am" : "Kopie vom"} {zeitpunkt(stand.testwelt.vom)}, {stand.testwelt.dateien.toLocaleString("de-DE")} Dateien, {groesse(stand.testwelt.bytes)}</dd>
      {/if}
    </dl>

    {#if laeuft}
      <div class="lauf">
        <p role="status">{lauf?.was ?? "Alte Reste werden aufgeräumt"} … {anteil} %</p>
        <progress max="100" value={anteil} aria-label="Fortschritt"></progress>
        <p class="leise">
          {#if lauf}{groesse(lauf.fertig)} von {groesse(lauf.gesamt)}.{" "}{/if}Jede Datei wird danach mit dem Original verglichen. Die App öffnet die Testwelt dann von selbst.
        </p>
        <Knopf onclick={brichAb} disabled={bricht}>{bricht ? "Wird abgebrochen …" : "Abbrechen"}</Knopf>
      </div>
    {:else if frage}
      <div class="frage" role="alertdialog" aria-label="Wirklich?">
        <p>
          {#if frage === "probewelt"}
            Angelegt wird eine kleine erfundene Welt. Nur mit ihr verbindet sich die Testversion mit dem Testserver.{stand.testwelt ? " Sie ersetzt deine jetzige Testwelt. Alles, was du in der geändert hast, ist danach weg." : ""}
          {:else if frage === "spielerprobe"}
            Angelegt wird ein leerer Ordner. Darin trittst du der Probewelt mit einer Einladung als Spieler bei.{stand.testwelt ? " Er ersetzt deine jetzige Testwelt. Alles, was du in der geändert hast, ist danach weg." : ""}
          {:else if frage === "auffrischen" && stand.testwelt}
            Deine Testwelt wird durch den heutigen Stand der echten Welt ersetzt. Alles, was du in der Testwelt geändert hast, ist danach weg.
          {:else if frage === "auffrischen"}
            Die echte Welt wird kopiert und dabei nur gelesen. Schließe vorher die normale App, damit sich währenddessen nichts ändert.
          {:else}
            Die Testwelt wird wieder wie am Anfang ({stand.anfang ? zeitpunkt(stand.anfang.vom) : ""}). Alles, was du in ihr geändert hast, ist danach weg.
          {/if}
        </p>
        {#if stand.testwelt}<p>Auch Berichte, Entscheidungen und Profile in der Testwelt gehen dabei verloren.</p>{/if}
        {#if frage === "auffrischen" && stand.testwelt}<p>Schließe vorher die normale App, damit sich währenddessen nichts ändert.</p>{/if}
        <p class="leise">Deine echte Welt und das Testprotokoll bleiben, wie sie sind.</p>
        <div class="reihe">
          <Knopf art="haupt" onclick={() => frage && erledige(frage)}>{JA[frage][stand.testwelt ? 1 : 0]}</Knopf>
          <Knopf art="still" onclick={() => (frage = null)}>Doch nicht</Knopf>
        </div>
      </div>
    {:else if !stand.testwelt}
      <div class="reihe">
        <Knopf art="haupt" onclick={() => (frage = "probewelt")}>Probewelt anlegen</Knopf>
        <Knopf onclick={() => (frage = "spielerprobe")}>Als Spieler beitreten</Knopf>
        <Knopf disabled={!stand.quelle} onclick={() => (frage = "auffrischen")}>Kopie der echten Welt anlegen</Knopf>
      </div>
      <p class="leise">Die Probewelt ist erfunden und darf zum Testserver. Eine Kopie deiner Welt bleibt immer auf diesem PC.</p>
      {#if !stand.quelle}<p class="leise">Öffne einmal die normale App. Sie merkt sich, wo deine Welt liegt.</p>{/if}
    {:else}
      <div class="reihe">
        {#if !stand.offen}<Knopf art="haupt" onclick={() => ((fehler = null), void neustart(null))}>Vorhandene Testwelt öffnen</Knopf>{/if}
        <Knopf disabled={!stand.anfang} onclick={() => (frage = "zuruecksetzen")}>Auf den Anfang zurücksetzen</Knopf>
        <Knopf disabled={!stand.quelle} onclick={() => (frage = "auffrischen")}>{stand.testwelt.probe ? "Probewelt durch Kopie der echten Welt ersetzen" : "Durch neue Kopie der echten Welt ersetzen"}</Knopf>
        {#if !stand.testwelt.probe}<Knopf onclick={() => (frage = "probewelt")}>Durch die Probewelt ersetzen</Knopf>{/if}
      </div>
      <p class="leise">Jeder dieser Knöpfe fragt noch einmal nach. Was du in der Testwelt geändert hast, ist danach weg; deine echte Welt bleibt, wie sie ist.</p>
    {/if}
  </section>

  {#if protokolle.length && stand.testwelt && !laeuft}
    <section aria-labelledby="t-protokoll">
      <h2 id="t-protokoll">Testprotokoll</h2>
      {#each protokolle as g (g.schritt)}
        {@const fehlt = offene(g.schritt, g.inhalt)}
        <details data-testid={`schritt-${g.schritt}`} bind:open={g.offen}>
          <summary>Schritt {g.schritt}: {fehlt.length === 0 ? "alles geht" : `noch offen: ${fehlt.map((p) => p.titel).join(", ")}`}</summary>
          <ul>
            {#each punkteIn(g.schritt) as p (p.kennung)}
            {@const jetzt = punkt(g.inhalt, p.kennung)}
            {@const gelaufen = laufZu(p, laeufe)}
            <li>
              <div class="text">
                <strong>{p.titel}</strong>
                <span class="leise">{p.so}</span>
                {#if p.lauf}
                  <span class="lauf-stand" class:offen={!gelaufen.belegt} data-testid={`lauf-${p.kennung}`}>
                    {#if gelaufen.lauf}
                      {gelaufen.belegt ? "Gelaufen" : "Noch nicht so gelaufen. Zuletzt"} am {zeitpunkt(gelaufen.lauf.wann)}: {AUSGANG[gelaufen.lauf.ausgang]}{gelaufen.lauf.angaben ? `. ${angabentext(gelaufen.lauf.angaben)}` : ""}
                    {:else}
                      Noch nicht gelaufen
                    {/if}
                  </span>
                  {#if gelaufen.auch}
                    <span class="lauf-stand offen" data-testid={`auch-${p.kennung}`}>Außerdem am {zeitpunkt(gelaufen.auch.wann)}: {AUSGANG[gelaufen.auch.ausgang]}. {angabentext(gelaufen.auch.angaben)}</span>
                  {/if}
                {/if}
                {#if p.ziel && onziel}
                  {@const ziel = p.ziel}
                  <span><Knopf art={ziel === "messung" ? "haupt" : "still"} aria-label={`Dorthin: ${p.titel}`} onclick={() => void verlasse(() => onziel(ziel))}>{ziel === "messung" ? "Zur Messung" : "Zu „KI: Zugang und Kosten“"}</Knopf></span>
                {/if}
              </div>
              <div class="wahl" role="group" aria-label={p.titel}>
                <button type="button" class="geht" aria-pressed={jetzt.geht === true} onclick={() => setze(g.schritt, g.inhalt, p.kennung, { geht: jetzt.geht === true ? null : true })}>Geht</button>
                <button type="button" class="nicht" aria-pressed={jetzt.geht === false} onclick={() => setze(g.schritt, g.inhalt, p.kennung, { geht: jetzt.geht === false ? null : false })}>Geht nicht</button>
              </div>
              <textarea class="notiz" rows="1" aria-label={`Notiz zu ${p.titel}`} placeholder="Notiz" value={jetzt.notiz} oninput={(e) => setze(g.schritt, g.inhalt, p.kennung, { notiz: e.currentTarget.value })}></textarea>
              {@render ungesichert(p.kennung)}
            </li>
            {/each}
          </ul>
          <label class="sonst">
            <span>Was dir sonst auffällt</span>
            <textarea rows="3" value={g.inhalt.sonstiges} oninput={(e) => ((g.inhalt.sonstiges = e.currentTarget.value), merkeVor(g.schritt, `sonstiges-${g.schritt}`))}></textarea>
          </label>
          {@render ungesichert(`sonstiges-${g.schritt}`)}
        </details>
      {/each}
      <p class="leise" role="status">{gespeichert === "ja" ? "Gespeichert." : gespeichert === "offen" ? "Wird gespeichert …" : "Nicht gespeichert."}</p>
    </section>
  {/if}
</div>

{#if trotzdem}
  <Rueckfrage
    titel="Notizen verwerfen?"
    text={`Das Testprotokoll lässt sich nicht speichern: ${speicherfehler} Gehst du jetzt weg, sind die letzten Notizen verloren.`}
    knopf="Trotzdem weiter"
    nein="Hier bleiben"
    gefahr
    onja={verzichte}
    onnein={() => (trotzdem = null)}
  />
{/if}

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
  .lauf,
  .frage {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--abstand-3);
  }
  .reihe + .leise {
    margin-top: var(--abstand-2);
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
  .notiz,
  .ungesichert {
    grid-column: 1 / -1;
  }
  .ungesichert {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-3);
    margin-top: var(--abstand-2);
  }
  details + details {
    margin-top: var(--abstand-4);
  }
  summary {
    min-height: var(--ziel);
    padding-bottom: var(--abstand-2);
    font-weight: 600;
    cursor: pointer;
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
  textarea {
    box-sizing: border-box;
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  /* Wächst mit dem Text. */
  .notiz {
    field-sizing: content;
  }
  .sonst {
    display: block;
    margin-top: var(--abstand-3);
  }
</style>
