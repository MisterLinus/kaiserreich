<script lang="ts">
  // Das Feedback der Spieler (Schritt 12g), nur für die Spielleitung. Die
  // App holt es alle 30 Sekunden vom Server ab; „Jetzt abholen“ schaut
  // sofort. Jedes Feedback ist neu, gelesen oder erledigt. Wer es aufklappt,
  // hat es gelesen. Bilder öffnen sich groß mit einem Klick.
  import { onDestroy } from "svelte";
  import Hinweis from "../design/Hinweis.svelte";
  import Leerbild from "../design/Leerbild.svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import Rueckfrage from "../ansichten/Rueckfrage.svelte";
  import {
    fehlerart,
    fehlertext,
    holeFeedbackAb,
    hoere,
    ladeFeedback,
    ladeFeedbackbild,
    loescheFeedback,
    setzeFeedbackstatus,
    type Feedbackeingang,
    type Feedbackstatus,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";

  const z = holeZustand();
  const ARTEN: Record<string, string> = { fehler: "Fehler", wunsch: "Wunsch", sonstiges: "Sonstiges" };
  const STATUS: Record<Feedbackstatus, string> = { neu: "Neu", gelesen: "Gelesen", erledigt: "Erledigt" };
  type Filter = "offen" | "alle" | Feedbackstatus;

  let liste = $state<Feedbackeingang[]>([]);
  let filter = $state<Filter>("offen");
  let offen = $state<string | null>(null);
  /** Unter „Neu“ aufgeklappt: bleibt dort stehen, bis man es zuklappt. */
  let geradeGelesen = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  let holt = $state(false);
  /** Das letzte Abholen kam nicht durch: Ist die Liste leer, sagt das die ganze Seite. */
  let ohneServer = $state(false);
  let geladen = $state(false);
  let loeschen = $state<Feedbackeingang | null>(null);
  /** Blob-Adressen der Bilder je Feedback, solange die Seite steht. */
  let bilder = $state<Record<string, string[]>>({});
  let gross = $state<string | null>(null);

  const sichtbar = $derived(
    liste.filter((e) => (filter === "alle" ? true : filter === "offen" ? e.status !== "erledigt" : e.status === filter || (filter === "neu" && e.status === "gelesen" && e.id === geradeGelesen))),
  );
  const zahl = (s: Feedbackstatus) => liste.filter((e) => e.status === s).length;

  async function lade() {
    try {
      liste = await ladeFeedback();
      fehler = null;
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      geladen = true;
    }
  }

  async function abholen() {
    holt = true;
    try {
      liste = await holeFeedbackAb();
      fehler = null;
      ohneServer = false;
    } catch (f) {
      fehler = `Abholen ging gerade nicht: ${fehlertext(f)}`;
      ohneServer = fehlerart(f) !== "geraete_zuerst";
    } finally {
      holt = false;
    }
  }

  $effect(() => {
    void lade();
    let vorbei = false;
    let loese: (() => void) | undefined;
    Promise.resolve(hoere<{ namen: string[]; neu: number }>("feedback", () => void lade()))
      .then((f) => (vorbei ? f?.() : (loese = f)))
      .catch(() => {});
    return () => {
      vorbei = true;
      loese?.();
    };
  });
  onDestroy(() => {
    for (const l of Object.values(bilder)) for (const u of l) URL.revokeObjectURL(u);
  });

  async function setze(e: Feedbackeingang, status: Feedbackstatus) {
    try {
      const neu = await setzeFeedbackstatus(e.id, status);
      liste = liste.map((x) => (x.id === e.id ? neu : x));
      z.feedbackNeu = zahl("neu");
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  async function klappe(e: Feedbackeingang) {
    offen = offen === e.id ? null : e.id;
    geradeGelesen = filter === "neu" ? offen : null;
    if (offen !== e.id) return;
    if (e.status === "neu") await setze(e, "gelesen");
    if (e.bilder > 0 && !bilder[e.id]) {
      try {
        const urls: string[] = [];
        for (let nr = 1; nr <= e.bilder; nr++) urls.push(await ladeFeedbackbild(e.id, nr));
        bilder = { ...bilder, [e.id]: urls };
      } catch (f) {
        fehler = `Die Bilder ließen sich nicht laden: ${fehlertext(f)}`;
      }
    }
  }

  async function loesche(e: Feedbackeingang) {
    loeschen = null;
    try {
      await loescheFeedback(e.id);
      liste = liste.filter((x) => x.id !== e.id);
      z.feedbackNeu = zahl("neu");
      for (const u of bilder[e.id] ?? []) URL.revokeObjectURL(u);
    } catch (f) {
      fehler = fehlertext(f);
    }
  }

  const datum = (s: number) => new Date(s * 1000).toLocaleString("de-DE", { dateStyle: "medium", timeStyle: "short" });
</script>

<section class="feedback" aria-labelledby="feedback-ueberschrift">
  <header class="kopf">
    <h1 id="feedback-ueberschrift">Feedback der Spieler</h1>
    <Knopf onclick={abholen} disabled={holt}>{holt ? "Holt ab …" : "Jetzt abholen"}</Knopf>
  </header>
  <p class="leise">Was Spieler über den Feedback-Knopf schicken, holt die App alle 30 Sekunden vom Server. Es ist mit dem Konto des Spielers verschlossen; nur deine App öffnet es.</p>

  <div class="filter" role="group" aria-label="Zeigen">
    {#each [["offen", `Offen (${zahl("neu") + zahl("gelesen")})`], ["neu", `Neu (${zahl("neu")})`], ["erledigt", `Erledigt (${zahl("erledigt")})`], ["alle", `Alle (${liste.length})`]] as [wert, name] (wert)}
      <button type="button" aria-pressed={filter === wert} onclick={() => ((filter = wert as Filter), (geradeGelesen = null))}>{name}</button>
    {/each}
  </div>

  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}

  {#if geladen && liste.length === 0 && ohneServer}
    <Leerbild bild="server"><p class="leise">Der Server ist gerade nicht erreichbar. Die App versucht es weiter. Sobald er antwortet, erscheint hier neues Feedback.</p></Leerbild>
  {:else if geladen && sichtbar.length === 0}
    <p class="leise" data-testid="feedback-leer">{liste.length === 0 ? "Noch kein Feedback." : "Hier ist gerade nichts."}</p>
  {/if}

  <ul class="liste">
    {#each sichtbar as e (e.id)}
      <li class="eintrag" class:neu={e.status === "neu"} data-testid="feedback-eintrag">
        <button type="button" class="zeile" aria-expanded={offen === e.id} onclick={() => klappe(e)}>
          <span class="marke {e.art}">{ARTEN[e.art] ?? "Sonstiges"}</span>
          <span class="name">{e.name}</span>
          <span class="vorschau">{e.text.split("\n")[0]}</span>
          {#if e.bilder}<span class="leise klein">{e.bilder} {e.bilder === 1 ? "Bild" : "Bilder"}</span>{/if}
          <span class="leise klein">{datum(e.zeit)}</span>
          <span class="status {e.status}">{STATUS[e.status]}</span>
        </button>
        {#if offen === e.id}
          <div class="inhalt">
            <p class="volltext">{e.text || "(ohne Text)"}</p>
            <p class="leise klein">Version {e.version || "?"} · Seite „{e.seite || "?"}“</p>
            {#if bilder[e.id]?.length}
              <ul class="bilder" aria-label="Bilder">
                {#each bilder[e.id] as url, i (url)}
                  <li>
                    <button type="button" class="bildknopf" aria-label={`Bild ${i + 1} groß zeigen`} onclick={() => (gross = url)}>
                      <img src={url} alt={`Bild ${i + 1} von ${e.name}`} />
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
            {#if e.bericht}
              <details>
                <summary>Fehlerbericht des Geräts</summary>
                <pre>{e.bericht}</pre>
              </details>
            {/if}
            <div class="knoepfe">
              {#if e.status !== "erledigt"}
                <Knopf art="haupt" onclick={() => setze(e, "erledigt")}>Erledigt</Knopf>
              {:else}
                <Knopf onclick={() => setze(e, "gelesen")}>Wieder offen</Knopf>
              {/if}
              {#if e.status !== "neu"}
                <Knopf art="still" onclick={() => setze(e, "neu")}>Als neu markieren</Knopf>
              {/if}
              <Knopf art="gefahr" onclick={() => (loeschen = e)}>Löschen</Knopf>
            </div>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</section>

{#if gross}
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <div
    class="gross"
    role="dialog"
    aria-modal="true"
    aria-label="Bild groß"
    tabindex="-1"
    use:dialogfokus={() => (gross = null)}
    onclick={() => (gross = null)}
  >
    <img src={gross} alt="Bild groß" />
  </div>
{/if}

{#if loeschen}
  {@const e = loeschen}
  <Rueckfrage
    titel="Feedback löschen?"
    text={`Das Feedback von ${e.name} vom ${datum(e.zeit)} wird mit seinen Bildern gelöscht, auch auf deinen anderen Geräten.`}
    knopf="Löschen"
    gefahr
    onja={() => loesche(e)}
    onnein={() => (loeschen = null)}
  />
{/if}

<style>
  .feedback {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  .kopf {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--abstand-3);
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .filter {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .filter button {
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  .filter button[aria-pressed="true"] {
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .liste {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .eintrag {
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
  }
  .eintrag.neu {
    border-color: var(--akzent);
  }
  .zeile {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2) var(--abstand-3);
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .name {
    font-weight: 600;
  }
  .vorschau {
    flex: 1;
    min-width: 8rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .marke,
  .status {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    font-size: 0.85em;
  }
  .marke.fehler {
    border-color: var(--gefahr);
  }
  .marke.wunsch {
    border-color: var(--akzent);
  }
  .status.neu {
    border-color: var(--akzent);
    color: var(--akzent-text);
  }
  .status.erledigt {
    color: var(--text-leise);
  }
  .inhalt {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: 0 var(--abstand-3) var(--abstand-3);
  }
  .volltext {
    white-space: pre-wrap;
  }
  .bilder {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .bildknopf {
    padding: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: none;
    cursor: zoom-in;
  }
  .bildknopf img {
    display: block;
    width: 12rem;
    height: 7.5rem;
    object-fit: cover;
    border-radius: var(--ecke-1);
  }
  pre {
    max-height: 20rem;
    overflow: auto;
    font-family: var(--schrift-code);
    font-size: 0.85em;
    white-space: pre-wrap;
  }
  .knoepfe {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .gross {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 85%, transparent);
    cursor: zoom-out;
  }
  .gross img {
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    box-shadow: var(--schatten-2);
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: 0.9em;
  }
</style>
