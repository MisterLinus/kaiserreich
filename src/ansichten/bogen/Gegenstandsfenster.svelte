<script lang="ts">
  // Ein Gegenstand im Inventar (0.6.3). Jede Waffe hat ihren eigenen Schaden
  // und, wenn die Regeln sie nicht kennen, ihre eigene Attacke.
  import { untrack } from "svelte";
  import Auswahl from "../../design/Auswahl.svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Schalter from "../../design/Schalter.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { regelziele, wertDer, wirkungAus, zeileAus, zielVon } from "../../lib/besonderheit";
  import { neueZeile } from "../../lib/bogen";
  import type { Bogenblatt } from "../../lib/bogenblatt.svelte";
  import type { Bogen, Bogengegenstand } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart as nameDerArt, AKTIONSARTEN, liesZahl, zahl } from "../../lib/regelwerk";
  import Fenster from "./Fenster.svelte";
  import Faehigkeiten from "./kacheln/Faehigkeiten.svelte";
  import Regelkurz from "./Regelkurz.svelte";
  import Wirkungswahl from "./Wirkungswahl.svelte";

  type Props = { blatt: Bogenblatt; ding?: Bogengegenstand | null; bild?: string | null; /** Womit ein neuer beginnt (0.6.7). */ neueArt?: string; ordner: string[]; /** Der Gegenstand gehört noch niemandem (0.6.23). */ beute?: boolean; onschliessen: () => void };
  let { blatt, ding = null, bild = null, neueArt = "", ordner, beute = false, onschliessen }: Props = $props();
  const id = untrack(() => ding?.id) ?? neueZeile();
  const ziel = `waffe:${id}`;
  const alt = untrack(() => ding);
  const eigene = untrack(() => blatt.bogen?.abweichungen?.find((a) => a.ziel === ziel && a.art === "setzt"));

  let art = $state(alt?.art ?? untrack(() => neueArt));
  let vorlage = $state(alt?.vorlage ?? "");
  let name = $state(alt?.name ?? "");
  let anzahl = $state(zahl(alt?.anzahl ?? 1));
  let text = $state(alt?.text ?? "");
  let wohin = $state(alt?.ordner ?? "");
  let angelegt = $state(!!alt?.angelegt);
  let schaden = $state(alt?.felder?.Schaden ?? "");
  let attacke = $state(eigene ? zahl(eigene.wert) : "");
  let aktionsart = $state(alt?.aktionsarten?.[0] ?? "");
  const TRAGBAR = ["waffe", "ruestung", "schild"];
  const vorlagen = $derived(TRAGBAR.includes(art) ? buch.eintraege.filter((e) => e.liste === art) : []);
  const regel = $derived(vorlage ? buch.finde(vorlage) : undefined);
  const aktionsart_ab_werk = $derived((regel?.aktionsarten?.length ? regel.aktionsarten : ["haupt"]).map(nameDerArt).join(", "));
  /** Was er ändert, solange er angelegt ist (0.6.22). */
  let zeilen = $state((alt?.wirkung ?? []).map(zeileAus));
  /** Werte aus einem alten Bogen, die seine Regeln ändern. Bei einem neuen kommt alles dazu, bis jemand den Haken setzt. */
  const ziele = $derived(regelziele(blatt.bogen, regel));
  let drin = $state<Record<string, boolean>>({});
  const steckt = (ziel: string) => drin[ziel] ?? (!!alt && alt.vorlage === vorlage && !alt.regeln_obendrauf?.includes(ziel));
  /** Tierformen und was er sonst kann, solange er angelegt ist (0.6.22). */
  let faehigkeiten = $state(untrack(() => $state.snapshot(alt?.faehigkeiten ?? []) as NonNullable<Bogengegenstand["faehigkeiten"]>));
  const menge = $derived(liesZahl(anzahl));
  const at = $derived(liesZahl(attacke));
  const gut = $derived((name.trim() || vorlage) && menge !== null && (!attacke.trim() || at !== null) && zeilen.every((x) => wertDer(x) !== null));

  function wende(b: Bogen): Bogen {
    const felder = { ...alt?.felder };
    if (schaden.trim() && art === "waffe") felder.Schaden = schaden.trim();
    else delete felder.Schaden;
    // Das Bild wählt man im offenen Fenster, es steht dann schon am Bogen.
    const jetzt = b.gegenstaende?.find((g) => g.id === id)?.bild ?? alt?.bild;
    const neu: Bogengegenstand = { ...alt, bild: jetzt, id, art: art || "gegenstand", vorlage, name: name.trim() || (regel?.name ?? ""), anzahl: menge ?? 1, text: text.trim(), ordner: wohin.trim(), angelegt, felder, aktionsarten: aktionsart ? [aktionsart] : [], wirkung: wirkungAus($state.snapshot(zeilen) as typeof zeilen), regeln_obendrauf: ziele.filter((x) => !steckt(x)), faehigkeiten: $state.snapshot(faehigkeiten) as typeof faehigkeiten };
    // Von Rüstung und Schild trägt man eins, Waffen dürfen es mehrere sein.
    const alle = (b.gegenstaende ?? []).map((g) => (angelegt && g.id !== id && g.art === neu.art && (g.art === "ruestung" || g.art === "schild") ? { ...g, angelegt: false } : g));
    const rest = (b.abweichungen ?? []).filter((a) => a !== eigene && !(a.ziel === ziel && a.art === "setzt"));
    const abweichungen = art === "waffe" && at !== null ? [...rest, { ...eigene, id: eigene?.id ?? neueZeile(), ziel, art: "setzt", wert: at, grund: "Für diese Waffe festgelegt", von: "spielleitung" }] : rest;
    return { ...b, gegenstaende: alle.some((g) => g.id === id) ? alle.map((g) => (g.id === id ? neu : g)) : [...alle, neu], abweichungen };
  }
  const sichere = async () => (await blatt.aendere(wende, `„${name.trim() || regel?.name}“ ${alt ? "geändert" : "eingetragen"}`)) && onschliessen();
  const nimm = async () =>
    (await blatt.aendere((b) => ({ ...b, gegenstaende: (b.gegenstaende ?? []).filter((g) => g.id !== id), abweichungen: (b.abweichungen ?? []).filter((a) => a.ziel !== ziel), verbraucht: (b.verbraucht ?? []).filter((v) => !v.id.startsWith(`${id}@`)) }), `„${alt?.name}“ weggenommen`)) && onschliessen();
