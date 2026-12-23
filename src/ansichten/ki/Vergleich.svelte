<script lang="ts">
  // Zwei Fassungen einer Stelle (0.5.0, Schritt 4): nebeneinander, schmal
  // untereinander. Was rechts Geheimes verraten könnte, steht rot da und mit
  // dem Wort „geheim“. Alles ist nur Text, nie HTML.
  import type { Kiverdacht } from "../../lib/kern";
  import { ohneZiele } from "./texte";

  let { links, rechts, verdacht = [] }: {
    links: { name: string; text: string };
    rechts: { name: string; text: string };
    /** Gilt für die rechte Fassung. */
    verdacht?: Kiverdacht[];
  } = $props();

  const text = $derived(ohneZiele(rechts.text));
  const teile = $derived.by(() => {
    const worte = verdacht.filter((v) => v.grund !== "verweis").map((v) => v.wort);
    if (!worte.length) return [{ text, geheim: false }];
    const muster = worte
      .sort((a, b) => b.length - a.length)
      .map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, "\\$&").replace(/\s+/g, "\\s+"))
      .join("|");
    // Mit einer Klammer liefert `split` auch die Treffer, an jeder zweiten Stelle.
    return text.split(new RegExp(`(?<![\\p{L}\\p{N}])(${muster})(?![\\p{L}\\p{N}])`, "giu")).map((t, i) => ({ text: t, geheim: i % 2 === 1 }));
  });
  const einfach = (t: string) => t.replace(/\s+/g, " ").toLowerCase();
  const gezeigt = $derived(new Set(teile.filter((t) => t.geheim).map((t) => einfach(t.text))));
  /** Verweise und was im Text anders geschrieben ist, etwa „1.251“ statt „1251“. */
  const daneben = $derived(verdacht.filter((v) => v.grund === "verweis" || !gezeigt.has(einfach(v.wort))));

  const verweise = (t: string) => [...t.matchAll(/\[([^\]]*)\]\(\s*([^)\s]+)[^)]*\)/g)].map(([, name, ziel]) => ({ name, ziel }));
  /** Das Ziel eines Verweises sieht man im Text nicht, also wird es genannt. */
  const neue = $derived.by(() => {
    const bekannt = new Set(verweise(links.text).map((v) => v.ziel));
    return [...new Set(verweise(rechts.text).filter((v) => !bekannt.has(v.ziel)).map((v) => v.name))];
  });
</script>

<div class="vergleich">
  <section aria-label={links.name}>
    <h4>{links.name}</h4>
    <p class="text">{ohneZiele(links.text)}</p>
  </section>
  <section aria-label={rechts.name}>
    <h4>{rechts.name}</h4>
    <p class="text">{#each teile as t, i (i)}{#if t.geheim}<mark>{t.text}</mark> <span class="marke">geheim</span>{:else}{t.text}{/if}{/each}</p>
  </section>
</div>
{#each daneben as v (v.wort)}
  <p>{v.grund === "verweis" ? "Ein Verweis führt zu" : "Darin steckt"} <mark>„{v.wort}“</mark> <span class="marke">geheim</span></p>
{/each}
{#if neue.length}<p class="leise">Ein neues Ziel {neue.length === 1 ? "hat der Verweis" : "haben die Verweise"} {neue.map((n) => `„${n}“`).join(", ")}.</p>{/if}

<style>
  .vergleich {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16rem, 100%), 1fr));
    gap: var(--abstand-3);
  }
  section {
    min-width: 0;
    padding: var(--abstand-2) var(--abstand-3);
    border: var(--rahmen) solid var(--rand);
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
  }
  h4,
  p {
    margin: 0;
  }
  h4 {
    font-size: var(--text-klein);
    color: var(--text-leise);
  }
  .text {
    white-space: pre-line;
    overflow-wrap: anywhere;
  }
  mark {
    background: transparent;
    color: var(--gefahr);
    font-weight: 600;
  }
  .marke {
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid var(--gefahr);
    border-radius: var(--ecke-rund);
    color: var(--gefahr);
    font-size: var(--text-klein);
  }
  .leise {
    color: var(--text-leise);
    font-size: var(--text-klein);
  }
</style>
