<script lang="ts">
  // Die Figur eines Profils bearbeiten: wie sie heißt, aussieht und spricht
  // (0.5.0, Schritt 7). Sie ändert nur Sätze der App, nie einen Auftrag.
  import { tick, untrack, type Snippet } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Emblem from "../../design/Emblem.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import {
    dateiUrl, entferneKifigurbild, speichereKiprofil, waehleKifigurbild,
    type Kiemblem, type Kiereignis, type Kifigur, type Kifigurbild, type Kiprofilanzeige,
  } from "../../lib/kern";
  import { begruessung, figurname } from "../../lib/kifigur";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Rueckfrage from "../Rueckfrage.svelte";
  import { frischesProfil, fuehreZusammen } from "./profilstand";

  type Props = {
    anzeige: Kiprofilanzeige;
    laeuft: boolean;
    /** Führt etwas aus, zeigt einen Fehler bei `wo` und liefert, ob es geklappt hat. */
    tu: (wo: string, was: () => Promise<void>) => Promise<boolean>;
    meldung: Snippet<[string]>;
    onneu: (neu: Kiprofilanzeige) => void;
  };
  let { anzeige, laeuft, tu, meldung, onneu }: Props = $props();
  const z = holeZustand();

  const EMBLEME: [Kiemblem, string][] = [["feder", "Feder"], ["bild", "Bild"], ["funke", "Funke"], ["werkzeug", "Werkzeug"], ["buch", "Buch"], ["auge", "Auge"]];
  const EREIGNISSE: [Kiereignis, string][] = [
    ["gestartet", "Auftrag gestartet"], ["fertig", "Bericht fertig"], ["nichts_gefunden", "Nichts gefunden"],
    ["gescheitert", "Auftrag gescheitert"], ["angenommen", "Vorschlag angenommen"], ["abgelehnt", "Vorschlag abgelehnt"],
  ];
  const TON: { wert: Kifigur["tonfall"]; anzeige: string }[] = [{ wert: "sachlich", anzeige: "Sachlich" }, { wert: "herzlich", anzeige: "Herzlich" }, { wert: "foermlich", anzeige: "Förmlich" }];
  const MENGE: { wert: Kifigur["ausfuehrlichkeit"]; anzeige: string }[] = [
    { wert: "knapp", anzeige: "Knapp: keine Sätze der Figur" },
    { wert: "normal", anzeige: "Normal: Begrüßung und fertiger Bericht" },
    { wert: "ausfuehrlich", anzeige: "Ausführlich: bei jedem Ereignis" },
  ];
  const BILDER: { welches: Kifigurbild; name: string; fehlt: string }[] = [
    { welches: "portraet", name: "Porträt", fehlt: "Das Porträt lässt sich nicht zeigen. Vielleicht ist es auf diesem Gerät noch nicht da. Sonst wähle es neu oder entferne es." },
    { welches: "hintergrund", name: "Hintergrund", fehlt: "Der Hintergrund lässt sich nicht zeigen. Vielleicht ist er auf diesem Gerät noch nicht da. Sonst wähle ihn neu oder entferne ihn." },
  ];
  /** Womit die Farbwahl beginnt, solange die Akzentfarbe gilt. Das Feld selbst zeigt dann diese. */
  const ANFANG = "#8a6d3b";
  const BEGRUESSUNGEN = 20;

  /** Alles, was hier ein Feld hat. Die Bilder gehören nicht dazu, sie gelten sofort. */
  const felder = (f: Kifigur) => ({
    name: f.name, farbe: f.farbe, emblem: f.emblem, tonfall: f.tonfall, ausfuehrlichkeit: f.ausfuehrlichkeit,
    begruessungen: f.begruessungen.join("\n"), persoenlichkeit: f.persoenlichkeit, sprachstil: f.sprachstil,
    reaktionen: Object.fromEntries(EREIGNISSE.map(([e]) => [e, f.reaktionen[e] ?? ""])) as Record<Kiereignis, string>,
  });

  const p = $derived(anzeige.profil);
  // svelte-ignore state_referenced_locally
  let gespeichert = $state.raw(felder(anzeige.profil.figur));
  // svelte-ignore state_referenced_locally
  let e = $state(felder(anzeige.profil.figur));
  const geaendert = $derived(JSON.stringify(e) !== JSON.stringify(gespeichert));
  const zeilen = (text: string) => text.split("\n").map((b) => b.trim()).filter(Boolean);
  const begruessungen = $derived(zeilen(e.begruessungen));
  /** Die Figur, wie sie mit dem Eingetippten wäre. */
  const probe = $derived({ ...p, figur: { ...p.figur, ...e, begruessungen } });
  const gruss = $derived(begruessung(probe));
  let teil = $state<HTMLElement>();
  let verwerfen = $state(false);
  /** Pfade, die sich nicht laden ließen. */
  let bildfehlt = $state.raw<string[]>([]);

  $effect(() => {
    const neu = felder(p.figur);
    untrack(() => {
      // Was hier gerade eingetippt ist, bleibt stehen. Der Rest gilt, wie er jetzt ist.
      e = structuredClone(fuehreZusammen(gespeichert, $state.snapshot(e), neu));
      gespeichert = neu;
      bildfehlt = [];
    });
  });

  export const offen = () => geaendert;
  export const speichere = () =>
    tu("figur", async () => {
      if (begruessungen.length > BEGRUESSUNGEN) throw `Mehr als ${BEGRUESSUNGEN} Begrüßungen gehen nicht.`;
      const frisch = await frischesProfil(p.id);
      const s = fuehreZusammen(gespeichert, $state.snapshot(e), felder(frisch.figur));
      const neu = await speichereKiprofil({
        ...frisch,
        figur: {
          ...frisch.figur, ...s, begruessungen: zeilen(s.begruessungen),
          name: s.name.trim(), persoenlichkeit: s.persoenlichkeit.trim(), sprachstil: s.sprachstil.trim(),
          reaktionen: Object.fromEntries(Object.entries(s.reaktionen).map(([k, v]) => [k, v.trim()]).filter(([, v]) => v)),
        },
      });
      gespeichert = felder(neu.profil.figur);
      e = structuredClone(gespeichert);
      onneu(neu);
      z.melde("Die Figur ist gespeichert.");
    });

  /** Der gedrückte Knopf ist oft gleich weg oder gesperrt. */
  async function fokus(ziel: string) {
    await tick();
    teil?.querySelector<HTMLElement>(ziel)?.focus();
  }
  async function bild(welches: Kifigurbild, neu: boolean) {
    await tu("figurbild", async () => {
      const da = neu ? await waehleKifigurbild(p.id, welches) : await entferneKifigurbild(p.id, welches);
      if (da) onneu(da);
    });
    void fokus(`[data-bild="${welches}"]`);
  }
  const pfad = (welches: Kifigurbild) => (welches === "portraet" ? anzeige.portraet_pfad : anzeige.hintergrund_pfad);
  const zeigbar = (welches: Kifigurbild) => {
    const da = pfad(welches);
    return da && !bildfehlt.includes(da) ? da : null;
  };
  /** Auch, wenn die Datei fehlt: Entfernen soll dann noch gehen. */
  const hatBild = (welches: Kifigurbild) => !!(p.figur[welches] || pfad(welches));
  const portraet = $derived(zeigbar("portraet"));
  const hintergrund = $derived(zeigbar("hintergrund"));
  function verwirf() {
    verwerfen = false;
    e = structuredClone(gespeichert);
    void fokus("#kifigur");
  }
