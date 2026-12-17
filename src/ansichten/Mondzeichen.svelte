<script lang="ts">
  // Ein voller Mond als kleiner Kreis in seiner Farbe. Der Name steht im
  // Hinweis und für Vorleseprogramme.
  let { name, farbe, groesse = "1em" }: { name: string; farbe: string | null; groesse?: string } = $props();
</script>

<svg class="mond" viewBox="0 0 10 10" width={groesse} height={groesse} role="img" aria-label={`Vollmond ${name}`} style:--mondfarbe={farbe || "var(--flaeche-1)"}>
  <title>Vollmond {name}</title>
  <circle cx="5" cy="5" r="4.2" />
</svg>

<style>
  .mond {
    display: inline-block;
    vertical-align: -0.12em;
    flex: none;
  }
  circle {
    fill: var(--mondfarbe);
    stroke: var(--mond-rand);
    stroke-width: 0.9;
  }
</style>
