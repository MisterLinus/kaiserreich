<script lang="ts">
  // Ein voller Mond: sein Bild, rund ausgeschnitten, sonst ein Kreis in
  // seiner Farbe. Der Name steht im Hinweis und für Vorleseprogramme.
  import { dateiUrl } from "../lib/kern";

  let { name, farbe, bild = null, groesse = "1em" }: { name: string; farbe: string | null; bild?: string | null; groesse?: string } = $props();
  let kaputt = $state(false);
</script>

{#if bild && !kaputt}
  <span class="mond bild" style:width={groesse} style:height={groesse}>
    <img src={dateiUrl(bild, 128)} alt={`Vollmond ${name}`} title={`Vollmond ${name}`} onerror={() => (kaputt = true)} />
  </span>
{:else}
  <svg class="mond" viewBox="0 0 10 10" width={groesse} height={groesse} role="img" aria-label={`Vollmond ${name}`} style:--mondfarbe={farbe || "var(--flaeche-1)"}>
    <title>Vollmond {name}</title>
    <circle cx="5" cy="5" r="4.2" />
  </svg>
{/if}

<style>
  .mond {
    display: inline-block;
    vertical-align: -0.12em;
    flex: none;
  }
  /* Rund ausgeschnitten und etwas vergrößert: so fällt der dunkle Hintergrund
     um die Scheibe weg, den DALL-E nicht durchsichtig machen kann. */
  .bild {
    overflow: hidden;
    border-radius: 50%;
    line-height: 0;
  }
  .bild img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    transform: scale(1.3);
  }
  circle {
    fill: var(--mondfarbe);
    stroke: var(--mond-rand);
    stroke-width: 0.9;
  }
</style>
