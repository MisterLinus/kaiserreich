<script lang="ts">
  // Das Bild eines Charakters (0.6.13): sein eigenes, sonst das seines
  // Artikels, sonst der Anfangsbuchstabe. Einen Artikel, den der Betrachter
  // nicht sehen darf, nennt der Kern hier gar nicht erst.
  import { spielerwelt as welt } from "../../lib/spielerwelt.svelte";
  let { wer, name, bild = "", artikel = "", rund = false, lage = "" }: { wer: string; name: string; bild?: string; artikel?: string; rund?: boolean; /** Ein eigener Ausschnitt als `style` (0.6.27). */ lage?: string } = $props();
  $effect(() => {
    if (bild) welt.holeBild(wer, bild);
    else if (artikel) welt.holeArtikel(artikel);
  });
  const src = $derived(bild ? welt.bild(wer, bild) : (welt.artikel[artikel]?.bild ?? null));
  // Ohne eigenen Ausschnitt gilt der, den der Artikel für sein Bild nennt (0.6.28).
  const stelle = $derived(lage || (bild ? "" : (welt.artikel[artikel]?.lage ?? "")));
</script>

<span class="figur" class:rund>
  {#if src}<img {src} alt={name ? `Bild von ${name}` : ""} draggable="false" style={stelle || null} />{:else}<span aria-hidden="true">{name.trim().charAt(0).toUpperCase() || "?"}</span>{/if}
</span>

<style>
  .figur {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    overflow: hidden;
    border-radius: var(--ecke-1);
    background: var(--flaeche-1);
    color: var(--text-leise);
    font-family: var(--schrift-titel);
    font-size: 1.5em;
  }
  .rund {
    border-radius: 50%;
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 20%;
  }
</style>