</script>

<section aria-labelledby="kifigur" bind:this={teil}>
  <h2 id="kifigur" tabindex="-1">Figur</h2>
  <p class="leise">Die Figur ändert nur, wie die App mit dir spricht. Claude bekommt davon nichts.</p>

  <div class="vorschau" data-testid="figurvorschau" style:--profilfarbe={e.farbe}>
    {#if hintergrund}<img class="hintergrund" src={dateiUrl(hintergrund, 960)} alt="" onerror={() => (bildfehlt = [...bildfehlt, hintergrund])} />{/if}
    <div class="reihe">
      {#if portraet}<img class="portraet" src={dateiUrl(portraet, 240)} alt="" onerror={() => (bildfehlt = [...bildfehlt, portraet])} />{:else}<Emblem name={e.emblem} farbe={e.farbe} />{/if}
      <div class="wer">
        <strong>{figurname(probe)}</strong>
        {#if gruss}<p>{gruss}</p>{/if}
      </div>
    </div>
  </div>

  <div class="reihe">
    {#each BILDER as b (b.welches)}
      <div class="reihe">
        <Knopf disabled={laeuft} data-bild={b.welches} onclick={() => bild(b.welches, true)}>{b.name} wählen …</Knopf>
        {#if hatBild(b.welches)}<Knopf art="still" disabled={laeuft} onclick={() => bild(b.welches, false)}>{b.name} entfernen</Knopf>{/if}
      </div>
    {/each}
  </div>
  <p class="leise">Bilder gelten sofort. Die App legt sich eine verkleinerte Kopie an.</p>
  {#each BILDER as b (b.welches)}{#if hatBild(b.welches) && !zeigbar(b.welches)}<Hinweis art="warnung" ruhig>{b.fehlt}</Hinweis>{/if}{/each}
  {@render meldung("figurbild")}

  <form aria-label="Figur bearbeiten" onsubmit={async (ev) => (ev.preventDefault(), fokus((await speichere()) ? "#kifigur" : "[type=submit]"))}>
    <Textfeld beschriftung="Name der Figur" bind:wert={e.name} maxlength={60} placeholder={p.name} disabled={laeuft} />
    <fieldset disabled={laeuft}>
      <legend>Emblem</legend>
      <div class="reihe">
        {#each EMBLEME as [wert, wort] (wert)}
          <label class="emblem"><input type="radio" name="kiemblem-{p.id}" value={wert} bind:group={e.emblem} /><Emblem name={wert} farbe={e.farbe} />{wort}</label>
        {/each}
      </div>
      {#if portraet}<p class="leise">Das Emblem steht nur da, wenn es kein Porträt gibt.</p>{/if}
    </fieldset>
    <div class="reihe">
      <label class="farbe"><span>Farbe</span><input type="color" class:app={!e.farbe} value={e.farbe ?? ANFANG} oninput={(ev) => (e.farbe = ev.currentTarget.value)} disabled={laeuft} /></label>
      {#if e.farbe}<Knopf art="still" disabled={laeuft} onclick={() => ((e.farbe = null), void fokus("[type=color]"))}>Farbe der App nehmen</Knopf>{:else}<span class="leise">Gerade gilt die Farbe der App.</span>{/if}
    </div>
    <p class="leise">Sie färbt Emblem und Rahmen. Nimm eine, die im hellen und im dunklen Design zu sehen ist.</p>
    <Auswahl beschriftung="Tonfall" bind:wert={e.tonfall} moeglichkeiten={TON} disabled={laeuft} nebenbei />
    <Auswahl beschriftung="Wie viel sie sagt" bind:wert={e.ausfuehrlichkeit} moeglichkeiten={MENGE} disabled={laeuft} nebenbei />
    <label class="feld">
      <span>Begrüßungen, eine je Zeile</span>
      <textarea rows="3" bind:value={e.begruessungen} readonly={laeuft}></textarea>
    </label>
    <p class="leise">Platzhalter wie {"{artikel}"} gehen hier nicht. Eine Zeile damit lässt die App weg.</p>
    <details>
      <summary>Eigene Sätze</summary>
      <div class="innen">
        <p class="leise">Bleibt ein Feld leer, gilt ein Satz im gewählten Tonfall. Einsetzen lassen sich {"{anzahl}"}, {"{artikel}"} und {"{kosten}"}. Ist ein Wert nicht bekannt, gilt auch dann der Satz im Tonfall.</p>
        {#each EREIGNISSE as [wert, wort] (wert)}<Textfeld beschriftung={wort} bind:wert={e.reaktionen[wert]} maxlength={300} disabled={laeuft} />{/each}
      </div>
    </details>
    <details>
      <summary>Beschreibung für dich</summary>
      <div class="innen">
        <p class="leise">Nur ein Merkzettel, zum Beispiel für neue Sätze. Weder die App noch Claude richtet sich danach.</p>
        <label class="feld">
          <span>Persönlichkeit</span>
          <textarea rows="3" maxlength="2000" bind:value={e.persoenlichkeit} readonly={laeuft}></textarea>
        </label>
        <label class="feld">
          <span>Sprachstil</span>
          <textarea rows="3" maxlength="2000" bind:value={e.sprachstil} readonly={laeuft}></textarea>
        </label>
      </div>
    </details>
    {@render meldung("figur")}
    <div class="reihe">
      <Knopf type="submit" art={geaendert ? "haupt" : "neben"} disabled={!geaendert || laeuft}>Figur speichern</Knopf>
      {#if geaendert}<Knopf art="still" disabled={laeuft} onclick={() => (verwerfen = true)}>Änderungen an der Figur verwerfen</Knopf>{/if}
    </div>
  </form>
</section>
{#if verwerfen}<Rueckfrage titel="Änderungen an der Figur verwerfen?" text="Was du an der Figur geändert und nicht gespeichert hast, ist danach weg." knopf="Verwerfen" gefahr onja={verwirf} onnein={() => (verwerfen = false)} />{/if}

<style>
  section,
  form,
  .innen {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
  }
  .reihe {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-2) var(--abstand-3);
  }
  p {
    margin: 0;
  }
  .vorschau {
    overflow: hidden;
    border: 2px solid var(--profilfarbe, var(--akzent));
    border-radius: var(--ecke-1);
  }
  .vorschau .reihe {
    flex-wrap: nowrap;
    padding: var(--abstand-3);
  }
  .hintergrund {
    display: block;
    width: 100%;
    height: 8rem;
    object-fit: cover;
  }
  .portraet {
    flex: none;
    width: 4.5rem;
    height: 4.5rem;
    border: 2px solid var(--profilfarbe, var(--akzent));
    border-radius: var(--ecke-1);
    object-fit: cover;
  }
  .wer {
    min-width: 0;
    overflow-wrap: anywhere;
  }
  legend {
    padding: 0 0 var(--abstand-2);
  }
  fieldset .leise {
    margin-top: var(--abstand-2);
  }
  input[type="radio"] {
    accent-color: var(--akzent);
  }
  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
  }
  .emblem,
  .farbe {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-2);
    min-height: var(--ziel);
  }
  .emblem {
    cursor: pointer;
  }
  .feld {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
  }
  .feld,
  .leise,
  .farbe,
  legend {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  summary {
    min-height: var(--ziel);
    align-content: center;
    cursor: pointer;
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
  input[type="color"] {
    width: calc(var(--ziel) * 1.6);
    height: var(--ziel);
    padding: var(--abstand-1);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    cursor: pointer;
  }
  /* Ohne eigene Farbe zeigt das Feld die, die wirklich gilt. */
  input[type="color"].app {
    background: var(--akzent) content-box;
  }
  input[type="color"].app::-webkit-color-swatch {
    visibility: hidden;
  }
</style>
