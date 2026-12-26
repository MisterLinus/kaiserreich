<script lang="ts">
  // Ein freier Text am Bogen (0.6.2). Gespeichert wird beim Verlassen und
  // nach einer kurzen Pause. Kommt inzwischen etwas von außen, bleibt stehen,
  // was gerade getippt wird.
  import { onDestroy, tick, untrack } from "svelte";
  let { beschriftung, platzhalter = "", text, einzeilig = false, gleich = false, onfertig }: { beschriftung: string; platzhalter?: string; text: string; einzeilig?: boolean; /** Gleich hineinschreiben, der alte Text ist markiert (0.6.5). */ gleich?: boolean; onfertig: (t: string) => Promise<unknown> } = $props();
  let wert = $state(untrack(() => text));
  let zuletzt = untrack(() => text);
  let warten: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const neu = text;
    untrack(() => {
      if (wert === zuletzt) wert = neu;
      zuletzt = neu;
    });
  });
  function sichere() {
    clearTimeout(warten);
    if (wert === zuletzt) return;
    zuletzt = wert;
    void onfertig(wert);
  }
  function tippt() {
    clearTimeout(warten);
    warten = setTimeout(sichere, 1500);
  }
  onDestroy(sichere);
  // Erst wenn der Name im Feld steht, sonst wäre nichts zu markieren.
  const beginne = (e: HTMLInputElement) => void (gleich && tick().then(() => (e.focus(), e.select())));
</script>

<svelte:window onbeforeunload={sichere} />
<label>
  <span>{beschriftung}</span>
  {#if einzeilig}
    <input use:beginne type="text" placeholder={platzhalter} bind:value={wert} oninput={tippt} onblur={sichere} />
  {:else}
    <textarea rows="5" placeholder={platzhalter} bind:value={wert} oninput={tippt} onblur={sichere}></textarea>
  {/if}
</label>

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
