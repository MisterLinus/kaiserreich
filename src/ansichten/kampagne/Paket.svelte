<script lang="ts">
  // Eine ganze Kampagne aus einer Datei (0.6.14): erst zeigen, was darin ist,
  // dann einmal bestätigen. Eine vorhandene Kampagne wird nie überschrieben.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import { fehlertext, uebernimmKampagnenpaket, type Paketschau } from "../../lib/kern";
  import { kampagnenseite } from "../../lib/seiten";
  import { holeZustand } from "../../lib/zustand.svelte";
  import Fenster from "../bogen/Fenster.svelte";

  let { pfad, schau: s, onschliessen }: { pfad: string; schau: Paketschau; onschliessen: () => void } = $props();
  const z = holeZustand();
  let laeuft = $state(false);
  let fehler = $state<string | null>(null);
  async function uebernimm() {
    laeuft = true;
    fehler = null;
    try {
      const id = await uebernimmKampagnenpaket(pfad);
      await kampagnen.lade();
      z.melde(`„${s.name || "Ohne Namen"}“ ist da. Davor hat die App eine Sicherung angelegt.`);
      onschliessen();
      z.flaeche.zeige(kampagnenseite(id));
    } catch (e) {
      fehler = fehlertext(e);
      laeuft = false;
    }
  }
</script>

<Fenster titel={`Paket: ${s.name || "Ohne Namen"}`} {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <p>Daraus entsteht eine neue Kampagne in Vorbereitung. Die Plätze sind leer, und niemand ist eingeladen.</p>
  {#if s.schon_da}<Hinweis art="warnung">Hier gibt es schon „{s.schon_da}“ aus derselben Quelle. Sie bleibt, wie sie ist. Liest du das Paket ein, stehen beide nebeneinander.</Hinweis>{/if}
  <dl>{#each s.inhalt as [name, zahl] (name)}<dt>{name}</dt><dd>{zahl}</dd>{/each}</dl>
  {#if s.ohne_datei}<Hinweis art="warnung">{s.ohne_datei === 1 ? "Eine Datei fehlt" : `${s.ohne_datei} Dateien fehlen`} im Paket oder passen nicht. Alles andere kommt mit.</Hinweis>{/if}
  {#if s.ohne_regel}<Hinweis art="warnung">{s.ohne_regel === 1 ? "Ein Volk oder eine Freigabe" : `${s.ohne_regel} Völker oder Freigaben`} aus dem Paket gibt es in deinen Regeln nicht.</Hinweis>{/if}
  {#if s.ohne_artikel.length}
    <Hinweis art="warnung">{s.ohne_artikel.length === 1 ? "Einen Wikiartikel" : `${s.ohne_artikel.length} Wikiartikel`}{s.ohne_artikel.length === 1 ? ", den" : ", die"} die Kampagne nennt, gibt es hier nicht. Ein Klick darauf führt so lange ins Leere:
      <ul>{#each s.ohne_artikel as a, i (i)}<li>{a}</li>{/each}</ul>
    </Hinweis>
  {/if}
  {#snippet fuss()}
    <Knopf art="haupt" disabled={laeuft} onclick={uebernimm}>{laeuft ? "Sichert und liest ein …" : s.schon_da ? "Trotzdem als zweite Kampagne einlesen" : "Einlesen"}</Knopf>
    <Knopf art="still" disabled={laeuft} onclick={onschliessen}>Abbrechen</Knopf>
  {/snippet}
</Fenster>

<style>
  p {
    margin: 0;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(0, 1fr) max-content;
    gap: var(--abstand-1) var(--abstand-4);
    margin: 0;
  }
  dd {
    margin: 0;
    font-weight: 600;
    text-align: right;
  }
  ul {
    margin: var(--abstand-1) 0 0;
    overflow-wrap: anywhere;
  }
</style>
