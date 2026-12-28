<script lang="ts">
  // Unter einem Feld, dessen Text sich nicht speichern ließ (0.6.15).
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { liegengeblieben, type Schreibstand } from "../../lib/schreibstand.svelte";
  let { stand, feld, text, onnimm }: { stand: Schreibstand; feld: string; text: string; onnimm?: () => void } = $props();
  const alt = $derived(liegengeblieben.fuer(stand.ort, feld, text));
  const anfang = (t: string) => (t.length > 80 ? `${t.slice(0, 80)} …` : t);
</script>

{#if stand.fehler}
  <Hinweis art="fehler" ruhig>Nicht gespeichert, dein Text steht noch hier. {stand.fehler} <Knopf art="still" onclick={() => void stand.sichere()}>Noch einmal speichern</Knopf></Hinweis>
{:else if alt && stand.wert === text}
  <Hinweis art="warnung" ruhig>
    Ein Text aus „{feld}“ ließ sich vorhin nicht speichern: „{anfang(alt.text)}“
    <Knopf art="still" onclick={() => { stand.wert = alt.text; liegengeblieben.nimm(alt); onnimm?.(); void stand.sichere(); }}>Hier einsetzen</Knopf>
    <Knopf art="still" onclick={() => liegengeblieben.nimm(alt)}>Verwerfen</Knopf>
  </Hinweis>
{/if}
