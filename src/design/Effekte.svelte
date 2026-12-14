<script lang="ts">
  // Legt bewegte Effekte über ein Hintergrundbild. Die Zeichenfläche liegt
  // genau über dem Bild und rechnet mit dessen Maßen, damit alles an seiner
  // Stelle bleibt, egal wie groß das Fenster ist.
  //
  // Für die Leistung: höchstens 30 Bilder je Sekunde, eine begrenzte
  // Auflösung (die Effekte sind weich, mehr sähe man nicht), und Pause,
  // solange das Fenster nicht zu sehen ist.
  import { bildflaeche, zeichne, type Effekt } from "../lib/effekte";

  type Props = {
    effekte: readonly Effekt[];
    /** Maße des Bildes in Bildpunkten. */
    bildbreite: number;
    bildhoehe: number;
    /** Wie das Bild in seiner Fläche liegt. */
    passung?: "cover" | "contain";
    /** Falsch hält die Effekte an und räumt die Fläche leer. */
    laeuft?: boolean;
  };
  let { effekte, bildbreite, bildhoehe, passung = "cover", laeuft = true }: Props = $props();

  const HOECHSTBREITE = 1600;
  const TAKT = 1000 / 30;
  let flaeche = $state<HTMLCanvasElement>();
  const sichtbar = $derived(effekte.some((e) => e.an));

  $effect(() => {
    const leinwand = flaeche;
    if (!leinwand || !laeuft || !sichtbar || typeof requestAnimationFrame !== "function") return;
    let stift: CanvasRenderingContext2D | null = null;
    try {
      stift = leinwand.getContext("2d");
    } catch {
      stift = null;
    }
    if (!stift) return;
    const c = stift;
    const liste = effekte;
    let bild = 0;
    let zuletzt = 0;
    const beginn = performance.now();

    function male(jetzt: number) {
      bild = requestAnimationFrame(male);
      if (document.hidden || jetzt - zuletzt < TAKT) return;
      zuletzt = jetzt;
      const breite = leinwand!.clientWidth;
      const hoehe = leinwand!.clientHeight;
      if (breite < 2 || hoehe < 2) return;
      const f = Math.min(1, HOECHSTBREITE / breite);
      const b = Math.round(breite * f);
      const h = Math.round(hoehe * f);
      if (leinwand!.width !== b || leinwand!.height !== h) {
        leinwand!.width = b;
        leinwand!.height = h;
      }
      c.clearRect(0, 0, b, h);
      zeichne(c, liste, (jetzt - beginn) / 1000, bildflaeche(b, h, bildbreite, bildhoehe, passung));
    }
    bild = requestAnimationFrame(male);
    return () => {
      cancelAnimationFrame(bild);
      c.clearRect(0, 0, leinwand.width, leinwand.height);
    };
  });
</script>

{#if sichtbar && laeuft}
  <canvas bind:this={flaeche} class="effekte" data-testid="effekte" aria-hidden="true"></canvas>
{/if}

<style>
  .effekte {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
</style>
