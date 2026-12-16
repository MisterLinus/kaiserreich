<script lang="ts">
  // Die Sprecheransicht einer Präsentation, für den zweiten Bildschirm: die
  // aktuelle Folie, die nächste, die Notizen und eine Uhr. Sie folgt der
  // Präsentationsseite im Hauptfenster und kann dort weiterblättern.
  import { onDestroy, untrack } from "svelte";
  import Knopf from "../design/Knopf.svelte";
  import { sprecherkanal, type Sprechernachricht } from "../lib/sprecher";
  import { praesentationsnamen } from "../lib/wiki.svelte";

  let { bereich, kennung }: { bereich: string; kennung: string } = $props();

  let stand = $state<Extract<Sprechernachricht, { art: "stand" }> | null>(null);
  let start = $state(Date.now());
  let jetzt = $state(Date.now());

  // Die Seite steht in {#key}, Bereich und Kennung ändern sich also nicht.
  const kanal = untrack(() => sprecherkanal(bereich, kennung));
  kanal.onmessage = (e: MessageEvent<Sprechernachricht>) => {
    if (e.data.art !== "stand") return;
    if (e.data.vorfuehrung && !stand?.vorfuehrung) start = Date.now();
    stand = e.data;
    praesentationsnamen[kennung] = e.data.name;
  };
  kanal.postMessage({ art: "hallo" } satisfies Sprechernachricht);
  // Falls die Präsentation erst danach geöffnet wird, fragt die Ansicht nach.
  const nachfragen = setInterval(() => !stand && kanal.postMessage({ art: "hallo" } satisfies Sprechernachricht), 2000);
  const uhr = setInterval(() => (jetzt = Date.now()), 1000);
  onDestroy(() => {
    clearInterval(nachfragen);
    clearInterval(uhr);
    kanal.close();
  });

  const gehe = (folie: number) => kanal.postMessage({ art: "gehe", folie } satisfies Sprechernachricht);
  const dauer = $derived.by(() => {
    const s = Math.max(0, Math.floor((jetzt - start) / 1000));
    return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
  });

  function taste(e: KeyboardEvent) {
    if (!stand) return;
    if (e.key === "ArrowRight" || e.key === "PageDown" || e.key === " ") gehe(Math.min(stand.anzahl - 1, stand.folie + 1));
    else if (e.key === "ArrowLeft" || e.key === "PageUp") gehe(Math.max(0, stand.folie - 1));
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={taste} />

<div class="sprecher">
  {#if !stand}
    <p class="leise">Warte auf die Präsentation … Öffne sie im Hauptfenster.</p>
  {:else}
    <header class="kopf">
      <h1>{stand.name}</h1>
      <p class="leise" aria-live="polite">Folie {stand.folie + 1} von {stand.anzahl} · {stand.vorfuehrung ? `läuft seit ${dauer}` : "noch nicht vorgeführt"}</p>
    </header>
    <div class="folien">
      <figure class="jetzt">
        {#if stand.bild}<img src="data:image/png;base64,{stand.bild}" alt="Aktuelle Folie: {stand.titel}" />{/if}
        <figcaption>{stand.titel}</figcaption>
      </figure>
      <figure class="danach">
        {#if stand.naechstesBild}<img src="data:image/png;base64,{stand.naechstesBild}" alt="Nächste Folie: {stand.naechsterTitel}" />{/if}
        <figcaption class="leise">{stand.naechsterTitel ? `Als Nächstes: ${stand.naechsterTitel}` : "Das ist die letzte Folie."}</figcaption>
      </figure>
    </div>
    <section class="notizen" aria-label="Notizen">
      {#if stand.notizen.trim()}{stand.notizen}{:else}<span class="leise">Keine Notizen zu dieser Folie.</span>{/if}
    </section>
    <div class="reihe">
      <Knopf art="neben" onclick={() => gehe(Math.max(0, stand!.folie - 1))} disabled={stand.folie === 0}>Zurück</Knopf>
      <Knopf art="haupt" onclick={() => gehe(Math.min(stand!.anzahl - 1, stand!.folie + 1))} disabled={stand.folie >= stand.anzahl - 1}>Weiter</Knopf>
    </div>
  {/if}
</div>

<style>
  .sprecher {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-3);
  }
  h1 {
    margin: 0;
    font-family: var(--schrift-titel);
  }
  p {
    margin: 0;
  }
  .folien {
    display: grid;
    grid-template-columns: 3fr 2fr;
    gap: var(--abstand-4);
    align-items: start;
  }
  figure {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-1);
    margin: 0;
  }
  img {
    width: 100%;
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-2);
  }
  .notizen {
    padding: var(--abstand-4);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-2);
    background: var(--flaeche-1);
    font-size: var(--text-gross);
    line-height: 1.5;
    white-space: pre-wrap;
  }
  .reihe {
    display: flex;
    gap: var(--abstand-2);
  }
  .leise {
    color: var(--text-leise);
  }
</style>
