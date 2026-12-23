<script module lang="ts">
  /** Angefangenes je Konto, wenn die Anmeldung mitten im Schreiben endet.
      Liegt nur im Speicher der App und nur für dasselbe Konto. */
  const angefangen = new Map<string, { art: Feedbackart; text: string }>();
</script>

<script lang="ts">
  // Feedback an die Spielleitung (Schritt 12g), nur für Spieler: Art, Text
  // und bis zu fünf Bilder. „Bildschirmfoto der App“ nimmt die App auf, wie
  // sie gerade aussieht; dieses Fenster versteckt sich dafür kurz. Bilder
  // kommen auch aus einer Datei oder mit Strg+V aus der Zwischenablage.
  // Version und geöffnete Seite gehen von selbst mit, der Fehlerbericht nur
  // mit Häkchen (ab Werk aus, E-125). Alles geht mit dem Kontoschlüssel
  // verschlossen hinaus; ohne Netz wartet es und geht später.
  import { onDestroy, tick, untrack } from "svelte";
  import { dialogfokus } from "../design/dialogfokus";
  import Knopf from "../design/Knopf.svelte";
  import {
    entferneFeedbackbild,
    fehlertext,
    fuegeFeedbackbildEin,
    ladeFeedbackausgang,
    nimmBildschirmfotoAuf,
    sendeFeedback,
    verwirfFeedbackentwurf,
    type Entwurfsbild,
    type Feedbackart,
  } from "../lib/kern";
  import { holeZustand } from "../lib/zustand.svelte";
  import Rueckfrage from "./Rueckfrage.svelte";

  const HOECHSTENS = 5;
  let { seite, version, onschliessen }: { seite: string; version: string; onschliessen: () => void } = $props();
  const z = holeZustand();

  const konto = untrack(() => z.schutz?.spieler?.konto ?? "");
  const vorher = angefangen.get(konto);
  angefangen.delete(konto);
  // Seine Bilder sind nicht mehr dabei; im Kern sollen sie nicht mitzählen.
  if (vorher) verwirfFeedbackentwurf().catch(() => {});

  let art = $state<Feedbackart>(vorher?.art ?? "fehler");
  let text = $state(vorher?.text ?? "");
  /** Gesendet oder verworfen: Dann bleibt nichts aufgehoben. */
  let erledigt = false;
  onDestroy(() => {
    if (konto && !erledigt && text.trim()) angefangen.set(konto, { art, text });
  });
  let bericht = $state(false);
  let bilder = $state<Entwurfsbild[]>([]);
  let fehler = $state<string | null>(null);
  let beschaeftigt = $state(false);
  let versteckt = $state(false);
  let wartend = $state(0);
  let datei = $state<HTMLInputElement | null>(null);
  let feld = $state<HTMLTextAreaElement | null>(null);

  const voll = $derived(bilder.length >= HOECHSTENS);
  const leer = $derived(!text.trim() && bilder.length === 0);

  $effect(() => {
    feld?.focus();
  });

  ladeFeedbackausgang()
    .then((a) => (wartend = a.wartend))
    .catch(() => {});

  const arten: { wert: Feedbackart; name: string }[] = [
    { wert: "fehler", name: "Fehler" },
    { wert: "wunsch", name: "Wunsch" },
    { wert: "sonstiges", name: "Sonstiges" },
  ];

  const bild = () => new Promise<void>((fertig) => requestAnimationFrame(() => fertig()));

  async function bildschirmfoto() {
    if (voll || beschaeftigt) return;
    fehler = null;
    beschaeftigt = true;
    versteckt = true;
    try {
      // Erst verschwinden lassen, dann aufnehmen.
      await tick();
      await bild();
      await bild();
      await new Promise((r) => setTimeout(r, 120));
      const b = await nimmBildschirmfotoAuf();
      bilder = [...bilder, b];
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      versteckt = false;
      beschaeftigt = false;
    }
  }

  async function nimmAuf(dateien: Blob[]) {
    fehler = null;
    for (const d of dateien) {
      if (bilder.length >= HOECHSTENS) {
        fehler = `Höchstens ${HOECHSTENS} Bilder je Feedback.`;
        break;
      }
      beschaeftigt = true;
      try {
        bilder = [...bilder, await fuegeFeedbackbildEin(d)];
      } catch (f) {
        fehler = fehlertext(f);
      } finally {
        beschaeftigt = false;
      }
    }
  }

  function gewaehlt(e: Event) {
    const eingabe = e.currentTarget as HTMLInputElement;
    const dateien = [...(eingabe.files ?? [])];
    eingabe.value = "";
    void nimmAuf(dateien);
  }

  function eingefuegt(e: ClipboardEvent) {
    const dateien = [...(e.clipboardData?.items ?? [])].filter((i) => i.kind === "file" && i.type.startsWith("image/")).map((i) => i.getAsFile()).filter((f): f is File => !!f);
    if (dateien.length === 0) return;
    e.preventDefault();
    void nimmAuf(dateien);
  }

  async function entferne(id: string) {
    bilder = bilder.filter((b) => b.id !== id);
    await entferneFeedbackbild(id).catch(() => {});
  }

  let verwerfen = $state(false);
  /** Text und Bilder gehen nicht ohne Nachfrage verloren. */
  function schliesse() {
    if (beschaeftigt) return;
    if (leer) verwirf();
    else verwerfen = true;
  }

  function verwirf() {
    erledigt = true;
    verwirfFeedbackentwurf().catch(() => {});
    onschliessen();
  }

  async function sende() {
    if (leer || beschaeftigt) return;
    fehler = null;
    beschaeftigt = true;
    try {
      const a = await sendeFeedback(
        art,
        text,
        seite,
        bericht,
        bilder.map((b) => b.id),
      );
      erledigt = true;
      angefangen.delete(konto);
      z.melde(a.gesendet ? "Danke! Dein Feedback ist bei der Spielleitung angekommen." : "Danke! Dein Feedback ist gespeichert und geht hinaus, sobald der Server erreichbar ist.");
      onschliessen();
    } catch (f) {
      fehler = fehlertext(f);
    } finally {
      beschaeftigt = false;
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="hintergrund"
  class:versteckt
  data-testid="feedbackfenster"
  onpaste={eingefuegt}
  use:dialogfokus={schliesse}
  onkeydown={(e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      void sende();
    }
  }}
>
  <div class="fenster" role="dialog" aria-modal="true" aria-labelledby="feedback-titel">
    <h2 id="feedback-titel">Feedback an die Spielleitung</h2>

    {#if vorher}<p class="leise klein" role="status">Dein angefangener Text ist noch da. Bilder hänge bitte neu an.</p>{/if}

    <fieldset class="arten">
      <legend>Worum geht es?</legend>
      {#each arten as a (a.wert)}
        <label class="art" class:gewaehlt={art === a.wert}>
          <input type="radio" name="feedbackart" value={a.wert} bind:group={art} />
          {a.name}
        </label>
      {/each}
    </fieldset>

    <label class="text">
      <span>Was ist dir aufgefallen?</span>
      <textarea bind:this={feld} bind:value={text} rows="6" maxlength="20000" placeholder="Was hast du gemacht, was ist passiert, was hättest du erwartet?"></textarea>
    </label>

    <div class="bilder">
      <div class="knoepfe-links">
        <Knopf onclick={bildschirmfoto} disabled={voll || beschaeftigt}>Bildschirmfoto der App</Knopf>
        <Knopf onclick={() => datei?.click()} disabled={voll || beschaeftigt}>Bild anhängen</Knopf>
        <input bind:this={datei} type="file" accept="image/*" multiple hidden onchange={gewaehlt} />
      </div>
      <p class="leise klein">Bis zu {HOECHSTENS} Bilder. Mit Strg+V fügst du ein Bild aus der Zwischenablage ein.</p>
      {#if bilder.length}
        <ul class="vorschauen" aria-label="Angehängte Bilder">
          {#each bilder as b, i (b.id)}
            <li>
              <img src={b.vorschau} alt={`Bild ${i + 1}`} />
              <button type="button" class="weg" aria-label={`Bild ${i + 1} entfernen`} title="Entfernen" onclick={() => entferne(b.id)}>×</button>
            </li>
          {/each}
        </ul>
      {/if}
    </div>

    <label class="haken">
      <input type="checkbox" bind:checked={bericht} />
      Fehlerbericht dieses Geräts mitschicken (ohne Dateipfade)
    </label>
    <p class="leise klein">Automatisch dabei: Version {version}, Seite „{seite}“. Nur die Spielleitung kann das Feedback lesen.</p>
    {#if wartend > 0}
      <p class="leise klein" role="status">{wartend === 1 ? "Ein früheres Feedback wartet" : `${wartend} frühere Feedbacks warten`} noch auf den Server.</p>
    {/if}
    {#if fehler}<p class="fehler" role="alert">{fehler}</p>{/if}

    <div class="knoepfe">
      <Knopf art="still" onclick={schliesse} disabled={beschaeftigt}>Abbrechen</Knopf>
      <Knopf art="haupt" onclick={sende} disabled={leer || beschaeftigt}>{beschaeftigt ? "Einen Moment …" : "Senden"}</Knopf>
    </div>
  </div>
</div>

{#if verwerfen}
  <Rueckfrage
    titel="Eingaben verwerfen?"
    text="Dein Feedback ist noch nicht gesendet."
    knopf="Verwerfen"
    nein="Weiter bearbeiten"
    gefahr
    onja={verwirf}
    onnein={() => (verwerfen = false)}
  />
{/if}

<style>
  .hintergrund {
    position: fixed;
    inset: var(--testband) 0 0 0;
    z-index: 60;
    display: grid;
    place-items: center;
    padding: var(--abstand-4);
    background: color-mix(in srgb, var(--flaeche-0) 60%, transparent);
  }
  /* Für das Bildschirmfoto: ganz weg, nicht nur durchsichtig. */
  .hintergrund.versteckt {
    display: none;
  }
  .fenster {
    width: min(38rem, 100%);
    max-height: 100%;
    overflow: auto;
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
    padding: var(--abstand-5);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    box-shadow: var(--schatten-2);
  }
  h2 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .arten {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
    margin: 0;
    padding: 0;
    border: 0;
  }
  .arten legend {
    margin-bottom: var(--abstand-2);
  }
  .art {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
    padding: 0 var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    cursor: pointer;
  }
  .art.gewaehlt {
    border-color: var(--akzent);
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  textarea {
    width: 100%;
    resize: vertical;
    font: inherit;
  }
  .bilder {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .knoepfe-links {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .vorschauen {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-2);
  }
  .vorschauen li {
    position: relative;
  }
  .vorschauen img {
    display: block;
    width: 7rem;
    height: 4.5rem;
    object-fit: cover;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  .weg {
    position: absolute;
    top: var(--abstand-1);
    right: var(--abstand-1);
    width: 1.5rem;
    height: 1.5rem;
    padding: 0;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-rund);
    background: var(--flaeche-1);
    color: var(--text);
    cursor: pointer;
    line-height: 1;
  }
  .haken {
    display: flex;
    align-items: center;
    gap: var(--abstand-2);
  }
  .knoepfe {
    display: flex;
    gap: var(--abstand-2);
    justify-content: flex-end;
  }
  .leise {
    color: var(--text-leise);
  }
  .klein {
    font-size: 0.9em;
  }
  .fehler {
    color: var(--gefahr);
  }
</style>
