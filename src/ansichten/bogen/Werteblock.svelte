<script lang="ts">
  // Zahlen als Plaketten, Schilde oder Zeilen. Ein Klick zeigt die Herkunft.
  // Die Farbe eines Werts kommt aus den Regeln (0.6.4). Ohne `onwahl` ist nichts
  // anzuklicken, so am eingefrorenen Bogen (0.6.26).
  import { blick } from "../../lib/wertblick.svelte";
  import { vorteilswort } from "../../lib/bogen";
  import type { Bogen, Rechnung } from "../../lib/kern";

  import { regelbuch as buch } from "../../lib/regelbuch.svelte";
  type Wert = Rechnung["werte"][number];
  let { werte, form, bogen, farbe = (id) => buch.finde(id)?.felder?.Farbe, onwahl }: { werte: Wert[]; form: "plakette" | "schild" | "zeile"; bogen: Bogen; /** Nach welcher Regel ein Wert seine Farbe bekommt. */ farbe?: (id: string) => string | undefined; onwahl?: (w: Wert) => void } = $props();
  const eigen = (w: Wert) => (bogen.abweichungen ?? []).some((a) => (a.ziel === w.id || (w.id.startsWith("waffe:") && a.ziel === "waffenangriff")) && !a.ruht);
</script>

<ul class={form}>
  {#each werte as w (w.id)}
    <li>
      {#if onwahl}<button type="button" class="wert" use:blick={{ wert: w }} onclick={() => onwahl(w)} aria-label={`${w.name}: ${w.zahl}. Herkunft zeigen`}>{@render inhalt(w)}</button>
      {:else}<div class="wert">{@render inhalt(w)}</div>{/if}
    </li>
  {/each}
</ul>

{#snippet inhalt(w: Wert)}
  <strong data-farbe={farbe(w.id.startsWith("waffe:") ? "waffenangriff" : w.id)} class:lang={String(w.zahl).length > 2}>{w.zahl}</strong>
  <span class="name" class:schmal={/\S{14,}/.test(w.name)}>{w.name}</span>
  {#if w.vorteil || eigen(w) || w.gedeckelt !== null}
    <span class="zusatz">{[w.vorteil ? vorteilswort(w.vorteil) : "", w.gedeckelt !== null ? `höchstens ${w.gedeckelt}` : "", eigen(w) ? "mit freiem Eintrag" : ""].filter(Boolean).join(", ")}</span>
  {/if}
{/snippet}

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }
  button {
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  strong {
    font-variant-numeric: tabular-nums lining-nums;
    font-weight: 600;
  }
  /* Ein sehr langes Wort stieße sonst an seinen Nachbarn. */
  .plakette .schmal,
  .schild .schmal {
    font-size: 0.84em;
  }
  .zusatz {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
  .plakette,
  .schild {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(4.7em, 1fr));
    gap: var(--abstand-2) var(--abstand-1);
  }
  .plakette .wert,
  .schild .wert {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    width: 100%;
    padding: 0;
    font-size: max(12px, 0.86em);
    margin-inline: -0.5em;
    overflow-wrap: normal;
    text-align: center;
    line-height: 1.2;
  }
  .plakette strong,
  .schild strong {
    display: grid;
    place-items: center;
    width: 2.35em;
    font-size: 1.55em;
    text-shadow: var(--bogen-praegung);
    transition: transform var(--tempo);
  }
  .plakette strong {
    height: 2.35em;
    border-radius: 50%;
    background: var(--bogen-plakette) center / 100% 100% no-repeat var(--bogen-wertfarbe);
    box-shadow: var(--schatten-1);
    color: var(--bogen-wertschrift);
  }
  .schild strong {
    height: 2.6em;
    padding-bottom: 0.15em;
    color: var(--bogen-wertschrift);
    position: relative;
    isolation: isolate;
  }
  /* Die Farbe unter dem Bild, in derselben Form. */
  .schild strong::before {
    content: "";
    position: absolute;
    inset: 1px;
    z-index: -2;
    background: var(--bogen-wertfarbe);
    clip-path: polygon(50% 0, 62% 6%, 70% 9%, 99% 12%, 100% 30%, 99% 45%, 97% 55%, 92% 65%, 85% 75%, 77% 83%, 69% 90%, 61% 95%, 50% 100%, 39% 95%, 31% 90%, 23% 83%, 15% 75%, 8% 65%, 3% 55%, 1% 45%, 0 30%, 1% 12%, 30% 9%, 38% 6%);
  }
  .schild strong::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background: var(--bogen-schildbild) center / 100% 100% no-repeat;
  }
  .lang {
    letter-spacing: -0.03em;
  }
  button:hover strong {
    transform: translateY(-2px);
  }
  .zeile li {
    border-bottom: var(--rahmen) solid var(--rand);
  }
  .zeile li:last-child {
    border-bottom: 0;
  }
  .zeile .wert {
    display: grid;
    grid-template-columns: 1fr auto;
    align-items: baseline;
    gap: 0 var(--abstand-3);
    width: 100%;
    min-height: var(--ziel);
    padding: var(--abstand-1) var(--abstand-2);
    text-align: left;
  }
  .zeile strong {
    order: 2;
    font-size: var(--text-gross);
  }
  .zeile .zusatz {
    order: 3;
    grid-column: 1 / -1;
  }
  .zeile button:hover {
    background: color-mix(in oklab, var(--bogen-messing-hell) 16%, transparent);
  }
</style>
