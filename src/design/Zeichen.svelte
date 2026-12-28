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
    kompakt: "M2.5 3.5h11M2.5 6.5h11M2.5 9.5h11M2.5 12.5h11",
    nadel: "M5.5 2.5h5M6.5 2.5v4L4.5 9h7l-2-2.5v-4M8 9v4.5",
    tabzurueck: "M2.5 13V5.5h4L8 3.5h5.5V13zM10 8H5.5M7.300 6.200L5.500 8l1.800 1.800",
    punkte: "M3 8h.1M8 8h.1M13 8h.1",
    teilen: "M2.5 3.5h11v9h-11zM8 3.5v9",
    vereinen: "M2.5 3.5h11v9h-11z",
    hinueber: "M2.5 8h11M10 4.5L13.5 8 10 11.5M2.5 4.5L6 8l-3.5 3.5",
    loesen: "M6.5 3.5h-3v9h9v-3M9 2.5h4.5V7M13.5 2.5L7.5 8.5",
    andocken: "M9.5 3.5h3v9h-9v-3M7 2.5H2.5V7M2.5 2.5l6 6",
    fenster: "M3.5 5.5h7v7h-7zM5.5 5.5v-2h7v7h-2",
    zurueck: "M5.5 3L2.5 6l3 3M2.5 6h7a4 4 0 0 1 0 8H6",
    wieder: "M10.5 3l3 3-3 3M13.5 6h-7a4 4 0 0 0 0 8H10",
    sichern: "M3 2.5h8l2.5 2.5v8.5H3zM5.5 2.5v3.5h5V2.5M5 13.5V9.5h6v4",
    truhe: "M2 7.5h12v6H2zM2 7.5V6a3.5 3.5 0 0 1 3.5-3.5h5A3.5 3.5 0 0 1 14 6v1.5M6.8 7.5v2.2h2.4V7.5M5 2.6v4.9M11 2.6v4.9",
    sprechblase: "M2.5 3.5h11v7.5H8l-3 2.5V11H2.5zM5 6.5h6M5 8.5h4",
    update: "M8 13.5V5M4.5 8.5L8 5l3.5 3.5M3 2.5h10",
    mond: "M13.5 9.6A5.8 5.8 0 1 1 6.4 2.5a4.6 4.6 0 0 0 7.1 7.1z",
    schloss: "M3.5 7.5h9v6h-9zM5.5 7.5V5.5a2.5 2.5 0 0 1 5 0v2M8 10v1.5",
    person: "M8 2.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM3 13.5c.6-2.6 2.6-4 5-4s4.4 1.4 5 4",
    auge: "M1.5 8s2.5-4.5 6.5-4.5S14.5 8 14.5 8 12 12.5 8 12.5 1.5 8 1.5 8zM8 6a2 2 0 1 0 0 4 2 2 0 0 0 0-4z",
    papierkorb: "M2.5 4.5h11M6 4.5V2.5h4v2M4 4.5l.7 9h6.6l.7-9M6.7 7v4M9.3 7v4",
    stift: "M10.5 2.5l3 3-8 8H2.5v-3zM9 4l3 3",
    bild: "M2.5 3.5h11v9h-11zM2.5 10.5l3.5-3.5 3 3 2-2 2.5 2.5M10 6.2a.8.8 0 1 0 0 .1",
    verweis: "M7 9a2.5 2.5 0 0 0 3.5 0l2.5-2.5a2.5 2.5 0 0 0-3.5-3.5L8.5 4M9 7a2.5 2.5 0 0 0-3.5 0L3 9.5A2.5 2.5 0 0 0 6.5 13l1-1",
    liste: "M2.5 3.5h11v9h-11zM2.5 6.5h11M2.5 9.5h11M6 3.5v9",
    stern: "M8 2l1.8 3.8 4.2.5-3.1 2.9.8 4.1L8 11.3l-3.7 2 .8-4.1L2 6.3l4.2-.5z",
    buch: "M2.5 3.5H7a1 1 0 0 1 1 1v9a1 1 0 0 0-1-1H2.5zM13.5 3.5H9a1 1 0 0 0-1 1v9a1 1 0 0 1 1-1h4.5z",
    zahnrad: "M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5zM7 1.5h2l.4 1.8 1.4.6 1.6-1 1.4 1.4-1 1.6.6 1.4 1.8.4v2l-1.8.4-.6 1.4 1 1.6-1.4 1.4-1.6-1-1.4.6L9 14.5H7l-.4-1.8-1.4-.6-1.6 1-1.4-1.4 1-1.6-.6-1.4L.8 9V7l1.8-.4.6-1.4-1-1.6 1.4-1.4 1.6 1 1.4-.6z",
    links: "M10 3L5 8l5 5",
    rechts: "M6 3l5 5-5 5",
    baum: "M8 2.5a2 2 0 1 0 0 4 2 2 0 0 0 0-4zM8 6.5v3M4 9.5h8M4 9.5v2M12 9.5v2M4 11.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3zM12 11.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3z",
    // Seitenleiste (Phase 4, Schritt A)
    haus: "M2.5 7.5L8 3l5.5 4.5M4 6.5v7h8v-7M6.5 13.5V10h3v3.5",
    ordner: "M2 4.5h4l1.5 1.5H14v7H2z",
    balken: "M2.5 13.5h11M4 13.5V8h2v5.5M7 13.5V4.5h2v9M10 13.5V6.5h2v7",
    tafel: "M2.5 3h11v7.5h-11zM8 10.5V13M5.5 13.5h5",
    kalender: "M2.5 4h11v9.5h-11zM2.5 7h11M5.5 2.5v3M10.5 2.5v3",
    tor: "M3 13.5V6.5a5 5 0 0 1 10 0v7M3 13.5h10M6 13.5v-4a2 2 0 0 1 4 0v4",
    kaefer: "M5.5 6.5h5v4a2.5 2.5 0 0 1-5 0zM6.5 6.5a1.5 1.5 0 0 1 3 0M2.5 8h3M10.5 8h3M3 11.5l2.5-1M13 11.5l-2.5-1M8 6.5v6",
    karte: "M2 4l4-1.5 4 1.5 4-1.5v9.5l-4 1.5-4-1.5-4 1.5zM6 2.5V12M10 4v9.5",
    raster: "M2.5 2.5h4.5v4.5H2.5zM9 2.5h4.5v4.5H9zM2.5 9h4.5v4.5H2.5zM9 9h4.5v4.5H9z",
    wuerfel: "M8 1.8l5.5 3v6.4L8 14.2l-5.500-3V4.800zM2.500 4.800L8 7.800l5.500-3M8 7.800v6.400M8 4.700h.1M5 9h.1M11 9h.1",
    ki: "M7 2.500l1.300 3.700L12 7.500 8.300 8.800 7 12.500 5.700 8.800 2 7.500l3.700-1.300zM12.500 2v3M11 3.500h3M12.500 11v2.500M11.200 12.200h2.600",
    // Zustand auf Kacheln (0.4.2)
    aufgeloest: "M3.5 14V2.5M3.5 3h9l-2.5 2.2 2 1.6-2.4 1.2 1 1.5h-7.1M12.5 11.5l1.5 1.5M11 13.5h.1",
    zerstoert: "M3 13.5V5h2v1.5h1.5V5l1.5 2-1 1.5 2 1.5-1 3.5M13 13.5V8l-2 1.5M2 13.5h12M11 3.5h.1M13 5.5h.1",
    ausgeloescht: "M5.5 13.5V7.5h5v6M4 13.5h8M8 7.5V6M8 4.5c-1.2-.8.8-1.6 0-3M10.5 4c-.8-.6.5-1.1 0-2",
    verschollen: "M5.5 6a2.5 2.5 0 1 1 3.6 2.2C8.3 8.7 8 9.200 8 10M8 12.500h.1M2.500 5V2.500H5M11 2.500h2.500V5M13.500 11v2.500H11M5 13.500H2.500V11",
    vergangenheit: "M4 2.500h8M4 13.500h8M5 2.500c0 3 2 4 3 5.500 1-1.500 3-2.500 3-5.500M5 13.500c0-3 2-4 3-5.500 1 1.500 3 2.500 3 5.500M6.500 12h3",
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
