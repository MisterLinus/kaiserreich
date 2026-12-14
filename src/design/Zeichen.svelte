<script lang="ts">
  // Kleine Strichzeichen für Leisten und Knöpfe. Sie tragen immer die
  // Textfarbe ihrer Umgebung und sind für Vorleseprogramme unsichtbar;
  // die Beschriftung gehört an den Knopf.
  const PFADE = {
    menue: "M2.5 4h11M2.5 8h11M2.5 12h11",
    minimieren: "M3 8h10",
    maximieren: "M3.5 3.5h9v9h-9z",
    schliessen: "M3.5 3.5l9 9M12.5 3.5l-9 9",
    plus: "M8 3v10M3 8h10",
    teilen: "M2.5 3.5h11v9h-11zM8 3.5v9",
    vereinen: "M2.5 3.5h11v9h-11z",
    hinueber: "M2.5 8h11M10 4.5L13.5 8 10 11.5M2.5 4.5L6 8l-3.5 3.5",
    loesen: "M6.5 3.5h-3v9h9v-3M9 2.5h4.5V7M13.5 2.5L7.5 8.5",
    andocken: "M9.5 3.5h3v9h-9v-3M7 2.5H2.5V7M2.5 2.5l6 6",
    fenster: "M3.5 5.5h7v7h-7zM5.5 5.5v-2h7v7h-2",
  } as const;

  let { name }: { name: keyof typeof PFADE } = $props();
</script>

<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false">
  <path d={PFADE[name]} />
</svg>

<style>
  svg {
    width: 1rem;
    height: 1rem;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
