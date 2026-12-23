<script lang="ts">
  // Das gezeichnete Emblem einer KI-Figur (0.5.0, Schritt 7). Nur Schmuck: Der
  // Name steht immer daneben. Ohne Farbe gilt die Akzentfarbe.
  import type { Kiemblem } from "../lib/kern";

  let { name, farbe = null }: { name: Kiemblem; farbe?: string | null } = $props();

  const PFADE: Record<Kiemblem, string> = {
    // Feder über einer Schriftlinie
    feder: "M34 12C24 13 17 19 16 30M34 12C35 22 28 29 16 30M34 12L13 35M21 27.5h6M24 23h6M20 35.5h13",
    // Gerahmtes Bild mit Bergen und Sonne
    bild: "M13 15h22v18H13zM13 29.5l6.5-6.5 5 5 3.5-3.5 7 6.5M29.5 18.3a1.7 1.7 0 1 0 0 3.4 1.7 1.7 0 0 0 0-3.4z",
    // Großer Stern mit zwei kleinen Funken
    funke: "M22 13c1 7 3.5 9.5 10.5 10.5C25.5 24.5 23 27 22 34c-1-7-3.5-9.5-10.5-10.5C18.5 22.5 21 20 22 13zM33 11.5v5M30.5 14h5M32.5 30v5M30 32.5h5",
    // Hammer und Meißel gekreuzt
    werkzeug: "M12 19l7-7 4 4-7 7zM19.5 19.5L35 35M31 13l4 4-7 7-4-4zM26 22L14.5 33.5M13 32l3 3",
    // Aufgeschlagenes Buch mit Zeilen
    buch: "M24 17c-3-2.5-7-3-12-3v18c5 0 9 .5 12 3 3-2.5 7-3 12-3V14c-5 0-9 .5-12 3zM24 17v18M16 19c2 .1 3.5.4 5 1M16 24c2 .1 3.5.4 5 1M32 19c-2 .1-3.5.4-5 1M32 24c-2 .1-3.5.4-5 1",
    // Auge mit Strahlen
    auge: "M11 26s5-8 13-8 13 8 13 8-5 8-13 8-13-8-13-8zM24 22a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM24 11v3.5M16 12.5l1.5 3M32 12.5l-1.5 3",
  };
</script>

<svg viewBox="0 0 48 48" aria-hidden="true" focusable="false" data-emblem={name} style:color={farbe}>
  <!-- Das gemeinsame Siegel: ein Ring mit vier Rauten und ein feiner innen. -->
  <circle cx="24" cy="24" r="21.5" />
  <circle cx="24" cy="24" r="18.5" class="fein" />
  <path class="raute" d="M24 .8l1.7 1.7L24 4.2 22.3 2.5zM24 43.8l1.7 1.7-1.7 1.7-1.7-1.7zM2.5 22.3L4.2 24l-1.7 1.7L.8 24zM45.5 22.3l1.7 1.7-1.7 1.7-1.7-1.7z" />
  <path d={PFADE[name]} />
</svg>

<style>
  svg {
    width: 3rem;
    height: 3rem;
    flex: none;
    color: var(--akzent);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .fein {
    stroke-width: 0.6;
    opacity: 0.6;
  }
  .raute {
    fill: currentColor;
    stroke: none;
  }
</style>
