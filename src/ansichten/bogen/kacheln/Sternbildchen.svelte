<script lang="ts">
  // Die Sternkarte klein am Bogen (0.6.17). Sie zeichnet nur die Sterne, die
  // auch die große Karte hat, ohne Namen, und ihr Ausschnitt endet bei ihnen:
  // Wie weit der Himmel noch reicht, ist hier nicht zu sehen.
  import type { Werkzeug } from "../../../lib/kern";
  import { sternlinien } from "../../../lib/werkzeug";
  let { werkzeug: w }: { werkzeug: Werkzeug } = $props();
  // Waagerecht gestreckt wie die große Karte.
  const X = (x: number | undefined) => (x ?? 500) * 2.2;
  const Y = (y: number | undefined) => y ?? 500;
  const sterne = $derived(w.zeilen ?? []);
  const rahmen = $derived.by(() => {
    if (!sterne.length) return "0 0 600 200";
    const [xs, ys] = [sterne.map((z) => X(z.x)), sterne.map((z) => Y(z.y))];
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    // Wenige Sterne sollen nicht riesig werden.
    const [b, h] = [Math.max(600, x1 - x0 + 120), Math.max(260, y1 - y0 + 120)];
    return [(x0 + x1 - b) / 2, (y0 + y1 - h) / 2, b, h].map(Math.round).join(" ");
  });
  const an = (s: string | undefined) => s === "erfuellt";
</script>

<svg viewBox={rahmen} aria-hidden="true">
  {#each sternlinien(w) as l (`${l.von.id}/${l.zu.id}`)}<line class:an={an(l.von.status) && an(l.zu.status)} x1={X(l.von.x)} y1={Y(l.von.y)} x2={X(l.zu.x)} y2={Y(l.zu.y)} />{/each}
  {#each sterne as z (z.id)}
    {#if an(z.status)}<circle class="hof" cx={X(z.x)} cy={Y(z.y)} r="30" />{/if}
    <circle class="stern" class:an={an(z.status)} class:schemen={z.status === "schemen"} cx={X(z.x)} cy={Y(z.y)} r={an(z.status) ? 13 : 8} />
  {/each}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    max-height: 18rem;
    background: radial-gradient(circle at 50% 100%, var(--k-szene), var(--stern-grund));
  }
  line {
    stroke: var(--stern-linie);
    stroke-width: 3;
  }
  line.an {
    stroke: var(--stern-feuer);
  }
  .stern {
    fill: var(--stern-linie);
  }
  .stern.schemen {
    opacity: 0.4;
  }
  .stern.an {
    fill: var(--stern-feuer);
  }
  .hof {
    fill: var(--stern-feuer);
    opacity: 0.22;
  }
</style>