</script>

<Fenster titel={alt ? "Gegenstand ändern" : "Gegenstand eintragen"} {onschliessen}>
  <div class="felder" data-zuerst>
    <div class="ganz"><Textfeld beschriftung={vorlage ? "Name (leer: wie in den Regeln)" : "Name"} bind:wert={name} maxlength={120} placeholder={regel?.name ?? ""} /></div>
    <Auswahl nebenbei beschriftung="Was ist es" bind:wert={() => (TRAGBAR.includes(art) || art === "trank" ? art : ""), (w) => ([art, vorlage] = [w, ""])} moeglichkeiten={[{ wert: "", anzeige: "Gegenstand" }, { wert: "waffe", anzeige: "Waffe" }, { wert: "ruestung", anzeige: "Rüstung" }, { wert: "schild", anzeige: "Schild" }, { wert: "trank", anzeige: "Verbrauchsgut" }]} />
    {#if vorlagen.length}<Auswahl nebenbei beschriftung="Aus den Regeln" bind:wert={vorlage} moeglichkeiten={[{ wert: "", anzeige: "Eigene, ohne Regeln" }, ...vorlagen.map((e) => ({ wert: e.id, anzeige: e.name }))]} />{/if}
    <Textfeld beschriftung="Menge" bind:wert={anzahl} inputmode="numeric" />
    {#if !beute}<Textfeld beschriftung="Ordner" bind:wert={wohin} list="ordner-{id}" maxlength={60} placeholder="ohne" />{/if}
    <datalist id="ordner-{id}">{#each ordner as o (o)}<option value={o}></option>{/each}</datalist>
    {#if art === "waffe"}
      <Textfeld beschriftung="Schaden" bind:wert={schaden} placeholder={regel?.felder?.Schaden ?? "etwa 1W6"} maxlength={80} />
      <Textfeld beschriftung={vorlage ? "Attacke (leer: gerechnet)" : "Attacke"} bind:wert={attacke} inputmode="numeric" />
      <Auswahl nebenbei beschriftung="Aktionsart" bind:wert={aktionsart} moeglichkeiten={[{ wert: "", anzeige: `wie üblich (${aktionsart_ab_werk})` }, ...AKTIONSARTEN]} />
    {:else}
      <Auswahl nebenbei beschriftung="Im Kampf einsetzbar" bind:wert={aktionsart} moeglichkeiten={[{ wert: "", anzeige: "Nein" }, ...AKTIONSARTEN]} />
    {/if}
    <label class="ganz text"><span>Beschreibung</span><textarea rows="3" bind:value={text}></textarea></label>
    {#if !beute}<div class="ganz"><Schalter beschriftung={art === "waffe" ? "In der Hand" : "Angelegt"} bind:an={angelegt} /></div>{/if}
  </div>
  {#if ziele.length}
    <fieldset>
      <legend>„{regel?.name}“ ändert Zahlen aus dem alten Bogen</legend>
      {#each ziele as x (x)}<label><input type="checkbox" bind:checked={() => steckt(x), (an) => (drin[x] = an)} /> {zielVon(x, blatt.rechnung, buch.finde)}: steckt schon in der alten Zahl</label>{/each}
      <p class="leise">Mit Haken bleibt die alte Zahl, wie sie ist. Ohne Haken rechnet die App dazu, was die Regeln zu diesem Gegenstand sagen.</p>
    </fieldset>
  {/if}
  <details open={zeilen.length > 0}>
    <summary>Ändert Werte, solange {art === "waffe" ? "die Waffe in der Hand" : "der Gegenstand angelegt"} ist{zeilen.length ? ` (${zeilen.length})` : ""}</summary>
    <div class="wirkung"><Wirkungswahl {blatt} bind:zeilen haken frage="Welchen Wert soll der Gegenstand ändern?" /></div>
  </details>
  <details open={faehigkeiten.length > 0}>
    <summary>Angriffe und Fähigkeiten, solange {art === "waffe" ? "die Waffe in der Hand" : "der Gegenstand angelegt"} ist{faehigkeiten.length ? ` (${faehigkeiten.length})` : ""}</summary>
    <Faehigkeiten {blatt} bind:alle={faehigkeiten} waffenlos />
  </details>
  {#if regel}<details><summary>{regel.name} in den Regeln</summary><Regelkurz eintrag={regel} /></details>{/if}
  {#if alt}
    <div class="bild">
      {#if bild}<img src={bild} alt={alt.name || "Gegenstand"} />{/if}
      <Knopf art="still" onclick={() => blatt.waehleBild(id)}>{bild || alt.bild ? "Anderes Bild" : "Bild wählen"}</Knopf>
    </div>
  {/if}
  {#if beute && !alt}<p class="leise">Ein Bild wählst du danach: Klick dazu den Gegenstand in der Liste an.</p>{/if}
  {#if menge === null}<Hinweis art="warnung">„{anzahl}“ ist keine Zahl.</Hinweis>{/if}
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={!gut} onclick={sichere}>{alt ? "Speichern" : "Eintragen"}</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if alt}<Knopf art="still" onclick={nimm}>Wegnehmen</Knopf>{/if}
  {/snippet}
</Fenster>

<style>
  .felder {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 9.5rem), 1fr));
    gap: var(--abstand-3);
    align-items: end;
  }
  .ganz {
    grid-column: 1 / -1;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  textarea {
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    font-size: var(--text-normal);
    resize: vertical;
  }
  fieldset {
    display: grid;
    margin: 0;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  fieldset label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
  fieldset p {
    margin: 0;
  }
  .wirkung {
    display: grid;
    gap: var(--abstand-2);
  }
  summary {
    min-height: var(--ziel);
    cursor: pointer;
  }
  .bild {
    display: flex;
    align-items: center;
    gap: var(--abstand-3);
  }
  img {
    max-width: 7rem;
    max-height: 7rem;
    object-fit: contain;
  }
</style>
