<script lang="ts">
  // Zeigt eine PDF-Datei eines Charakters in der App (0.6.26).
  import { untrack } from "svelte";
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { dateiUrl, fehlertext, pdfPfad } from "../../lib/kern";
  import Fenster from "./Fenster.svelte";

  let { bogen, datei, name, kampagne = null, onschliessen }: { bogen: string; datei: string; name: string; kampagne?: string | null; onschliessen: () => void } = $props();
  let pfad = $state<string | null>(null);
  let fehler = $state<string | null>(null);
  untrack(() =>
    pdfPfad(bogen, datei, kampagne).then(
      (p) => (pfad = p),
      (e) => (fehler = fehlertext(e)),
    ),
  );
</script>

<Fenster titel={name} ganz {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>
  {:else if pfad}<iframe title={`PDF ${name}`} src={dateiUrl(pfad)}></iframe>
  {:else}<p class="leise">Lädt …</p>{/if}
  {#snippet fuss()}<Knopf onclick={onschliessen}>Schließen</Knopf>{/snippet}
</Fenster>

<style>
  iframe {
    flex: 1;
    min-height: 60vh;
    border: 0;
  }
</style>
