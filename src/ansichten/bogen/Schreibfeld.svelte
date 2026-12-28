<script lang="ts">
  // Ein freier Text am Bogen (0.6.2). Gespeichert wird beim Verlassen und
  // nach einer kurzen Pause. Kommt inzwischen etwas von außen, bleibt stehen,
  // was gerade getippt wird.
  import { getContext, onDestroy, tick, untrack } from "svelte";
  import { Schreibstand } from "../../lib/schreibstand.svelte";
  import Speicherhinweis from "./Speicherhinweis.svelte";
  let { beschriftung, platzhalter = "", text, einzeilig = false, gleich = false, onfertig }: { beschriftung: string; platzhalter?: string; text: string; einzeilig?: boolean; /** Gleich hineinschreiben, der alte Text ist markiert (0.6.5). */ gleich?: boolean; onfertig: (t: string) => Promise<unknown> } = $props();
  const stand = new Schreibstand(untrack(() => text), () => beschriftung, () => onfertig, getContext<string>("seite") ?? "");
  stand.wache(getContext<number>("tab") ?? 0);
  $effect(() => {
    const neu = text;
    untrack(() => stand.nimm(neu));
  });
  const sichere = () => void stand.sichere();
  const tippt = () => stand.tippt();
  onDestroy(() => stand.ende());
  // Erst wenn der Name im Feld steht, sonst wäre nichts zu markieren.
  const beginne = (e: HTMLInputElement) => void (gleich && tick().then(() => (e.focus(), e.select())));
</script>

<svelte:window onbeforeunload={sichere} />
<label>
  <span>{beschriftung}</span>
  {#if einzeilig}
    <input use:beginne type="text" placeholder={platzhalter} bind:value={stand.wert} oninput={tippt} onblur={sichere} />
  {:else}
    <textarea rows="5" placeholder={platzhalter} bind:value={stand.wert} oninput={tippt} onblur={sichere}></textarea>
  {/if}
</label>
<Speicherhinweis {stand} feld={beschriftung} {text} />

<style>
  label {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin-bottom: var(--abstand-3);
  }
  span {
    font-weight: 600;
  }
  input,
  textarea {
    box-sizing: border-box;
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-0);
    color: var(--text);
    font: inherit;
  }
  textarea {
    resize: vertical;
    field-sizing: content;
    max-height: 30rem;
  }
</style>
