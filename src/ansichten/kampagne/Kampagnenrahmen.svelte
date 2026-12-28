<script lang="ts">
  // Kopf und Aussehen einer Kampagne (0.6.8): Banner, Rahmen, Schrift der
  // Überschriften und Farbton. Fließtext und Grund bleiben die der App.
  import type { Snippet } from "svelte";
  import { kampagnen } from "../../lib/kampagnen.svelte";
  import type { Kampagnenaussehen } from "../../lib/kern";

  let { id, aussehen: a, name, unterzeile = "", zeilen = "", marke = "", flach = false, ohnerahmen = false, ohnekopf = false, onbanner, children }: { id: string; aussehen: Kampagnenaussehen; name: string; unterzeile?: string; marke?: string; /** Beim Bearbeiten nimmt der Banner nur halb so viel Platz. */ flach?: boolean; /** Zeilen im Banner, etwa Datum und Ort (0.6.14). */ zeilen?: string; /** Der Rahmen steht dann nur um einzelne Teile. */ ohnerahmen?: boolean; /** Titel und Zeilen stehen schon in der Szene. */ ohnekopf?: boolean; /** Ein Klick auf den Kopf führt zur Startseite. */ onbanner?: () => void; children: Snippet } = $props();
  $effect(() => {
    for (const n of [a.banner, a.rahmen, a.schrift]) kampagnen.hole(id, n);
  });
  const banner = $derived(kampagnen.datei(id, a.banner));
  const rahmen = $derived(kampagnen.datei(id, a.rahmen));
  const familie = $derived(a.schrift ? `kampagne-${id}-${a.schrift.replace(/[^a-z0-9]/gi, "")}` : "");
  $effect(() => {
    const daten = kampagnen.datei(id, a.schrift);
    if (!daten || typeof FontFace === "undefined" || [...document.fonts].some((f) => f.family.replaceAll('"', "") === familie)) return;
    new FontFace(familie, `url(${daten})`).load().then((f) => document.fonts.add(f), () => {});
  });
  const farbe = (f: string | undefined, sonst: string) => (/^#[0-9a-f]{6}$/i.test(f ?? "") ? f! : sonst);
</script>

<div
  class="kampagne"
  style:--k-hell={farbe(a.hell, "#8a5a17")}
  style:--k-dunkel={farbe(a.dunkel, "#dba757")}
  style:--k-schrift={familie ? `"${familie}", var(--bogen-schrift-titel)` : "var(--bogen-schrift-titel)"}
>
  {#if !ohnekopf}<header class:mitbild={!!banner} class:start={!!onbanner} class:flach style:--banner={banner ? `url("${banner}")` : "none"}>
    <div class="titel">
      <h2>{name || "Ohne Namen"}</h2>
      {#if marke}<span class="marke">{marke}</span>{/if}
      {#if unterzeile}<p>{unterzeile}</p>{/if}
      {#if zeilen}<p class="zeilen">{zeilen}</p>{/if}
    </div>
    {#if onbanner}<button type="button" class="heim" aria-label={`Zur Startseite: ${name || "Ohne Namen"}`} onclick={onbanner}></button>{/if}
  </header>{/if}
  <div class="koerper" style:--k-rahmen={rahmen ? `url("${rahmen}")` : "none"} style:--k-tor={rahmen ? "34px" : undefined} class:gerahmt={!!rahmen && !ohnerahmen} style:border-image-source={rahmen && !ohnerahmen ? `url("${rahmen}")` : undefined}>{@render children()}</div>
</div>

<style>
  .kampagne {
    --k-ton: light-dark(var(--k-hell), var(--k-dunkel));
    --k-linie: color-mix(in oklab, var(--k-ton) 38%, var(--rand));
    display: flex;
    flex-direction: column;
    gap: var(--abstand-4);
    min-width: 0;
  }
  header {
    position: relative;
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    justify-content: space-between;
    gap: var(--abstand-3);
    padding-bottom: var(--abstand-3);
    border-bottom: 3px double var(--k-ton);
  }
  /* Der Text steht auf einem dunklen Verlauf, nie auf dem blanken Bild. */
  header.mitbild {
    aspect-ratio: 3 / 1;
    max-height: 24rem;
    width: 100%;
    padding: var(--abstand-4);
    border: 0;
    border-radius: var(--ecke-2);
    background: var(--k-schleier), var(--banner) center / cover;
    color: var(--k-bannertext);
  }
  .zeilen {
    margin-top: var(--abstand-2);
    font-size: var(--text-gross);
    white-space: pre-line;
  }
  .heim {
    position: absolute;
    inset: 0;
    padding: 0;
    border: 0;
    border-radius: inherit;
    background: none;
    cursor: pointer;
  }
  .heim:focus-visible {
    outline: 3px solid currentColor;
    outline-offset: -6px;
  }
  header.mitbild.flach {
    aspect-ratio: 6 / 1;
  }
  .titel {
    max-width: min(100%, 34rem);
  }
  h2,
  p {
    margin: 0;
  }
  h2 {
    font-family: var(--k-schrift);
    font-size: 2.6rem;
    font-weight: 400;
    line-height: 1.1;
    color: var(--k-ton);
    overflow-wrap: anywhere;
  }
  /* Mit eigener Startseite (0.6.14) steht der Titel hell und mittig, wie im Entwurf. */
  .mitbild.start {
    align-items: center;
  }
  .mitbild.start h2 {
    color: var(--k-bannertext);
  }
  .mitbild h2 {
    color: color-mix(in oklab, var(--k-dunkel) 70%, var(--k-bannerlicht));
  }
  .marke {
    display: inline-block;
    margin-top: var(--abstand-1);
    padding: 0 var(--abstand-2);
    border: var(--rahmen) solid currentColor;
    border-radius: var(--ecke-1);
    font-size: var(--text-klein);
  }
  .koerper {
    display: flex;
    flex-direction: column;
    gap: var(--abstand-5);
    min-width: 0;
  }
  .koerper :global(h3) {
    font-family: var(--k-schrift);
    font-size: 1.65rem;
    font-weight: 400;
    color: var(--k-ton);
  }
  .gerahmt {
    padding: var(--abstand-3);
    border: 44px solid transparent;
    border-image-slice: 25%;
    border-image-repeat: stretch;
  }
  @media (max-width: 40rem) {
    header.mitbild {
      aspect-ratio: auto;
      min-height: 9rem;
    }
    h2 {
      font-size: 1.9rem;
    }
    .gerahmt {
      padding: 0;
      border-width: 22px;
    }
  }
</style>
