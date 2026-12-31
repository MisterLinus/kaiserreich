<script lang="ts">
  // Ein Effekt, eine Form oder eine Stufe eines Pfads (0.6.7): was sie heißt,
  // welche Werte sie ändert und was man damit kann.
  import { untrack } from "svelte";
  import Hinweis from "../../../design/Hinweis.svelte";
  import Knopf from "../../../design/Knopf.svelte";
  import Schalter from "../../../design/Schalter.svelte";
  import Textfeld from "../../../design/Textfeld.svelte";
  import { istUebernommen, wertDer, wirkungAus, zeileAus } from "../../../lib/besonderheit";
  import { neueZeile } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenstufe } from "../../../lib/kern";
  import Auswahl from "../../../design/Auswahl.svelte";
  import { regelbuch as buch } from "../../../lib/regelbuch.svelte";
  import { BEGRENZT, zahl } from "../../../lib/regelwerk";
  import Fenster from "../Fenster.svelte";
  import Wirkungswahl from "../Wirkungswahl.svelte";
  import Faehigkeiten from "./Faehigkeiten.svelte";

  type Props = { blatt: Bogenblatt; art: string; stufe: Bogenstufe | null; verbergbar: boolean; onsichere: (s: Bogenstufe) => Promise<boolean>; onweg: () => void; onschliessen: () => void };
  let { blatt, art, stufe, verbergbar, onsichere, onweg, onschliessen }: Props = $props();
  const wort = $derived({ effekte: "Effekt", form: "Form", pfad: "Stufe" }[art] ?? "Stufe");
  const alt = untrack(() => stufe);
  let titel = $state(alt?.titel ?? "");
  let anforderung = $state(alt?.anforderung ?? "");
  let text = $state(alt?.text ?? "");
  let verdeckt = $state(!!alt?.verdeckt);
  let zeilen = $state((alt?.wirkung ?? []).map(zeileAus));
  let faehigkeiten = $state(untrack(() => $state.snapshot(alt?.faehigkeiten ?? []) as NonNullable<Bogenstufe["faehigkeiten"]>));
  // Was nur eine Form kann (0.6.22).
  let deckel = $state(alt?.deckel_plus ? String(alt.deckel_plus) : "");
  let manakosten = $state(alt?.kosten_mal ? zahl(alt.kosten_mal) : "");
  let voll = $state([...(alt?.nach_schlaf_voll ?? [])]);
  let leben = $state(alt?.leben_dazu ? String(alt.leben_dazu) : "");
  let je = $state(alt?.begrenzungen?.[0]?.je ?? "");
  let anzahl = $state(String(alt?.begrenzungen?.[0]?.anzahl ?? 1));
  const KOSTEN = [{ wert: "", anzeige: "wie immer" }, { wert: "0,5", anzeige: "halb" }, { wert: "0,75", anzeige: "drei Viertel" }, { wert: "1,5", anzeige: "anderthalb" }, { wert: "2", anzeige: "doppelt" }];
  const BRUCH: Record<string, string> = { "0,5": "1/2", "0,75": "3/4", "1,5": "3/2", "2": "2" };
  const vorraete = $derived(buch.eintraege.filter((e) => e.liste === "vorrat" && e.id !== "leben"));
  const ganz = (t: string) => !t.trim() || /^\d{1,3}$/.test(t.trim());
  const nurForm = () => art !== "form" ? {} : { deckel_plus: Number(deckel.trim() || 0), kosten_mal: manakosten ? (BRUCH[manakosten] ?? alt?.kosten_mal ?? null) : null, nach_schlaf_voll: $state.snapshot(voll), leben_dazu: Number(leben.trim() || 0), begrenzungen: je ? [{ je, anzahl: Math.max(1, Math.round(Number(anzahl)) || 1) }] : [] };
  const bereit = $derived(ganz(deckel) && ganz(leben) && !!titel.trim() && zeilen.every((z) => wertDer(z) !== null));
  async function sichere() {
    const neu: Bogenstufe = { ...alt, id: alt?.id ?? neueZeile(), titel: titel.trim(), text: text.trim(), anforderung: anforderung.trim(), geschafft: alt?.geschafft ?? art === "effekte", wirkung: wirkungAus($state.snapshot(zeilen)).map((a) => (art === "form" && !alt?.wirkung?.some((x) => x.id === a.id) ? { ...a, zeitweilig: true } : a)), ...nurForm(), faehigkeiten: $state.snapshot(faehigkeiten) as typeof faehigkeiten, ...(verbergbar || alt?.verdeckt ? { verdeckt } : {}) };
    if (await onsichere(neu)) onschliessen();
  }
