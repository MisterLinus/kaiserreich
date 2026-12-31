<script lang="ts">
  // Was ein Eintrag der Regeln für den Charakter bedeutet (0.6.2).
  import Regeltext from "../regeln/Regeltext.svelte";
  import type { Regeleintrag } from "../../lib/kern";
  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  import { aktionsart, ausschlusssatz, brauchtsatz, feldzeichen, INTERN, kennzeichnung, rechensaetze, ton } from "../../lib/regelwerk";
  let { eintrag: e }: { eintrag: Regeleintrag } = $props();
  // Was die Kampftechnik einer Waffe oder eines Schilds bewirkt (0.6.4).
  const techniken = $derived(buch.eintraege.filter((t) => t.liste === "kampftechnik" && t.bezug?.includes(e.id) && (t.text || t.erklaerung)));
  // Sonderregeln eines Volks oder einer Klasse stehen gleich dabei (0.6.5).
  const sonder = $derived(buch.eintraege.filter((t) => t.liste === "faehigkeit" && t.bezug?.includes(e.id)));
  const felder = $derived(Object.entries(e.felder ?? {}).filter(([k]) => !INTERN.has(k)));
  const rechnet = $derived(rechensaetze(e, buch.finde));
  const saetze = $derived([brauchtsatz(e, buch.finde), ausschlusssatz(e, buch.finde)].filter(Boolean));
</script>

{#if e.aktionsarten?.length}<p class="art" data-ton={ton(e)}>{e.aktionsarten.map(aktionsart).join(", ")}</p>{/if}
{#if kennzeichnung(e)}<p class="kennzeichnung">{kennzeichnung(e)}</p>{/if}
{#if e.text}<Regeltext text={e.text} />{/if}
{#if e.erklaerung}<p class="leise">{e.erklaerung}</p>{/if}
{#if felder.length}
  <dl>{#each felder as [k, w] (k)}<dt>{k}</dt><dd>{w}{#if feldzeichen(e, k)}{" "}<span class="feldzeichen">{feldzeichen(e, k)}</span>{/if}</dd>{/each}</dl>
{/if}
{#each techniken as t (t.id)}<p><strong>{t.name}{t.aktionsarten?.length ? ` (${t.aktionsarten.map(aktionsart).join(", ")})` : ""}:</strong> {[t.text, t.erklaerung].filter(Boolean).join(" ")}</p>{/each}
{#each sonder as t (t.id)}<details class="sonder"><summary>{t.name}</summary><Regeltext text={[t.text, t.erklaerung].filter(Boolean).join("\n")} /></details>{/each}
{#each saetze as s (s)}<p>{s}</p>{/each}
{#if rechnet.length}
  <details>
    <summary>Was die App dafür rechnet</summary>
    <ul>{#each rechnet as satz, i (i)}<li>{satz}</li>{/each}</ul>
  </details>
{/if}

<style>
  p {
    margin: 0 0 var(--abstand-2);
  }
  .art {
    display: inline-block;
    padding: 0 var(--abstand-2);
    border-radius: var(--ecke-1);
    font-size: var(--text-klein);
    font-weight: 600;
  }
  .kennzeichnung {
    display: inline-block;
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    font-size: var(--text-klein);
  }
  .sonder {
    margin-bottom: var(--abstand-2);
  }
  .sonder summary {
    color: inherit;
    font-size: inherit;
    font-weight: 600;
  }
  dl {
    display: grid;
    grid-template-columns: minmax(5.5rem, max-content) 1fr;
    gap: var(--abstand-1) var(--abstand-3);
    margin: 0 0 var(--abstand-2);
  }
  dt {
    color: var(--text-leise);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  ul {
    margin: var(--abstand-1) 0 0;
    padding-left: 1.2em;
  }
  summary {
    cursor: pointer;
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
