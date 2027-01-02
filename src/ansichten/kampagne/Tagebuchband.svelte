<script lang="ts">
  // Titel und Einband eines Tagebuchbands (0.6.28), für einen neuen wie für
  // einen vollen. An den Einträgen ändert das nichts.
  import Hinweis from "../../design/Hinweis.svelte";
  import Knopf from "../../design/Knopf.svelte";
  import Textfeld from "../../design/Textfeld.svelte";
  import { fehlertext, loescheTagebuch, speichereTagebuch, type Bucheintrag } from "../../lib/kern";
  import { BAND } from "../../lib/tagebuch";
  import { feldwert } from "../../lib/werkzeug";
  import Fenster from "../bogen/Fenster.svelte";
  import Einband from "./Einband.svelte";

  let { kampagne, werkzeug, bogen, band = null, nummer, leer = false, einbaende, onfertig, onschliessen }: {
    kampagne: string;
    werkzeug: string;
    bogen: string;
    /** Der Band, oder keiner für einen neuen. */
    band?: Bucheintrag | null;
    nummer: string;
    /** Nur ein gespeicherter Band ohne Einträge lässt sich löschen. */
    leer?: boolean;
    einbaende: { id: string; name: string; bild: string | null }[];
    onfertig: () => void;
    onschliessen: () => void;
  } = $props();
  // svelte-ignore state_referenced_locally
  let titel = $state(band?.name ?? "");
  // svelte-ignore state_referenced_locally
  let einband = $state(band ? feldwert(band, "Einband") : "");
  let fehler = $state<string | null>(null);
  let laeuft = $state(false);
  let fragt = $state(false);
  const wahl = $derived([{ id: "", name: "Schlicht", bild: null as string | null }, ...einbaende]);
  const bild = $derived(wahl.find((x) => x.id === einband)?.bild ?? null);
  async function tu(was: () => Promise<unknown>) {
    [laeuft, fehler] = [true, null];
    try {
      await was();
      onfertig();
    } catch (f) {
      fehler = fehlertext(f);
    }
    laeuft = false;
  }
  const sichere = () => tu(() => speichereTagebuch(kampagne, werkzeug, bogen, { id: band?.id ?? "", buch: "", register: BAND, name: titel, felder: [{ id: "Einband", wert: einband }] }, band?.am ? band : null));
</script>

<Fenster breit titel={band ? `${nummer} gestalten` : "Neuer Band"} {onschliessen}>
  {#if fehler}<Hinweis art="fehler">{fehler}</Hinweis>{/if}
  <div class="zwei">
    <div class="vorschau"><Einband {bild} titel={titel.trim()} {nummer} /></div>
    <div class="angaben">
      <Textfeld beschriftung="Titel auf der Vorderseite" placeholder="Darf leer bleiben" bind:wert={titel} maxlength={80} />
      <div class="wahl" role="radiogroup" aria-label="Einband">
        {#each wahl as x (x.id)}
          <button type="button" role="radio" aria-checked={einband === x.id} onclick={() => (einband = x.id)}><Einband bild={x.bild} /><span>{x.name}</span></button>
        {/each}
      </div>
    </div>
  </div>
  {#snippet fuss()}
    {#if fragt}
      <span>Den leeren Band löschen?</span>
      <Knopf art="gefahr" disabled={laeuft} onclick={() => tu(() => loescheTagebuch(kampagne, werkzeug, bogen, band!.id))}>Wirklich löschen</Knopf>
      <Knopf art="still" onclick={() => (fragt = false)}>Nein</Knopf>
    {:else}
      {#if band?.am && leer}<Knopf art="still" onclick={() => (fragt = true)}>Band löschen</Knopf>{/if}
      <Knopf onclick={onschliessen}>Abbrechen</Knopf>
      <Knopf art="haupt" disabled={laeuft} onclick={sichere}>{band ? "Speichern" : "Anlegen"}</Knopf>
    {/if}
  {/snippet}
</Fenster>

<style>
  .zwei {
    display: flex;
    flex-wrap: wrap;
    gap: var(--abstand-4);
  }
  .vorschau {
    width: 13rem;
    margin-inline: auto;
  }
  .angaben {
    display: grid;
    flex: 1 1 20rem;
    align-content: start;
    gap: var(--abstand-4);
  }
  .wahl {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(6rem, 1fr));
    gap: var(--abstand-3);
  }
  .wahl button {
    display: grid;
    gap: var(--abstand-1);
    align-content: start;
    padding: var(--abstand-1);
    border: 2px solid transparent;
    border-radius: var(--ecke-1);
    background: none;
    color: inherit;
    font: inherit;
    font-size: var(--text-klein);
    cursor: pointer;
  }
  .wahl button[aria-checked="true"] {
    border-color: var(--akzent);
  }
</style>