</script>

<Fenster breit titel={alt ? `${wort} ändern` : `${wort} eintragen`} {onschliessen}>
  <div data-zuerst><Textfeld beschriftung="Name (nötig)" bind:wert={titel} maxlength={120} /></div>
  {#if art === "pfad"}<Textfeld beschriftung="Was man dafür tun muss" bind:wert={anforderung} maxlength={300} />{:else if art === "effekte"}<Textfeld beschriftung="Woher er kommt" bind:wert={anforderung} maxlength={200} />{/if}
  <label class="text"><span>Beschreibung</span><textarea rows="3" bind:value={text}></textarea></label>
  <Wirkungswahl {blatt} bind:zeilen haken={art !== "form"} immer={art === "form"} frage={art === "effekte" ? "Ändert er einen Wert?" : art === "form" ? "Welche Werte ändern sich, solange die Form gilt?" : "Ändert die Stufe einen Wert, sobald sie geschafft ist?"} />
  {#if art === "form"}
    <fieldset>
      <legend>Solange die Form gilt</legend>
      <Textfeld beschriftung="Obergrenze der Kampfwerte höher um" bind:wert={deckel} inputmode="numeric" placeholder="0" />
      <Auswahl nebenbei beschriftung="Kosten in Mana" bind:wert={manakosten} moeglichkeiten={KOSTEN.some((k) => k.wert === manakosten) ? KOSTEN : [...KOSTEN, { wert: manakosten, anzeige: `mal ${manakosten}` }]} />
      <Textfeld beschriftung="Leben dazu beim Verwandeln" bind:wert={leben} inputmode="numeric" placeholder="0" />
      <Auswahl nebenbei beschriftung="Verwandeln geht" bind:wert={je} moeglichkeiten={[{ wert: "", anzeige: "beliebig oft" }, ...BEGRENZT.filter((x) => x.wert !== "beliebig")]} />
      {#if je}<Textfeld beschriftung="Wie oft" type="number" min="1" max="99" bind:wert={anzahl} />{/if}
      <div class="voll"><span>Nach dem Schlaf voll</span>{#each vorraete as v (v.id)}<label><input type="checkbox" value={v.id} bind:group={voll} /> {v.name}</label>{/each}</div>
      {#if !ganz(deckel) || !ganz(leben)}<p class="leise">Obergrenze und Leben brauchen eine ganze Zahl.</p>{/if}
      {#if leben.trim() && leben.trim() !== "0"}<p class="leise">Beim Zurückverwandeln geht das Leben wieder weg. Eines bleibt immer übrig.</p>{/if}
      {#if zeilen.some((x) => istUebernommen(blatt.bogen, x.ziel))}<p class="leise">Eine Form kommt immer obendrauf, auch auf Zahlen aus einem alten Bogen.</p>{/if}
    </fieldset>
  {/if}
  <Faehigkeiten {blatt} bind:alle={faehigkeiten} waffenlos />
  {#if verbergbar}
    <Schalter beschriftung="Noch geheim" bind:an={verdeckt} />
    {#if verdeckt}<p class="leise">Der Spieler erfährt nicht, dass es das gibt. Was es ändert, rechnet er auch nicht mit.</p>{/if}
  {/if}
  {#if blatt.fehler}<Hinweis art="fehler">{blatt.fehler}</Hinweis>{/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={!bereit} onclick={sichere}>{alt ? "Speichern" : "Eintragen"}</Knopf>
    <Knopf art="still" onclick={onschliessen}>Abbrechen</Knopf>
    {#if alt}<Knopf art="still" onclick={onweg}>Wegnehmen</Knopf>{/if}
  {/snippet}
</Fenster>

<style>
  .text {
    display: grid;
    gap: var(--abstand-1);
  }
  .text span {
    font-size: var(--text-klein);
  }
  textarea {
    width: 100%;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }
  p {
    margin: 0;
  }
  fieldset {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
    align-items: end;
    gap: var(--abstand-2);
    margin: 0;
    padding: var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
  }
  fieldset p,
  .voll {
    grid-column: 1 / -1;
  }
  .voll {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--abstand-1) var(--abstand-3);
  }
  .voll label {
    display: inline-flex;
    align-items: center;
    gap: var(--abstand-1);
    min-height: var(--ziel);
  }
</style>
