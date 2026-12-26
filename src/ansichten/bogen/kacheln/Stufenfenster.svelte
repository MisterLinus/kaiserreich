<script lang="ts">
  // Ein Effekt, eine Form oder eine Stufe eines Pfads (0.6.7): was sie heißt,
  // welche Werte sie ändert und was man damit kann.
  import { untrack } from "svelte";
  import Hinweis from "../../../design/Hinweis.svelte";
  import Knopf from "../../../design/Knopf.svelte";
  import Schalter from "../../../design/Schalter.svelte";
  import Textfeld from "../../../design/Textfeld.svelte";
  import { wertDer, wirkungAus, zeileAus } from "../../../lib/besonderheit";
  import { neueZeile } from "../../../lib/bogen";
  import type { Bogenblatt } from "../../../lib/bogenblatt.svelte";
  import type { Bogenstufe } from "../../../lib/kern";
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
  const bereit = $derived(!!titel.trim() && zeilen.every((z) => wertDer(z) !== null));
  async function sichere() {
    const neu: Bogenstufe = { ...alt, id: alt?.id ?? neueZeile(), titel: titel.trim(), text: text.trim(), anforderung: anforderung.trim(), geschafft: alt?.geschafft ?? art === "effekte", wirkung: wirkungAus($state.snapshot(zeilen)), faehigkeiten: $state.snapshot(faehigkeiten) as typeof faehigkeiten, ...(verbergbar || alt?.verdeckt ? { verdeckt } : {}) };
    if (await onsichere(neu)) onschliessen();
  }
</script>

<Fenster breit titel={alt ? `${wort} ändern` : `${wort} eintragen`} {onschliessen}>
  <div data-zuerst><Textfeld beschriftung="Name (nötig)" bind:wert={titel} maxlength={120} /></div>
  {#if art === "pfad"}<Textfeld beschriftung="Was man dafür tun muss" bind:wert={anforderung} maxlength={300} />{:else if art === "effekte"}<Textfeld beschriftung="Woher er kommt" bind:wert={anforderung} maxlength={200} />{/if}
  <label class="text"><span>Beschreibung</span><textarea rows="3" bind:value={text}></textarea></label>
  <Wirkungswahl {blatt} bind:zeilen frage={art === "effekte" ? "Ändert er einen Wert?" : art === "form" ? "Welche Werte ändern sich, solange die Form gilt?" : "Ändert die Stufe einen Wert, sobald sie geschafft ist?"} />
  <Faehigkeiten {blatt} bind:alle={faehigkeiten} />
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
</style>
