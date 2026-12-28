<script lang="ts">
  // Ein besonderer Grabstein (0.6.17): sein eigenes Bild, darauf Bildnis, Name
  // und Datum an der Stelle, die die Spielleitung bestimmt hat. Alle Maße
  // hängen an seiner Breite, damit er auf der Wiese und in der Vorschau
  // gleich aussieht.
  import type { Gedenken, Grabsicht } from "../../lib/kern";
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  import { brauchtHell, freigestellt, type Stein } from "../../lib/stein";
  import Figur from "./Figur.svelte";
  let { g, d }: { g: Pick<Grabsicht, "id" | "bogen" | "name" | "bild" | "artikel" | "todestag">; d: Gedenken } = $props();
  $effect(() => welt.holeBild("", d.stein ?? ""));
  const roh = $derived(welt.bild("", d.stein ?? ""));
  let stein = $state.raw<Stein | null>(null);
  const hell = $derived(!!stein && brauchtHell(stein.hell, d.mitte || 500, d.oben || 105, d.breite || 800));
  $effect(() => {
    const q = roh;
    if (!q) return void (stein = null);
    let gilt = true;
    void freigestellt(q).then((s) => gilt && (stein = s));
    return () => (gilt = false);
  });
</script>

<span class="sonderstein">
  {#if stein}<img class="gestalt" src={stein.src} alt="" draggable="false" />{:else}<span class="schlicht"></span>{/if}
  <span class="tafel" class:hell style:left={`${(d.mitte || 500) / 10}%`} style:top={`${(d.oben || 105) / 10}%`} style:width={`${(d.breite || 800) / 10}%`} style:--weite={(d.breite || 800) / 800}>
    <span class="oval"><Figur rund wer={g.bogen || g.id} name={g.name} bild={g.bild} artikel={g.artikel} /></span>
    <span class="name" class:lang={g.name.length > 14}>{g.name}</span>
    {#if g.todestag}<span class="tag">† {g.todestag}</span>{/if}
  </span>
</span>

<style>
  .sonderstein {
    position: relative;
    display: block;
    width: 100%;
    container-type: inline-size;
  }
  .gestalt,
  .schlicht {
    display: block;
    width: 100%;
    filter: var(--park-dunkel);
  }
  .schlicht {
    aspect-ratio: 993 / 1517;
    filter: none;
    background: var(--friedhof-stein) center / 100% 100% no-repeat;
  }
  .tafel {
    position: absolute;
    transform: translateX(-50%);
    display: grid;
    justify-items: center;
    gap: 0.15em;
    color: var(--park-schrift);
    font-family: var(--schrift-titel);
    font-size: calc(13.5cqw * var(--weite));
    line-height: 1.12;
    text-align: center;
  }
  .oval {
    width: 3em;
    height: 3em;
    margin-bottom: 0.4em;
  }
  .oval :global(.figur) {
    background: transparent;
    color: var(--park-schrift);
    font-size: 1em;
  }
  /* Steine sind verschieden hell: Ein schmaler Schein hält die Schrift lesbar. */
  .name,
  .tag {
    text-shadow: 0 0 0.12em var(--park-schein), 0 0 0.25em var(--park-schein), 0 0 0.4em var(--park-schein);
  }
  /* Auf dunklem Stein helle Schrift, wie mit Gold ausgelegt. */
  .hell,
  .hell .oval :global(.figur) {
    color: var(--rolle-tinte);
  }
  .hell .name,
  .hell .tag {
    text-shadow: 0 0.04em 0.1em var(--gedenk-grund), 0 0 0.35em var(--gedenk-grund);
  }
  .name {
    font-weight: 600;
    overflow-wrap: anywhere;
    hyphens: auto;
  }
  .name.lang {
    font-size: 0.82em;
  }
  .tag {
    font-size: 0.74em;
  }
</style>
