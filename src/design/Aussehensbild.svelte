<script lang="ts">
  // Das Bild zu einem Design oder Bogenstil (0.6.27), aus den gemalten
  // Bildern, mit denen es auch in der App gezeichnet wird.
  import leder from "./bogen/leder.webp";
  import plakette from "./bogen/plakette.webp";
  import schild from "./bogen/schild.webp";
  import holz from "./wiki/bilder/leiste-holz.webp";
  import pergament from "./wiki/bilder/pergament.jpg";
  import hellleiste from "./wiki/bilder/leiste-pergament.webp";
  let { art, name }: { art: "design" | "bogenstil"; name: string } = $props();
  const stile = import.meta.glob<string>("./bogen/stile/*-{grund,grund-dunkel,grund-hell,marke,schild}.webp", { eager: true, import: "default" });
  const app = import.meta.glob<string>("./wiki/bilder/*-{grund,leiste}.webp", { eager: true, import: "default" });
  // Wo ein Design keine eigene Seitenleiste hat, leiht es sich dasselbe Bild wie in `design.css`.
  const welt = (k: string, leiste = app[`./wiki/bilder/${k}-leiste.webp`]): [string, string][] => [[app[`./wiki/bilder/${k}-grund.webp`], leiste]];
  const von = (teil: string) => stile[`./bogen/stile/${name}-${teil}.webp`];
  const DESIGN: Record<string, [grund: string, leiste: string][]> = {
    hell: [[pergament, hellleiste]],
    dunkel: [[holz, holz]],
    system: [[pergament, hellleiste], [holz, holz]],
    tiefenwald: welt("wald"),
    sternenregen: welt("stern"),
    valcon: welt("valcon", stile["./bogen/stile/glut-grund-dunkel.webp"]),
    mylrie: welt("mylrie", stile["./bogen/stile/muschel-grund-dunkel.webp"]),
    obsidian: welt("obsidian", stile["./bogen/stile/kristall-grund-hell.webp"]),
    akte: welt("akte", leder),
    ...Object.fromEntries(["purpursee", "bibliothek", "flammen", "raben"].map((k) => [k, welt(k)])),
  };
  const grund = $derived(name === "akte" ? leder : (von("grund-dunkel") ?? von("grund")));
  const marken = $derived(name === "akte" ? [plakette, schild] : [von("marke"), von("schild")]);
</script>

<span class="bild">
  {#if art === "design"}
    {#each DESIGN[name] ?? [] as [flaeche, leiste], i (i)}
      <span class="haelfte" style:background-image={`url("${flaeche}")`}>{#if i === 0}<span class="leiste" style:background-image={`url("${leiste}")`}></span>{/if}</span>
    {/each}
  {:else if name === "schlicht"}
    <span class="haelfte marken"><i></i><i class="eckig"></i></span>
  {:else}
    <span class="haelfte marken" style:background-image={`url("${grund}")`}>{#each marken as m, i (i)}{#if m}<img src={m} alt="" draggable="false" />{/if}{/each}</span>
  {/if}
</span>

<style>
  .bild {
    display: flex;
    width: 100%;
    height: 100%;
  }
  .haelfte {
    position: relative;
    flex: 1;
    background-size: cover;
    background-position: center;
  }
  .leiste {
    position: absolute;
    inset: 0 auto 0 0;
    width: 1.9rem;
    background-size: 100% 100%;
    box-shadow: var(--schatten-1);
  }
  .marken {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8%;
  }
  img {
    width: 30%;
    max-height: 70%;
    object-fit: contain;
  }
  i {
    width: 2.4rem;
    height: 2.4rem;
    border: 2px solid var(--akzent);
    border-radius: 50%;
    background: var(--flaeche-3);
  }
  .eckig {
    border-radius: var(--ecke-1);
  }
</style>
