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
    dateiUrl, entferneKifigurbild, liesKifigurEin, speichereKiprofil, waehleKifigurbild, waehleKifigurdatei,
    type Kiemblem, type Kifigur, type Kifigurvorschau, type Kilage, type Kiprofilanzeige,
  } from "../../lib/kern";
  import { LAGEN, LAGENLISTE, figurname, grusslage, mimik, probespruch, spruecheVon } from "../../lib/kifigur";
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
  /** Die Begrüßungen haben oben ihr eigenes Feld. */
  const MIT_SPRUECHEN = LAGENLISTE.filter((l) => l !== "begruessung");
  const TON: { wert: Kifigur["tonfall"]; anzeige: string }[] = [{ wert: "sachlich", anzeige: "Sachlich" }, { wert: "herzlich", anzeige: "Herzlich" }, { wert: "foermlich", anzeige: "Förmlich" }];
  const MENGE: { wert: Kifigur["ausfuehrlichkeit"]; anzeige: string }[] = [
    { wert: "knapp", anzeige: "Knapp: keine Sätze der Figur" },
    { wert: "normal", anzeige: "Normal: Begrüßung und fertiger Bericht" },
    { wert: "ausfuehrlich", anzeige: "Ausführlich: bei jedem Ereignis" },
  ];
  const BILDER: { welches: "portraet" | "hintergrund"; name: string; fehlt: string }[] = [
    { welches: "portraet", name: "Grundbild", fehlt: "Das Grundbild lässt sich nicht zeigen. Vielleicht ist es auf diesem Gerät noch nicht da. Sonst wähle es neu oder entferne es." },
    { welches: "hintergrund", name: "Hintergrund", fehlt: "Der Hintergrund lässt sich nicht zeigen. Vielleicht ist er auf diesem Gerät noch nicht da. Sonst wähle ihn neu oder entferne ihn." },
  ];
  /** Womit die Farbwahl beginnt, solange die Akzentfarbe gilt. Das Feld selbst zeigt dann diese. */
  const ANFANG = "#8a6d3b";
  /** So viele Sprüche gehen je Lage, je bis zu 300 Zeichen. */
  const HOECHSTENS = 20;
  const ZEICHEN = 300;
  /** Womit die Probeansicht die Platzhalter füllt. */
  const PROBEWERTE = { anzahl: 4, artikel: "Beispielartikel", kosten: "0,03 $" };

  const einzelsatz = (f: Kifigur, l: Kilage) => (LAGEN[l].ereignis === l ? (f.reaktionen[LAGEN[l].ereignis] ?? "") : "");
  /** Alles, was hier ein Feld hat. Die Bilder gehören nicht dazu, sie gelten sofort. */
  const felder = (f: Kifigur) => ({
    name: f.name, farbe: f.farbe, emblem: f.emblem, tonfall: f.tonfall, ausfuehrlichkeit: f.ausfuehrlichkeit,
    begruessungen: f.begruessungen.join("\n"), persoenlichkeit: f.persoenlichkeit, sprachstil: f.sprachstil,
    // Bis 0.5.5 gab es je Ereignis nur einen Satz. Er steht hier als einziger Spruch.
    sprueche: Object.fromEntries(MIT_SPRUECHEN.map((l) => [l, (spruecheVon(f, l).length ? spruecheVon(f, l) : [einzelsatz(f, l)]).join("\n")])) as Record<Kilage, string>,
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
  const alsListen = (s: Record<Kilage, string>) => Object.fromEntries(MIT_SPRUECHEN.map((l) => [l, zeilen(s[l])]).filter(([, t]) => t.length)) as Kifigur["sprueche"];
  const probe = $derived({ ...p, figur: { ...p.figur, ...e, begruessungen, reaktionen: {}, sprueche: alsListen(e.sprueche) } });
  /** Die Probeansicht: welche Lage, und der wievielte Spruch. */
  let lage = $state<Kilage>(grusslage() === "begruessung" ? "begruessung" : "nach_mitternacht");
  let nr = $state(0);
  const zeige = (l: Kilage) => ([lage, nr] = [l, 0]);
  const blaettere = (um: number) => zeige(LAGENLISTE[(LAGENLISTE.indexOf(lage) + um + LAGENLISTE.length) % LAGENLISTE.length]);
  const sagt = $derived(probespruch(probe, lage, nr, PROBEWERTE));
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
      for (const l of LAGENLISTE) {
        const da = zeilen(l === "begruessung" ? e.begruessungen : e.sprueche[l]);
        if (da.length > HOECHSTENS) throw `„${LAGEN[l].name}“: Mehr als ${HOECHSTENS} Sprüche gehen nicht.`;
        if (da.some((t) => t.length > ZEICHEN)) throw `„${LAGEN[l].name}“: Ein Spruch ist länger als ${ZEICHEN} Zeichen.`;
      }
      const frisch = await frischesProfil(p.id);
      const s = fuehreZusammen(gespeichert, $state.snapshot(e), felder(frisch.figur));
      const neu = await speichereKiprofil({
        ...frisch,
        figur: {
          ...frisch.figur, ...s, begruessungen: zeilen(s.begruessungen),
          name: s.name.trim(), persoenlichkeit: s.persoenlichkeit.trim(), sprachstil: s.sprachstil.trim(),
          reaktionen: {},
          sprueche: alsListen(s.sprueche),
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
  async function bild(welches: "portraet" | "hintergrund" | "mimik", neu: boolean) {
    const stelle = welches === "mimik" ? { mimik: lage } : welches;
    await tu("figurbild", async () => {
      const da = neu ? await waehleKifigurbild(p.id, stelle) : await entferneKifigurbild(p.id, stelle);
      if (da) onneu(da);
    });
    void fokus(`[data-bild="${welches}"]`);
  }

  // ---------- Figur aus Datei (0.5.6) ----------
  let datei = $state.raw<Kifigurvorschau | null>(null);
  const zahl = $derived(datei ? Object.values(datei.sprueche).reduce((a, n) => a + n, 0) : 0);
  /** Zu welchen Lagen das Grundbild einspringt. Die besonderen haben meist keines. */
  const ohneBild = $derived(datei ? LAGENLISTE.filter((l) => !LAGEN[l].besonders && !datei!.mimiken.includes(l)).map((l) => LAGEN[l].name) : []);
  async function waehleDatei() {
    await tu("figurdatei", async () => {
      datei = (await waehleKifigurdatei()) ?? datei;
    });
    void fokus(datei ? "#kifigurdatei" : "[data-figurdatei]");
  }
  async function liesEin(nurSprueche: boolean) {
    const v = datei;
    if (!v) return;
    await tu("figurdatei", async () => {
      const { anzeige: neu, dazu } = await liesKifigurEin(p.id, v, nurSprueche);
      if (!nurSprueche) e = structuredClone(gespeichert);
      datei = null;
      nr = 0;
      onneu(neu);
      z.melde(dazu === null ? `${v.name} ist eingelesen.` : dazu === 0 ? "Alle Sprüche waren schon da." : dazu === 1 ? "Ein neuer Spruch ist dazugekommen." : `${dazu} neue Sprüche sind dazugekommen.`);
    });
    void fokus(datei ? "#kifigurdatei" : "[data-figurdatei]");
  }

  const pfad = (welches: "portraet" | "hintergrund") => (welches === "portraet" ? anzeige.portraet_pfad : anzeige.hintergrund_pfad);
  const zeigbar = (welches: "portraet" | "hintergrund") => {
    const da = pfad(welches);
    return da && !bildfehlt.includes(da) ? da : null;
  };
  /** Auch, wenn die Datei fehlt: Entfernen soll dann noch gehen. */
  const hatBild = (welches: "portraet" | "hintergrund") => !!(p.figur[welches] || pfad(welches));
  const portraet = $derived(mimik(anzeige, lage, bildfehlt));
  const hintergrund = $derived(zeigbar("hintergrund"));
  function verwirf() {
    verwerfen = false;
    e = structuredClone(gespeichert);
    void fokus("#kifigur");
  }
</script>

<section aria-labelledby="kifigur" bind:this={teil}>
  <h2 id="kifigur" tabindex="-1">Figur</h2>
  <p class="leise">Die Figur ändert nur, wie die App mit dir spricht. In einen Auftrag geht nichts davon, und keine Prüfung hängt daran. Schreibt Claude die Reaktionen, bekommt Claude nach dem fertigen Bericht Name, Beschreibung und Beispiele der Figur.</p>

  <div class="vorschau" data-testid="figurvorschau" style:--profilfarbe={e.farbe}>
    {#if hintergrund}<img class="hintergrund" src={dateiUrl(hintergrund, 960)} alt="" onerror={() => (bildfehlt = [...bildfehlt, hintergrund])} />{/if}
    <div class="reihe">
      {#if portraet}<img class="portraet" src={dateiUrl(portraet, 480)} alt="" onerror={() => (bildfehlt = [...bildfehlt, portraet])} />{:else}<Emblem name={e.emblem} farbe={e.farbe} />{/if}
      <div class="wer">
        <strong>{figurname(probe)}</strong>
        {#if sagt}<p>{sagt}</p>{:else}<p class="leise">Dazu sagt sie nichts.</p>{/if}
      </div>
    </div>
  </div>
  <div class="reihe" role="group" aria-label="Probeansicht">
    <Knopf art="still" onclick={() => blaettere(-1)} aria-label="Vorige Lage">‹</Knopf>
    <Auswahl beschriftung="Lage" bind:wert={() => lage, zeige} moeglichkeiten={LAGENLISTE.map((l) => ({ wert: l, anzeige: LAGEN[l].name }))} nebenbei />
    <Knopf art="still" onclick={() => blaettere(1)} aria-label="Nächste Lage">›</Knopf>
    <Knopf onclick={() => (nr += 1)}>Nächster Spruch</Knopf>
    <Knopf disabled={laeuft} data-bild="mimik" onclick={() => bild("mimik", true)}>Bild zu dieser Lage wählen …</Knopf>
    {#if p.figur.mimiken?.[lage]}<Knopf art="still" disabled={laeuft} onclick={() => bild("mimik", false)}>Bild zu dieser Lage entfernen</Knopf>{/if}
  </div>
  <p class="leise">Blättern kostet nichts und startet keinen Auftrag. Ohne eigenes Bild zeigt eine Lage das Grundbild.</p>

  <div><Knopf data-figurdatei disabled={laeuft} onclick={waehleDatei}>Figur aus Datei …</Knopf></div>
  {@render meldung("figurdatei")}
  {#if datei}
    <div class="datei" role="group" aria-labelledby="kifigurdatei">
      <h3 id="kifigurdatei" tabindex="-1">{datei.name} einlesen?</h3>
      {#if datei.profil !== p.id}<Hinweis art="warnung" ruhig>Diese Figur ist für ein anderes Profil gedacht ({datei.profil}). Hier gelesen, spricht sie für „{p.name}“.</Hinweis>{/if}
      <ul>
        <li>{zahl} Sprüche zu {Object.keys(datei.sprueche).length} Lagen</li>
        <li>{datei.grundbild ? "Ein Grundbild" : "Kein Grundbild"}, {datei.mimiken.length} Bilder zu Lagen{datei.hintergrund ? ", ein Hintergrund" : ""}</li>
        {#if ohneBild.length}<li>Ohne eigenes Bild: {ohneBild.join(", ")}</li>{/if}
      </ul>
      <p>„Ganze Figur ersetzen“ nimmt die jetzige Figur dieses Profils samt Bildern weg{geaendert ? ", auch was hier noch nicht gespeichert ist" : ""}. „Nur neue Sprüche dazunehmen“ lässt Bilder, Namen und deine Änderungen stehen.</p>
      <div class="reihe">
        <Knopf art="haupt" disabled={laeuft} onclick={() => liesEin(false)}>Ganze Figur ersetzen</Knopf>
        <Knopf disabled={laeuft} onclick={() => liesEin(true)}>Nur neue Sprüche dazunehmen</Knopf>
        <Knopf art="still" disabled={laeuft} onclick={() => ((datei = null), void fokus("[data-figurdatei]"))}>Abbrechen</Knopf>
      </div>
    </div>
  {/if}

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
      {#if portraet}<p class="leise">Das Emblem steht nur da, wenn es kein Bild gibt.</p>{/if}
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
      <summary>Sprüche je Lage</summary>
      <div class="innen">
        <p class="leise">Ein Spruch je Zeile, höchstens {HOECHSTENS}. Keiner kommt wieder, bevor alle anderen dran waren. Bleibt ein Feld leer, gelten die Sprüche der allgemeineren Lage, sonst ein Satz im gewählten Tonfall. Einsetzen lassen sich {"{anzahl}"}, {"{artikel}"} und {"{kosten}"}. Ist ein Wert nicht bekannt, nimmt die App einen anderen Spruch.</p>
        {#each MIT_SPRUECHEN as l (l)}
          <label class="feld">
            <span>{LAGEN[l].name}</span>
            <textarea rows="3" bind:value={e.sprueche[l]} onfocus={() => zeige(l)} readonly={laeuft}></textarea>
          </label>
        {/each}
      </div>
    </details>
    <details>
      <summary>Persönlichkeit und Sprachstil</summary>
      <div class="innen">
        <p class="leise">Danach richtet sich Claude, wenn die Reaktionen von Claude kommen. Dafür braucht die Figur auch wenigstens einen eigenen Spruch. An deinen Aufträgen ändert das nichts.</p>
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
    width: clamp(7rem, 28%, 12.5rem);
    aspect-ratio: 1;
    object-fit: contain;
  }
  .datei {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-2);
    padding: var(--abstand-3);
    border: var(--rahmen) solid var(--akzent);
    border-radius: var(--ecke-1);
  }
  .datei h3,
  .datei ul {
    margin: 0;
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
